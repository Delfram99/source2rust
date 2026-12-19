mod signature;

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream, Parser};
use syn::{Expr, Ident, ItemFn, Path, Token};

use self::signature::{ReturnKind, Signature};

pub(crate) struct ListenerInput {
    event: Ident,
    handler: Path,
    priority: Expr,
}

fn parse_priority(input: ParseStream<'_>) -> syn::Result<Expr> {
    if input.parse::<Option<Token![,]>>()?.is_none() || input.is_empty() {
        return Ok(syn::parse_quote!(0));
    }

    let priority = input.parse()?;
    input.parse::<Option<Token![,]>>()?;
    Ok(priority)
}

impl Parse for ListenerInput {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let event = input.parse()?;
        input.parse::<Token![,]>()?;
        let handler = input.parse()?;
        let priority = parse_priority(input)?;

        Ok(Self { event, handler, priority })
    }
}

pub(crate) fn expand_attribute(attr: TokenStream, function: ItemFn) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
    let name = &function.sig.ident;

    let parse = |input: ParseStream<'_>| {
        Ok(ListenerInput {
            event: input.parse()?,
            handler: syn::parse_quote!(#name),
            priority: parse_priority(input)?,
        })
    };
    let registration = expand(parse.parse2(attr)?)?;

    let configuration = crate::attributes::registration_conditions(&function.attrs)?;

    Ok(quote! {
        #function

        #(#[#configuration])*
        const _: () = {
            fn __rs_register_listener() -> ::core::result::Result<
                #sdk::listeners::ListenerHandle,
                #sdk::ApiError,
            > {
                #registration
            }

            #sdk::__host::__inventory::submit! {
                #sdk::__host::events::listeners::ListenerRegistration {
                    register: __rs_register_listener,
                }
            }
        };
    })
}

pub(crate) fn expand(input: ListenerInput) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
    let ListenerInput { event, handler, priority } = input;

    let Signature { id, result, arguments } = signature::for_event(&event, &sdk)?;

    let parameters = arguments.iter().map(|arg| {
        let name = &arg.name;
        let ty = &arg.abi_type;
        quote!(#name: #ty)
    });
    let types = arguments.iter().map(|arg| &arg.rust_type);
    let values = arguments.iter().map(|arg| &arg.value);

    let (abi_return, rust_return, call) = match result {
        ReturnKind::Unit => (quote!(()), quote!(()), quote!(handler(#(#values),*))),
        ReturnKind::Bool => (quote!(bool), quote!(bool), quote!(handler(#(#values),*))),
        ReturnKind::Action => (quote!(i32), quote!(#sdk::events::Action), quote!(handler(#(#values),*) as i32)),
    };

    Ok(quote! {{
        unsafe extern "C" fn __rs_listener_callback(#(#parameters),*) -> #abi_return {
            #sdk::__runtime::panic_guard::catch_or_default(stringify!(#id), || {
                let handler: fn(#(#types),*) -> #rust_return = #handler;
                #call
            })
        }

        let __rs_priority = #priority;
        // SAFETY: The listener ID and callback ABI come from the same signature.
        unsafe {
            #sdk::__host::events::listeners::register(
                #sdk::__abi::#id,
                __rs_listener_callback as *const ::core::ffi::c_void,
                __rs_priority,
            )
        }
    }})
}
