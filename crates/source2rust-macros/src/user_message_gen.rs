use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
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

        let (mode, handler) = crate::handler::mode_and_handler(input, syn::parse_quote!(post), "expected pre, post, incoming or direct")?;
        Ok(Self { message_id, mode, handler })
    }
}

pub(crate) fn expand(input: Registration) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
    let Registration { message_id, mode, handler } = input;

    let message_id = match &message_id {
        Expr::Lit(literal) if matches!(literal.lit, Lit::Str(_)) => {
            quote!(#sdk::user_messages::message_id(#message_id))
        }
        _ => quote!(#message_id),
    };

    let (mode, incoming) = match mode.to_string().to_ascii_lowercase().as_str() {
        "pre" => (quote!(#sdk::__abi::EVENT_HOOK_PRE), false),
        "post" => (quote!(#sdk::__abi::EVENT_HOOK_POST), false),
        "incoming" => (quote!(#sdk::__abi::EVENT_HOOK_PRE), true),
        "direct" => (quote!(#sdk::__abi::USER_MESSAGE_HOOK_DIRECT), false),
        _ => return Err(syn::Error::new_spanned(mode, "expected pre, post, incoming or direct")),
    };

    Ok(quote_spanned! {Span::mixed_site()=> {
        fn __rs_dispatch_message(message: #sdk::__host::user_messages::UserMessage<'_>) -> i32 {
            let result = #handler(#sdk::user_messages::UserMessage::from(message));
            #sdk::events::IntoAction::into_action(result) as i32
        }

        unsafe extern "C" fn __rs_user_message_callback(handle: u64) -> i32 {
            #sdk::__runtime::panic_guard::catch_or_default("user_message", || {
                // SAFETY: The host keeps this plugin's message handle valid for the callback.
                unsafe { #sdk::__host::user_messages::with_message(handle, __rs_dispatch_message) }
            })
        }

        let __rs_message_id = #message_id;
        // SAFETY: The generated callback matches the message ABI and lives in the plugin.
        unsafe {
            #sdk::__host::user_messages::register(
                __rs_message_id,
                #mode,
                #incoming,
                __rs_user_message_callback,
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
    let sdk = crate::sdk_path();

    if !crate::handler::is_safe_sync_non_generic(&function.sig) || function.sig.inputs.len() != 1 {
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

    let configuration = crate::attributes::registration_conditions(&function.attrs)?;

    Ok(quote! {
        #function

        #(#[#configuration])*
        const _: () = {
            fn __rs_register_user_message() -> ::core::result::Result<#sdk::user_messages::UserMessageHook, #sdk::ApiError> {
                #registration
            }

            #sdk::__host::__inventory::submit! {
                #sdk::__host::user_messages::UserMessageRegistration { register: __rs_register_user_message }
            }
        };
    })
}
