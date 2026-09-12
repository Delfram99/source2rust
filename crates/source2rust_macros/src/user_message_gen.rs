use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, ItemFn, Lit, Path, Token};

pub(crate) struct Registration {
    message_id: Expr,
    mode: Ident,
    handler: Path,
}

impl Parse for Registration {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let message_id = input.parse()?;
        input.parse::<Token![,]>()?;
        let first: Path = input.parse()?;
        let separator = input.parse::<Option<Token![,]>>()?.is_some();
        let (mode, handler) = if separator && !input.is_empty() {
            let mode = first
                .get_ident()
                .cloned()
                .ok_or_else(|| syn::Error::new_spanned(&first, "expected pre or post"))?;
            (mode, input.parse()?)
        } else {
            (syn::parse_quote!(post), first)
        };
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { message_id, mode, handler })
    }
}

pub(crate) fn expand(input: Registration) -> syn::Result<TokenStream> {
    let Registration { message_id, mode, handler } = input;
    let message_id = match &message_id {
        Expr::Lit(literal) if matches!(literal.lit, Lit::Str(_)) => {
            quote!(::source2rust_sdk::user_messages::message_id(#message_id))
        }
        _ => quote!(#message_id),
    };
    let mode = match mode.to_string().to_ascii_lowercase().as_str() {
        "pre" => quote!(Pre),
        "post" => quote!(Post),
        _ => return Err(syn::Error::new_spanned(mode, "expected pre or post")),
    };
    Ok(quote! {{
        #[allow(unsafe_code)]
        unsafe extern "C" fn __s2r_user_message_callback(handle: u64) -> i32 {
            ::source2rust_sdk::__runtime::panic_guard::catch_or_default("user_message", || {
                unsafe { ::source2rust_sdk::__host::user_messages::with_message(handle, |message| {
                    let result = #handler(::source2rust_sdk::user_messages::UserMessage::from(message));
                    ::source2rust_sdk::events::IntoAction::into_action(result) as i32
                }) }
            })
        }
        #[allow(unsafe_code)]
        unsafe {
            ::source2rust_sdk::__host::user_messages::register(
                #message_id,
                ::source2rust_sdk::events::HookMode::#mode as i32,
                __s2r_user_message_callback,
            )
        }
    }})
}

struct Attribute {
    message_id: Expr,
    mode: Ident,
}

impl Parse for Attribute {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let message_id = input.parse()?;
        let mode = if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            input.parse()?
        } else {
            syn::parse_quote!(post)
        };
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { message_id, mode })
    }
}

pub(crate) fn attribute(attr: TokenStream, function: ItemFn) -> syn::Result<TokenStream> {
    if function.sig.asyncness.is_some()
        || matches!(function.sig.safety, syn::Safety::Unsafe(_))
        || !function.sig.generics.params.is_empty()
        || function.sig.inputs.len() != 1
    {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "expected a safe, synchronous handler with one UserMessage parameter",
        ));
    }
    let Attribute { message_id, mode } = syn::parse2(attr)?;
    let handler = &function.sig.ident;
    let registration = expand(Registration {
        message_id,
        mode,
        handler: syn::parse_quote!(#handler),
    })?;
    let configuration = function
        .attrs
        .iter()
        .filter_map(|attr| crate::listener_gen::configuration_meta(&attr.meta).transpose())
        .collect::<syn::Result<Vec<_>>>()?;
    Ok(quote! {
        #function

        #(#[#configuration])*
        const _: () = {
            fn __s2r_register_user_message() -> ::core::result::Result<::source2rust_sdk::user_messages::UserMessageHook, ::source2rust_sdk::ApiError> {
                #registration
            }
            ::source2rust_sdk::__host::__inventory::submit! {
                ::source2rust_sdk::__host::user_messages::UserMessageRegistration { register: __s2r_register_user_message }
            }
        };
    })
}
