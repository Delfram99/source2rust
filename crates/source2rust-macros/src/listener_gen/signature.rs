use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Ident, Path};

pub(super) enum ReturnKind {
    Unit,
    Bool,
    Action,
}

pub(super) struct Signature {
    pub(super) id: Ident,
    pub(super) result: ReturnKind,
    pub(super) arguments: Vec<Argument>,
}

pub(super) fn for_event(event: &Ident, sdk: &Path) -> syn::Result<Signature> {
    use ReturnKind::{Action, Bool, Unit};

    let event_name = event.to_string();

    let (id, result, arguments) = match event_name.as_str() {
        "OnGameFrame" => (
            "LISTENER_ON_GAME_FRAME",
            Unit,
            vec![
                scalar("simulating", quote!(bool)),
                scalar("first_tick", quote!(bool)),
                scalar("last_tick", quote!(bool)),
            ],
        ),

        "OnMapStart" => ("LISTENER_ON_MAP_START", Unit, vec![string(sdk, "map_name")]),
        "OnLogAction" => (
            "LISTENER_ON_LOG_ACTION",
            Action,
            vec![
                scalar("source", quote!(usize)),
                string(sdk, "plugin"),
                scalar("client", quote!(i32)),
                scalar("target", quote!(i32)),
                string(sdk, "message"),
            ],
        ),
        "OnGameLog" => ("LISTENER_ON_GAME_LOG", Action, vec![string(sdk, "message")]),
        "OnLevelInit" => (
            "LISTENER_ON_LEVEL_INIT",
            Unit,
            vec![
                string(sdk, "map_name"),
                string(sdk, "map_entities"),
                string(sdk, "previous_map"),
                string(sdk, "landmark"),
                scalar("load_game", quote!(bool)),
                scalar("background", quote!(bool)),
            ],
        ),
        "OnLoadEventsFromFile" => (
            "LISTENER_ON_LOAD_EVENTS_FROM_FILE",
            Unit,
            vec![string(sdk, "filename"), scalar("search_all", quote!(bool))],
        ),
        "OnMapEnd" => ("LISTENER_ON_MAP_END", Unit, vec![]),
        "OnServerStartup" => ("LISTENER_ON_SERVER_STARTUP", Unit, vec![string(sdk, "map_name")]),
        "OnServerSpawn" => ("LISTENER_ON_SERVER_SPAWN", Unit, vec![string(sdk, "map_name")]),
        "OnServerActivate" => ("LISTENER_ON_SERVER_ACTIVATE", Unit, vec![]),
        "OnAllPluginsLoaded" => ("LISTENER_ON_ALL_PLUGINS_LOADED", Unit, vec![]),

        "OnRebuildAdminCache" => (
            "LISTENER_ON_REBUILD_ADMIN_CACHE",
            Unit,
            vec![scalar("part", quote!(#sdk::admin::AdminCachePart))],
        ),
        "OnSteamAPIActivated" => ("LISTENER_ON_STEAM_API_ACTIVATED", Unit, vec![]),
        "OnSteamAPIDeactivated" => ("LISTENER_ON_STEAM_API_DEACTIVATED", Unit, vec![]),

        "OnPreFatalShutdown" => ("LISTENER_ON_PRE_FATAL_SHUTDOWN", Unit, vec![]),
        "OnPreWorldUpdate" => ("LISTENER_ON_PRE_WORLD_UPDATE", Unit, vec![scalar("simulating", quote!(bool))]),
        "OnUpdateWhenNotInGame" => ("LISTENER_ON_UPDATE_WHEN_NOT_IN_GAME", Unit, vec![scalar("frame_time", quote!(f32))]),
        "OnServerHibernationUpdate" => (
            "LISTENER_ON_SERVER_HIBERNATION_UPDATE",
            Unit,
            vec![scalar("hibernating", quote!(bool))],
        ),
        "OnHostNameChanged" => ("LISTENER_ON_HOST_NAME_CHANGED", Unit, vec![string(sdk, "hostname")]),
        "OnRoundTerminated" => (
            "LISTENER_ON_ROUND_TERMINATED",
            Unit,
            vec![scalar("delay", quote!(f32)), scalar("reason", quote!(i32))],
        ),

        "OnClientActive" => (
            "LISTENER_ON_CLIENT_ACTIVE",
            Unit,
            vec![player(sdk), scalar("load_game", quote!(bool))],
        ),
        "OnClientSettingsChanged" => ("LISTENER_ON_CLIENT_SETTINGS_CHANGED", Unit, vec![player(sdk)]),
        "OnClientFullyConnect" => ("LISTENER_ON_CLIENT_FULLY_CONNECT", Unit, vec![player(sdk)]),
        "OnClientVoice" => ("LISTENER_ON_CLIENT_VOICE", Unit, vec![player(sdk)]),
        "OnClientSvcUserMessage" => (
            "LISTENER_ON_CLIENT_SVC_USER_MESSAGE",
            Unit,
            vec![
                scalar("slot", quote!(i32)),
                scalar("message_type", quote!(i32)),
                Argument {
                    name: Ident::new("payload", Span::call_site()),
                    abi_type: quote!(#sdk::__abi::RSInterfaceBytes),
                    rust_type: quote!(&[u8]),
                    value: quote!(if payload.length == 0 {
                        &[]
                    } else {
                        // SAFETY: The host provides a readable, non-null buffer for the callback.
                        unsafe { ::core::slice::from_raw_parts(payload.data, payload.length) }
                    }),
                },
            ],
        ),
        "OnCustomHudClicked" => (
            "LISTENER_ON_CUSTOM_HUD_CLICKED",
            Unit,
            vec![player(sdk), entity(sdk, "layout", "CustomHudLayout"), string(sdk, "button_id")],
        ),
        "OnClientAuthenticated" => (
            "LISTENER_ON_CLIENT_AUTHENTICATED",
            Unit,
            vec![player(sdk), scalar("steam_id", quote!(u64))],
        ),
        "OnClientConnect" => (
            "LISTENER_ON_CLIENT_CONNECT",
            Bool,
            vec![
                scalar("slot", quote!(i32)),
                string(sdk, "name"),
                scalar("steam_id", quote!(u64)),
                string(sdk, "network_id"),
            ],
        ),
        "OnClientConnectPost" => (
            "LISTENER_ON_CLIENT_CONNECT_POST",
            Unit,
            vec![scalar("slot", quote!(i32)), scalar("accepted", quote!(bool))],
        ),
        "OnClientDisconnectPost" => (
            "LISTENER_ON_CLIENT_DISCONNECT_POST",
            Unit,
            vec![scalar("slot", quote!(i32)), scalar("reason", quote!(i32))],
        ),
        "OnPlayerButtonsChanged" => (
            "LISTENER_ON_PLAYER_BUTTONS_CHANGED",
            Unit,
            vec![player(sdk), scalar("pressed", quote!(u64)), scalar("released", quote!(u64))],
        ),
        "OnClientConnected" => ("LISTENER_ON_CLIENT_CONNECTED", Unit, vec![player(sdk)]),
        "OnClientPutInServer" => ("LISTENER_ON_CLIENT_PUT_IN_SERVER", Unit, vec![player(sdk)]),
        "OnClientDisconnect" => (
            "LISTENER_ON_CLIENT_DISCONNECT",
            Unit,
            vec![player(sdk), scalar("reason", quote!(i32))],
        ),

        "OnEntityParentChanged" => (
            "LISTENER_ON_ENTITY_PARENT_CHANGED",
            Unit,
            vec![entity(sdk, "entity", "Entity"), entity(sdk, "parent", "Entity")],
        ),
        "OnEntityStartTouch" => (
            "LISTENER_ON_ENTITY_START_TOUCH",
            Unit,
            vec![entity(sdk, "entity", "Entity"), entity(sdk, "other", "Entity")],
        ),
        "OnEntityTouch" => (
            "LISTENER_ON_ENTITY_TOUCH",
            Unit,
            vec![entity(sdk, "entity", "Entity"), entity(sdk, "other", "Entity")],
        ),
        "OnEntityEndTouch" => (
            "LISTENER_ON_ENTITY_END_TOUCH",
            Unit,
            vec![entity(sdk, "entity", "Entity"), entity(sdk, "other", "Entity")],
        ),
        "OnPostThink" => ("LISTENER_ON_POST_THINK", Unit, vec![entity(sdk, "pawn", "Pawn")]),
        "OnEntityTakeDamagePre" | "OnPlayerTakeDamagePre" => {
            let player = event_name == "OnPlayerTakeDamagePre";
            (
                if player {
                    "LISTENER_ON_PLAYER_TAKE_DAMAGE_PRE"
                } else {
                    "LISTENER_ON_ENTITY_TAKE_DAMAGE_PRE"
                },
                Action,
                vec![
                    entity(sdk, "entity", if player { "Pawn" } else { "Entity" }),
                    data(sdk, "info", "DamageInfo", true),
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
                Unit,
                vec![
                    entity(sdk, "entity", if player { "Pawn" } else { "Entity" }),
                    data(sdk, "info", "DamageInfo", false),
                    data(sdk, "result", "DamageResult", false),
                ],
            )
        }
        "OnEntityOutputPre" | "OnEntityOutputPost" => (
            if event_name == "OnEntityOutputPre" {
                "LISTENER_ON_ENTITY_OUTPUT_PRE"
            } else {
                "LISTENER_ON_ENTITY_OUTPUT_POST"
            },
            if event_name == "OnEntityOutputPre" { Action } else { Unit },
            vec![
                entity(sdk, "caller", "Entity"),
                entity(sdk, "activator", "Entity"),
                string(sdk, "output_name"),
                string(sdk, "value"),
                scalar("delay", quote!(f32)),
            ],
        ),

        "OnCanAcquire" => (
            "LISTENER_ON_CAN_ACQUIRE",
            Action,
            vec![
                entity(sdk, "pawn", "Pawn"),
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
            Unit,
            vec![
                player(sdk),
                data(sdk, "command", "UserCmd", true),
                scalar("paused", quote!(bool)),
                scalar("margin", quote!(f32)),
            ],
        ),
        "OnCheckTransmit" => (
            "LISTENER_ON_CHECK_TRANSMIT",
            Unit,
            vec![
                player(sdk),
                Argument {
                    name: Ident::new("info", Span::call_site()),
                    abi_type: quote!(*mut #sdk::__abi::RSTransmitInfo),
                    rust_type: quote!(#sdk::listeners::TransmitInfo<'_>),
                    value: quote!(unsafe { #sdk::listeners::TransmitInfo::from_raw(&mut *info) }),
                },
            ],
        ),

        "OnBuildGameSessionManifest" => (
            "LISTENER_ON_BUILD_GAME_SESSION_MANIFEST",
            Unit,
            vec![Argument {
                name: Ident::new("manifest", Span::call_site()),
                abi_type: quote!(*const #sdk::__abi::RSResourceManifest),
                rust_type: quote!(#sdk::listeners::ResourceManifest<'_>),
                value: quote!(unsafe { #sdk::listeners::ResourceManifest::from_raw(&*manifest) }),
            }],
        ),
        "OnEntityCreated" | "OnEntitySpawned" | "OnEntityDeleted" => {
            let id = match event_name.as_str() {
                "OnEntityCreated" => "LISTENER_ON_ENTITY_CREATED",
                "OnEntitySpawned" => "LISTENER_ON_ENTITY_SPAWNED",
                _ => "LISTENER_ON_ENTITY_DELETED",
            };
            (id, Unit, vec![scalar("entity_handle", quote!(i32)), string(sdk, "class_name")])
        }
        _ => return Err(syn::Error::new_spanned(event, "unknown listener")),
    };

    Ok(Signature {
        id: Ident::new(id, Span::call_site()),
        result,
        arguments,
    })
}

pub(super) struct Argument {
    pub(super) name: Ident,
    pub(super) abi_type: TokenStream,
    pub(super) rust_type: TokenStream,
    pub(super) value: TokenStream,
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

fn string(sdk: &Path, name: &str) -> Argument {
    let name = Ident::new(name, Span::mixed_site());
    Argument {
        abi_type: quote!(*const ::core::ffi::c_char),
        rust_type: quote!(&str),
        value: quote!(&unsafe { #sdk::__host::string_from_c_ptr(#name) }),
        name,
    }
}

fn player(sdk: &Path) -> Argument {
    let name = Ident::new("slot", Span::mixed_site());
    Argument {
        abi_type: quote!(i32),
        rust_type: quote!(::core::option::Option<#sdk::listeners::Player>),
        value: quote!(<#sdk::listeners::Player as #sdk::players::Player>::from_slot(#name)),
        name,
    }
}

fn entity(sdk: &Path, name: &str, class: &str) -> Argument {
    let name = Ident::new(name, Span::mixed_site());
    let class = Ident::new(class, Span::call_site());
    Argument {
        abi_type: quote!(i32),
        rust_type: quote!(::core::option::Option<#sdk::listeners::#class>),
        value: quote!(#sdk::listeners::#class::from_handle(#name)),
        name,
    }
}

fn data(sdk: &Path, name: &str, ty: &str, mutable: bool) -> Argument {
    let name = Ident::new(name, Span::mixed_site());
    let ty = Ident::new(ty, Span::call_site());
    let abi = Ident::new(&format!("RS{ty}"), Span::call_site());

    if mutable {
        Argument {
            abi_type: quote!(*mut #sdk::__abi::#abi),
            rust_type: quote!(&mut #sdk::listeners::#ty),
            value: quote!(unsafe { &mut *#name }),
            name,
        }
    } else {
        Argument {
            abi_type: quote!(*const #sdk::__abi::#abi),
            rust_type: quote!(&#sdk::listeners::#ty),
            value: quote!(unsafe { &*#name }),
            name,
        }
    }
}
