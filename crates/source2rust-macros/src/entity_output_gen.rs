use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::{Ident, ItemFn, LitStr, Path, Token};

pub(crate) struct Registration {
    classname: LitStr,
    output: LitStr,
    mode: Ident,
    handler: Path,
}

impl Parse for Registration {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let classname = input.parse()?;
        input.parse::<Token![,]>()?;
        let output = input.parse()?;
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
            (syn::parse_quote!(pre), first)
        };
        input.parse::<Option<Token![,]>>()?;
        Ok(Self {
            classname,
            output,
            mode,
            handler,
        })
    }
}

pub(crate) fn expand(input: Registration) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
    let Registration {
        classname,
        output,
        mode,
        handler,
    } = input;
    let mode = match mode.to_string().to_ascii_lowercase().as_str() {
        "pre" => quote!(Pre),
        "post" => quote!(Post),
        _ => return Err(syn::Error::new_spanned(mode, "expected pre or post")),
    };
    for name in [&classname, &output] {
        if name.value().is_empty() || name.value().contains('\0') {
            return Err(syn::Error::new_spanned(name, "expected a nonempty name without NUL bytes"));
        }
    }

    Ok(quote_spanned! {Span::mixed_site()=> {
        #[allow(unsafe_code)]
        unsafe extern "C" fn __s2r_output_callback(pointer: *const #sdk::__abi::S2REntityOutput) -> i32 {
            #sdk::__runtime::panic_guard::catch_or_default("entity_output", || {
                unsafe { #sdk::__host::events::entity_outputs::with_output(pointer, |output, value| {
                    let output = #sdk::entity_outputs::CEntityIOOutput::from(output);
                    let name = output.name();
                    let result = #handler(
                        output, &name, output.activator(), output.caller(),
                        #sdk::entity_outputs::CVariant::from(value), output.delay(),
                    );
                    #sdk::events::IntoAction::into_action(result) as i32
                }) }
            })
        }

        #[allow(unsafe_code)]
        unsafe {
            #sdk::__host::events::entity_outputs::register(
                #classname, #output, #sdk::events::HookMode::#mode as i32, __s2r_output_callback,
            )
        }
    }})
}

struct Attribute {
    classname: LitStr,
    output: LitStr,
    mode: Ident,
}

impl Parse for Attribute {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let classname = input.parse()?;
        input.parse::<Token![,]>()?;
        let output = input.parse()?;
        let separator = input.parse::<Option<Token![,]>>()?.is_some();
        let mode = if separator && !input.is_empty() {
            input.parse()?
        } else {
            syn::parse_quote!(pre)
        };
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { classname, output, mode })
    }
}

pub(crate) fn attribute(attr: TokenStream, function: ItemFn) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
    if function.sig.asyncness.is_some() || matches!(function.sig.safety, syn::Safety::Unsafe(_)) || !function.sig.generics.params.is_empty()
    {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "entity output handlers must be synchronous, safe, and non-generic",
        ));
    }
    if function.sig.inputs.len() != 6 {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "expected output, name, activator, caller, value, and delay",
        ));
    }
    let Attribute { classname, output, mode } = syn::parse2(attr)?;
    let name = &function.sig.ident;
    let registration = expand(Registration {
        classname,
        output,
        mode,
        handler: syn::parse_quote!(#name),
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
            fn __s2r_register_output() -> ::core::result::Result<#sdk::entity_outputs::EntityOutputHook, #sdk::ApiError> {
                #registration
            }

            #sdk::__host::__inventory::submit! {
                #sdk::__host::events::entity_outputs::EntityOutputRegistration { register: __s2r_register_output }
            }
        };
    })
}
