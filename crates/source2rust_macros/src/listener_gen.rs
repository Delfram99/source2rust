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

fn entity(name: &str, class: &str) -> Argument {
    let name = Ident::new(name, Span::mixed_site());
    let class = Ident::new(class, Span::call_site());
    Argument {
        abi_type: quote!(i32),
        rust_type: quote!(::core::option::Option<::source2rust_sdk::schema::wrappers::#class>),
        value: quote!(::source2rust_sdk::schema::wrappers::#class::from_handle(#name)),
        name,
    }
}

fn data(name: &str, ty: &str, mutable: bool) -> Argument {
    let name = Ident::new(name, Span::mixed_site());
    let ty = Ident::new(ty, Span::call_site());
    let abi = Ident::new(&format!("S2R{ty}"), Span::call_site());
    if mutable {
        Argument {
            abi_type: quote!(*mut ::source2rust_sdk::__abi::#abi),
            rust_type: quote!(&mut ::source2rust_sdk::listeners::#ty),
            value: quote!(unsafe { &mut *#name }),
            name,
        }
    } else {
        Argument {
            abi_type: quote!(*const ::source2rust_sdk::__abi::#abi),
            rust_type: quote!(&::source2rust_sdk::listeners::#ty),
            value: quote!(unsafe { &*#name }),
            name,
        }
    }
}

pub(crate) fn expand(input: ListenerInput) -> syn::Result<TokenStream> {
    let ListenerInput { event, handler, priority } = input;
    let event_name = event.to_string();
    let returns_bool = event_name == "OnClientConnect";
    let returns_action = matches!(
        event_name.as_str(),
        "OnCanAcquire" | "OnEntityTakeDamagePre" | "OnPlayerTakeDamagePre" | "OnEntityOutputPre"
    );
    let (id, arguments) = match event.to_string().as_str() {
        "OnGameFrame" => (
            "LISTENER_ON_GAME_FRAME",
            vec![
                scalar("simulating", quote!(bool)),
                scalar("first_tick", quote!(bool)),
                scalar("last_tick", quote!(bool)),
            ],
        ),
        "OnMapStart" => ("LISTENER_ON_MAP_START", vec![string("map_name")]),
        "OnMapEnd" => ("LISTENER_ON_MAP_END", vec![]),
        "OnServerStartup" => ("LISTENER_ON_SERVER_STARTUP", vec![string("map_name")]),
        "OnServerSpawn" => ("LISTENER_ON_SERVER_SPAWN", vec![string("map_name")]),
        "OnServerActivate" => ("LISTENER_ON_SERVER_ACTIVATE", vec![]),
        "OnAllPluginsLoaded" => ("LISTENER_ON_ALL_PLUGINS_LOADED", vec![]),
        "OnRebuildAdminCache" => (
            "LISTENER_ON_REBUILD_ADMIN_CACHE",
            vec![scalar("part", quote!(::source2rust_sdk::admin::AdminCachePart))],
        ),
        "OnSteamAPIActivated" => ("LISTENER_ON_STEAM_API_ACTIVATED", vec![]),
        "OnSteamAPIDeactivated" => ("LISTENER_ON_STEAM_API_DEACTIVATED", vec![]),
        "OnPreFatalShutdown" => ("LISTENER_ON_PRE_FATAL_SHUTDOWN", vec![]),
        "OnPreWorldUpdate" => ("LISTENER_ON_PRE_WORLD_UPDATE", vec![scalar("simulating", quote!(bool))]),
        "OnUpdateWhenNotInGame" => ("LISTENER_ON_UPDATE_WHEN_NOT_IN_GAME", vec![scalar("frame_time", quote!(f32))]),
        "OnServerHibernationUpdate" => ("LISTENER_ON_SERVER_HIBERNATION_UPDATE", vec![scalar("hibernating", quote!(bool))]),
        "OnHostNameChanged" => ("LISTENER_ON_HOST_NAME_CHANGED", vec![string("hostname")]),
        "OnRoundTerminated" => (
            "LISTENER_ON_ROUND_TERMINATED",
            vec![scalar("delay", quote!(f32)), scalar("reason", quote!(i32))],
        ),
        "OnClientActive" => ("LISTENER_ON_CLIENT_ACTIVE", vec![player(), scalar("load_game", quote!(bool))]),
        "OnClientSettingsChanged" => ("LISTENER_ON_CLIENT_SETTINGS_CHANGED", vec![player()]),
        "OnClientFullyConnect" => ("LISTENER_ON_CLIENT_FULLY_CONNECT", vec![player()]),
        "OnClientVoice" => ("LISTENER_ON_CLIENT_VOICE", vec![player()]),
        "OnCustomHudClicked" => (
            "LISTENER_ON_CUSTOM_HUD_CLICKED",
            vec![player(), entity("layout", "CCSCustomHudLayout"), string("button_id")],
        ),
        "OnClientAuthenticated" => ("LISTENER_ON_CLIENT_AUTHENTICATED", vec![player(), scalar("steam_id", quote!(u64))]),
        "OnClientConnect" => (
            "LISTENER_ON_CLIENT_CONNECT",
            vec![
                scalar("slot", quote!(i32)),
                string("name"),
                scalar("steam_id", quote!(u64)),
                string("network_id"),
            ],
        ),
        "OnClientConnectPost" => (
            "LISTENER_ON_CLIENT_CONNECT_POST",
            vec![scalar("slot", quote!(i32)), scalar("accepted", quote!(bool))],
        ),
        "OnClientDisconnectPost" => (
            "LISTENER_ON_CLIENT_DISCONNECT_POST",
            vec![scalar("slot", quote!(i32)), scalar("reason", quote!(i32))],
        ),
        "OnPlayerButtonsChanged" => (
            "LISTENER_ON_PLAYER_BUTTONS_CHANGED",
            vec![player(), scalar("pressed", quote!(u64)), scalar("released", quote!(u64))],
        ),
        "OnClientConnected" => ("LISTENER_ON_CLIENT_CONNECTED", vec![player()]),
        "OnClientPutInServer" => ("LISTENER_ON_CLIENT_PUT_IN_SERVER", vec![player()]),
        "OnClientDisconnect" => ("LISTENER_ON_CLIENT_DISCONNECT", vec![player(), scalar("reason", quote!(i32))]),
        "OnEntityParentChanged" => (
            "LISTENER_ON_ENTITY_PARENT_CHANGED",
            vec![entity("entity", "CBaseEntity"), entity("parent", "CBaseEntity")],
        ),
        "OnEntityStartTouch" => (
            "LISTENER_ON_ENTITY_START_TOUCH",
            vec![entity("entity", "CBaseEntity"), entity("other", "CBaseEntity")],
        ),
        "OnEntityEndTouch" => (
            "LISTENER_ON_ENTITY_END_TOUCH",
            vec![entity("entity", "CBaseEntity"), entity("other", "CBaseEntity")],
        ),
        "OnPostThink" => ("LISTENER_ON_POST_THINK", vec![entity("pawn", "CCSPlayerPawn")]),
        "OnEntityTakeDamagePre" | "OnPlayerTakeDamagePre" => {
            let player = event_name == "OnPlayerTakeDamagePre";
            (
                if player {
                    "LISTENER_ON_PLAYER_TAKE_DAMAGE_PRE"
                } else {
                    "LISTENER_ON_ENTITY_TAKE_DAMAGE_PRE"
                },
                vec![
                    entity("entity", if player { "CCSPlayerPawn" } else { "CBaseEntity" }),
                    data("info", "DamageInfo", true),
                ],
            )
        }
        "OnEntityTakeDamagePost" | "OnPlayerTakeDamagePost" => {
            let player = event_name == "OnPlayerTakeDamagePost";
            (
                if player {
                    "LISTENER_ON_PLAYER_TAKE_DAMAGE_POST"
                } else {
                    "LISTENER_ON_ENTITY_TAKE_DAMAGE_POST"
                },
                vec![
                    entity("entity", if player { "CCSPlayerPawn" } else { "CBaseEntity" }),
                    data("info", "DamageInfo", false),
                    data("result", "DamageResult", false),
                ],
            )
        }
        "OnEntityOutputPre" | "OnEntityOutputPost" => (
            if event_name == "OnEntityOutputPre" {
                "LISTENER_ON_ENTITY_OUTPUT_PRE"
            } else {
                "LISTENER_ON_ENTITY_OUTPUT_POST"
            },
            vec![
                entity("caller", "CBaseEntity"),
                entity("activator", "CBaseEntity"),
                string("output_name"),
                string("value"),
                scalar("delay", quote!(f32)),
            ],
        ),
        "OnCanAcquire" => (
            "LISTENER_ON_CAN_ACQUIRE",
            vec![
                entity("pawn", "CCSPlayerPawn"),
                scalar("item_definition", quote!(u16)),
                scalar("method", quote!(i32)),
                Argument {
                    name: Ident::new("result", Span::call_site()),
                    abi_type: quote!(*mut i32),
                    rust_type: quote!(&mut i32),
                    value: quote!(unsafe { &mut *result }),
                },
            ],
        ),
        "OnProcessUsercmds" => (
            "LISTENER_ON_PROCESS_USERCMDS",
            vec![
                player(),
                data("command", "UserCmd", true),
                scalar("paused", quote!(bool)),
                scalar("margin", quote!(f32)),
            ],
        ),
        "OnCheckTransmit" => (
            "LISTENER_ON_CHECK_TRANSMIT",
            vec![
                player(),
                Argument {
                    name: Ident::new("info", Span::call_site()),
                    abi_type: quote!(*mut ::source2rust_sdk::__abi::S2RTransmitInfo),
                    rust_type: quote!(::source2rust_sdk::listeners::TransmitInfo<'_>),
                    value: quote!(unsafe { ::source2rust_sdk::listeners::TransmitInfo::from_raw(&mut *info) }),
                },
            ],
        ),
        "OnBuildGameSessionManifest" => (
            "LISTENER_ON_BUILD_GAME_SESSION_MANIFEST",
            vec![Argument {
                name: Ident::new("manifest", Span::call_site()),
                abi_type: quote!(*const ::source2rust_sdk::__abi::S2RResourceManifest),
                rust_type: quote!(::source2rust_sdk::listeners::ResourceManifest<'_>),
                value: quote!(unsafe { ::source2rust_sdk::listeners::ResourceManifest::from_raw(&*manifest) }),
            }],
        ),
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
    let abi_return = if returns_bool {
        quote!(bool)
    } else if returns_action {
        quote!(i32)
    } else {
        quote!(())
    };
    let rust_return = if returns_action {
        quote!(::source2rust_sdk::events::Action)
    } else {
        abi_return.clone()
    };
    let result = if returns_action {
        quote!(handler(#(#values),*) as i32)
    } else {
        quote!(handler(#(#values),*))
    };

    Ok(quote! {{
        #[allow(unsafe_code)]
        unsafe extern "C" fn __s2r_listener_callback(#(#parameters),*) -> #abi_return {
            ::source2rust_sdk::__runtime::panic_guard::catch_or_default(stringify!(#id), || {
                let handler: fn(#(#types),*) -> #rust_return = #handler;
                #result
            })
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
