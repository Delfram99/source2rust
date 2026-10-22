use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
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
        let first: Path = input.parse()?;
        let has_separator = input.parse::<Option<Token![,]>>()?.is_some();
        let (mode, handler) = if has_separator && !input.is_empty() {
            let mode = first
                .get_ident()
                .cloned()
                .ok_or_else(|| syn::Error::new_spanned(&first, "expected pre or post"))?;
            (mode, input.parse()?)
        } else {
            (syn::parse_quote!(post), first)
        };
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { event, mode, handler })
    }
}

pub(crate) fn expand(input: EventInput) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
    let EventInput { event, mode, handler } = input;
    let mode = match mode.to_string().to_ascii_lowercase().as_str() {
        "pre" => quote!(Pre),
        "post" => quote!(Post),
        _ => return Err(syn::Error::new_spanned(mode, "expected pre or post")),
    };

    Ok(quote_spanned! {Span::mixed_site()=> {
        #[allow(unsafe_code)]
        unsafe extern "C" fn __s2r_event_callback(
            pointer: *mut ::core::ffi::c_void,
            context: *mut #sdk::__abi::S2REventContext,
        ) -> i32 {
            #sdk::__runtime::panic_guard::catch_or_default("game_event", || {
                unsafe { #sdk::__host::events::game_events::with_event(pointer, context, |event| {
                    let event = #sdk::events::TypedGameEvent::from(event);
                    let snapshot = <#event as #sdk::events::EventSpec>::from_event(&event);
                    let result = #handler(snapshot, #sdk::events::TypedGameEventInfo::new(event));
                    #sdk::events::IntoAction::into_action(result) as i32
                }) }
            })
        }

        #[allow(unsafe_code)]
        unsafe {
            #sdk::__host::events::game_events::register(
                <#event as #sdk::events::EventSpec>::NAME,
                #sdk::events::HookMode::#mode as i32,
                __s2r_event_callback,
            )
        }
    }})
}

pub(crate) fn attribute(attr: TokenStream, function: ItemFn) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
    if function.sig.asyncness.is_some() || matches!(function.sig.safety, syn::Safety::Unsafe(_)) || !function.sig.generics.params.is_empty()
    {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "event handlers must be synchronous, safe, and non-generic",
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
    let event = (*argument.ty).clone();
    let mode = if attr.is_empty() {
        syn::parse_quote!(post)
    } else {
        syn::parse2(attr)?
    };
    let name = &function.sig.ident;
    let event_arg = Ident::new("event", proc_macro2::Span::mixed_site());
    let info_arg = Ident::new("info", proc_macro2::Span::mixed_site());
    let call = if count == 1 {
        quote!(#name(#event_arg))
    } else {
        quote!(#name(#event_arg, #info_arg))
    };
    let registration = expand(EventInput {
        event: event.clone(),
        mode,
        handler: syn::parse_quote!(__s2r_handler),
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
            fn __s2r_handler(
                #event_arg: #event,
                #info_arg: #sdk::events::TypedGameEventInfo<'_, <#event as #sdk::events::EventSpec>::Player>,
            ) -> #sdk::events::Action {
                let _ = &#info_arg;
                #sdk::events::IntoAction::into_action(#call)
            }

            fn __s2r_register_event() -> ::core::result::Result<#sdk::events::EventHook, #sdk::ApiError> {
                #registration
            }

            #sdk::__host::__inventory::submit! {
                #sdk::__host::events::game_events::EventRegistration { register: __s2r_register_event }
            }
        };
    })
}
