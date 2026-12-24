use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::parse::{Parse, ParseStream, Parser};
use syn::{Ident, ItemFn, Path, Token, Type};

pub(crate) struct EventInput {
    event: Type,
    mode: Ident,
    handler: Path,
}

impl Parse for EventInput {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let event = input.parse()?;
        input.parse::<Token![,]>()?;

        let (mode, handler) = crate::handler::mode_and_handler(input, syn::parse_quote!(post), "expected pre or post")?;
        Ok(Self { event, mode, handler })
    }
}

fn hook_mode(mode: &Ident) -> Option<TokenStream> {
    match mode.to_string().to_ascii_lowercase().as_str() {
        "pre" => Some(quote!(Pre)),
        "post" => Some(quote!(Post)),
        _ => None,
    }
}

pub(crate) fn expand(input: EventInput) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
    let EventInput { event, mode, handler } = input;
    let mode = hook_mode(&mode).ok_or_else(|| syn::Error::new_spanned(mode, "expected pre or post"))?;

    Ok(quote_spanned! {Span::mixed_site()=> {
        fn __rs_dispatch_event(event: #sdk::__host::events::game_events::GameEvent<'_>) -> i32 {
            let event = #sdk::events::TypedGameEvent::from(event);
            #sdk::events::EventHandler::<#event, _>::dispatch(#handler, event) as i32
        }

        unsafe extern "C" fn __rs_event_callback(
            pointer: *mut ::core::ffi::c_void,
            context: *mut #sdk::__abi::RSEventContext,
        ) -> i32 {
            #sdk::__runtime::panic_guard::catch_or_default("game_event", || {
                // SAFETY: The host lends the event and its context for this callback.
                unsafe { #sdk::__host::events::game_events::with_event(pointer, context, __rs_dispatch_event) }
            })
        }

        let __rs_event_name = <#event as #sdk::events::EventSpec>::NAME;
        // SAFETY: The generated callback matches the event ABI and lives in the plugin.
        unsafe {
            #sdk::__host::events::game_events::register(
                __rs_event_name,
                #sdk::events::HookMode::#mode as i32,
                __rs_event_callback,
            )
        }
    }})
}

pub(crate) fn attribute(attr: TokenStream, function: ItemFn) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();

    if !crate::handler::is_valid_handler(&function.sig) {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "expected a safe, synchronous event handler without type or const parameters",
        ));
    }

    let count = function.sig.inputs.len();
    let Some(syn::FnArg::Typed(argument)) = function.sig.inputs.first() else {
        return Err(syn::Error::new_spanned(&function.sig, "expected a typed event parameter"));
    };

    if count != 1 && count != 2 {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "expected an event and optional GameEventInfo",
        ));
    }

    let name = &function.sig.ident;
    let parse = |input: ParseStream<'_>| {
        let mut event = (*argument.ty).clone();
        let mut mode = syn::parse_quote!(post);

        if !input.is_empty() {
            let first: Type = input.parse()?;
            if let Type::Path(path) = &first
                && let Some(id) = path.path.get_ident()
                && hook_mode(id).is_some()
            {
                mode = id.clone();
            } else {
                event = first;
                if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
                    mode = input.parse()?;
                }
            }
            input.parse::<Option<Token![,]>>()?;
        }

        Ok(EventInput {
            event,
            mode,
            handler: syn::parse_quote!(#name),
        })
    };
    let registration = expand(parse.parse2(attr)?)?;

    let configuration = crate::attributes::registration_conditions(&function.attrs)?;

    Ok(quote! {
        #function

        #(#[#configuration])*
        const _: () = {
            fn __rs_register_event() -> ::core::result::Result<#sdk::events::EventHook, #sdk::ApiError> {
                #registration
            }

            #sdk::__host::__inventory::submit! {
                #sdk::__host::events::game_events::EventRegistration { register: __rs_register_event }
            }
        };
    })
}
