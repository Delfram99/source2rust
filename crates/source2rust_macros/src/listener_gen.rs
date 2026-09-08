use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, ItemFn, Meta, Path, Token};

pub(crate) struct ListenerInput {
    event: Ident,
    handler: Path,
    priority: Expr,
}

impl Parse for ListenerInput {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let event = input.parse()?;
        input.parse::<Token![,]>()?;
        let handler = input.parse()?;
        let priority = if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let priority = input.parse()?;
            input.parse::<Option<Token![,]>>()?;
            priority
        } else {
            syn::parse_quote!(0)
        };
        Ok(Self { event, handler, priority })
    }
}

pub(crate) fn expand_attribute(event: Ident, function: ItemFn) -> syn::Result<TokenStream> {
    let name = &function.sig.ident;
    let registration = expand(ListenerInput {
        event,
        handler: syn::parse_quote!(#name),
        priority: syn::parse_quote!(0),
    })?;
    let configuration = function
        .attrs
        .iter()
        .filter_map(|attr| configuration_meta(&attr.meta).transpose())
        .collect::<syn::Result<Vec<_>>>()?;

    Ok(quote! {
        #function

        #(#[#configuration])*
        const _: () = {
            fn __s2r_register_listener() -> ::core::result::Result<
                ::source2rust_sdk::listeners::ListenerHandle,
                ::source2rust_sdk::ApiError,
            > {
                #registration
            }

            ::source2rust_sdk::__host::__inventory::submit! {
                ::source2rust_sdk::__host::events::listeners::ListenerRegistration {
                    register: __s2r_register_listener,
                }
            }
        };
    })
}

pub(crate) fn configuration_meta(meta: &Meta) -> syn::Result<Option<Meta>> {
    if meta.path().is_ident("cfg") {
        return Ok(Some(meta.clone()));
    }
    if let Meta::List(list) = meta
        && list.path.is_ident("cfg_attr")
    {
        let mut args = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?.into_iter();
        let condition = args
            .next()
            .ok_or_else(|| syn::Error::new_spanned(meta, "expected cfg_attr condition"))?;
        let attributes = args
            .filter_map(|attr| configuration_meta(&attr).transpose())
            .collect::<syn::Result<Vec<_>>>()?;
        if !attributes.is_empty() {
            return Ok(Some(syn::parse_quote!(cfg_attr(#condition, #(#attributes),*))));
        }
    }
    Ok(None)
}

struct Argument {
    name: Ident,
    abi_type: TokenStream,
    rust_type: TokenStream,
    value: TokenStream,
}

fn scalar(name: &str, ty: TokenStream) -> Argument {
    let name = Ident::new(name, Span::mixed_site());
    Argument {
        value: quote!(#name),
        name,
        abi_type: ty.clone(),
        rust_type: ty,
    }
}

fn string(name: &str) -> Argument {
    let name = Ident::new(name, Span::mixed_site());
    Argument {
        abi_type: quote!(*const ::core::ffi::c_char),
        rust_type: quote!(&str),
        value: quote!(&unsafe { ::source2rust_sdk::__host::string_from_c_ptr(#name) }),
        name,
    }
}

fn player() -> Argument {
    let name = Ident::new("slot", Span::mixed_site());
    Argument {
        abi_type: quote!(i32),
        rust_type: quote!(::core::option::Option<::source2rust_sdk::CCSPlayerController>),
        value: quote!(::source2rust_sdk::CCSPlayerController::from_slot(#name)),
        name,
    }
}

pub(crate) fn expand(input: ListenerInput) -> syn::Result<TokenStream> {
    let ListenerInput { event, handler, priority } = input;
    let (id, arguments) = match event.to_string().as_str() {
        "OnGameFrame" => (
            "LISTENER_ON_GAME_FRAME",
            vec![
                scalar("simulating", quote!(bool)),
                scalar("first_tick", quote!(bool)),
                scalar("last_tick", quote!(bool)),
            ],
        ),
        "OnServerStartup" => ("LISTENER_ON_SERVER_STARTUP", vec![string("map_name")]),
        "OnClientConnected" => ("LISTENER_ON_CLIENT_CONNECTED", vec![player()]),
        "OnClientPutInServer" => ("LISTENER_ON_CLIENT_PUT_IN_SERVER", vec![player()]),
        "OnClientDisconnect" => ("LISTENER_ON_CLIENT_DISCONNECT", vec![player(), scalar("reason", quote!(i32))]),
        "OnEntityCreated" | "OnEntitySpawned" | "OnEntityDeleted" => {
            let id = match event.to_string().as_str() {
                "OnEntityCreated" => "LISTENER_ON_ENTITY_CREATED",
                "OnEntitySpawned" => "LISTENER_ON_ENTITY_SPAWNED",
                _ => "LISTENER_ON_ENTITY_DELETED",
            };
            (id, vec![scalar("entity_handle", quote!(i32)), string("class_name")])
        }
        _ => return Err(syn::Error::new_spanned(event, "unknown listener")),
    };

    let id = Ident::new(id, Span::call_site());
    let parameters = arguments.iter().map(|arg| {
        let name = &arg.name;
        let ty = &arg.abi_type;
        quote!(#name: #ty)
    });
    let types = arguments.iter().map(|arg| &arg.rust_type);
    let values = arguments.iter().map(|arg| &arg.value);

    Ok(quote! {{
        #[allow(unsafe_code)]
        unsafe extern "C" fn __s2r_listener_callback(#(#parameters),*) {
            ::source2rust_sdk::__runtime::panic_guard::catch_or_ignore(stringify!(#id), || {
                let handler: fn(#(#types),*) = #handler;
                handler(#(#values),*);
            });
        }
        #[allow(unsafe_code)]
        unsafe {
            ::source2rust_sdk::__host::events::listeners::register(
                ::source2rust_sdk::__abi::#id,
                __s2r_listener_callback as *const ::core::ffi::c_void,
                #priority,
            )
        }
    }})
}
