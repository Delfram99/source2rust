use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, ItemFn, Token};

pub(crate) struct PluginInput {
    name: Expr,
    version: Expr,
    author: Expr,
    description: Expr,
    dependencies: Vec<syn::LitStr>,
    on_load: Option<ItemFn>,
    on_unload: Option<ItemFn>,
    on_map_start: Option<ItemFn>,
    on_tick: Option<ItemFn>,
}

fn set_once<T>(slot: &mut Option<T>, value: T, name: &Ident) -> syn::Result<()> {
    if slot.replace(value).is_some() {
        return Err(syn::Error::new_spanned(name, format!("duplicate '{name}'")));
    }
    Ok(())
}

impl Parse for PluginInput {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut name = None;
        let mut version = None;
        let mut author = None;
        let mut description = None;
        let mut dependencies = None;
        let mut on_load = None;
        let mut on_unload = None;
        let mut on_map_start = None;
        let mut on_tick = None;

        while !input.is_empty() {
            if input.peek(Ident) && input.peek2(Token![:]) {
                let key: Ident = input.parse()?;
                input.parse::<Token![:]>()?;
                let value = input.parse::<Expr>()?;
                let slot = match key.to_string().as_str() {
                    "name" => &mut name,
                    "version" => &mut version,
                    "author" => &mut author,
                    "description" => &mut description,
                    "dependencies" => &mut dependencies,
                    _ => {
                        return Err(syn::Error::new_spanned(
                            key,
                            "expected name, version, author, description or dependencies",
                        ));
                    }
                };
                set_once(slot, value, &key)?;
            } else {
                let function: ItemFn = input.parse()?;
                let key = function.sig.ident.clone();
                let slot = match key.to_string().as_str() {
                    "on_load" => &mut on_load,
                    "on_unload" => &mut on_unload,
                    "on_map_start" => &mut on_map_start,
                    "on_tick" => &mut on_tick,
                    _ => return Err(syn::Error::new_spanned(key, "expected on_load, on_unload, on_map_start or on_tick")),
                };
                set_once(slot, function, &key)?;
            }

            input.parse::<Option<Token![,]>>()?;
        }

        let mut dependency_names = Vec::new();
        if let Some(dependencies) = dependencies {
            let Expr::Array(array) = dependencies else {
                return Err(syn::Error::new_spanned(dependencies, "expected dependencies: [\"Plugin Name\"]"));
            };
            for entry in array.elems {
                let Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(name), ..
                }) = entry
                else {
                    return Err(syn::Error::new_spanned(entry, "dependency names must be string literals"));
                };
                if name.value().trim().is_empty() || name.value().contains('\0') {
                    return Err(syn::Error::new_spanned(name, "dependency name must be nonempty without null bytes"));
                }
                dependency_names.push(name);
            }
        }
        Ok(Self {
            name: name.ok_or_else(|| input.error("missing name"))?,
            version: version.ok_or_else(|| input.error("missing version"))?,
            author: author.ok_or_else(|| input.error("missing author"))?,
            description: description.ok_or_else(|| input.error("missing description"))?,
            dependencies: dependency_names,
            on_load,
            on_unload,
            on_map_start,
            on_tick,
        })
    }
}

pub(crate) fn expand(input: PluginInput) -> TokenStream {
    let sdk = crate::sdk_path();
    let PluginInput {
        name,
        version,
        author,
        description,
        dependencies,
        on_load,
        on_unload,
        on_map_start,
        on_tick,
    } = input;

    let load = on_load.as_ref().map_or_else(
        || quote!(true),
        |function| {
            if function.sig.inputs.is_empty() {
                quote! {
                    let callback: fn() -> bool = on_load;
                    callback()
                }
            } else {
                quote! {
                    let callback: fn(bool) -> bool = on_load;
                    callback(_hot_reload)
                }
            }
        },
    );

    let unload = on_unload.as_ref().map(|function| {
        if function.sig.inputs.is_empty() {
            quote! {
                let callback: fn() = on_unload;
                callback();
            }
        } else {
            quote! {
                let callback: fn(bool) = on_unload;
                callback(_hot_reload);
            }
        }
    });

    let map_start = on_map_start.as_ref().map(|_| {
        quote! {
            #sdk::register_listener!(OnMapStart, on_map_start);
        }
    });

    let tick = on_tick.as_ref().map(|_| {
        quote! {
            fn __s2r_tick(simulating: bool, _: bool, _: bool) {
                let callback: fn() = on_tick;
                if simulating {
                    callback();
                }
            }

            #sdk::register_listener!(OnGameFrame, __s2r_tick);
        }
    });

    quote! {
        const _: () = {
            #on_load
            #on_unload
            #on_map_start
            #on_tick

            extern "C" fn __s2r_async_frame(_: bool, _: bool, _: bool) {
                #sdk::__runtime::panic_guard::catch_or_ignore("async frame", || {
                    #sdk::__runtime::tasks::dispatch(false);
                });
            }

            extern "C" fn __s2r_async_world(_: bool) {
                #sdk::__runtime::panic_guard::catch_or_ignore("async world update", || {
                    #sdk::__runtime::tasks::dispatch(true);
                });
            }

            #[allow(unsafe_code)]
            fn __s2r_register_async() -> Result<(), #sdk::ApiError> {
                let frame = unsafe {
                    #sdk::__host::events::listeners::register(
                        #sdk::__abi::LISTENER_ON_GAME_FRAME,
                        (__s2r_async_frame as *const ()).cast(),
                        0,
                    )?
                };
                let world = unsafe {
                    #sdk::__host::events::listeners::register(
                        #sdk::__abi::LISTENER_ON_PRE_WORLD_UPDATE,
                        (__s2r_async_world as *const ()).cast(),
                        0,
                    )
                };
                if let Err(error) = world {
                    frame.unregister();
                    return Err(error);
                }
                Ok(())
            }

            #[allow(unsafe_code)]
            unsafe extern "C" fn __s2r_on_load(host: *const #sdk::__abi::S2RHostApi, _hot_reload: bool) -> bool {
                #sdk::__runtime::panic_guard::catch_or_default("on_load", || {
                    let Some(host) = (unsafe { host.as_ref() }) else {
                        return false;
                    };
                    // Rust TLS can keep the library mapped after dlclose. Rebind on each load;
                    // the previous host stayed available for the core's callback cleanup.
                    #sdk::__host::clear_host();
                    if !unsafe { #sdk::__host::init_host(host) } {
                        return false;
                    }

                    #sdk::__runtime::tasks::initialize(__s2r_register_async);

                    if let Err(error) = #sdk::__host::events::listeners::register_all() {
                        #sdk::error!("Cannot register listeners: {error}");
                        return false;
                    }

                    if let Err(error) = #sdk::__host::events::game_events::register_all() {
                        #sdk::error!("Cannot register game events: {error}");
                        return false;
                    }

                    if let Err(error) = #sdk::__host::events::entity_outputs::register_all() {
                        #sdk::error!("Cannot register entity outputs: {error}");
                        return false;
                    }

                    if let Err(error) = #sdk::__host::events::commands::register_all() {
                        #sdk::error!("Cannot register commands: {error}");
                        return false;
                    }

                    if let Err(error) = #sdk::__host::user_messages::register_all() {
                        #sdk::error!("Cannot register user messages: {error}");
                        return false;
                    }

                    #map_start
                    #tick

                    #load
                })
            }

            #[allow(unsafe_code)]
            unsafe extern "C" fn __s2r_on_unload(_hot_reload: bool) {
                if !#sdk::__host::is_initialized() {
                    return;
                }

                #sdk::__runtime::panic_guard::catch_or_ignore("on_unload", || {
                    #unload
                });
                #sdk::__runtime::tasks::shutdown();
                #sdk::__runtime::panic_guard::catch_or_ignore("SDK shutdown", || {
                    #sdk::__shutdown();
                });
            }

            const fn __s2r_metadata(value: &'static [u8]) -> *const ::core::ffi::c_char {
                match ::core::ffi::CStr::from_bytes_with_nul(value) {
                    Ok(value) => value.as_ptr(),
                    Err(_) => panic!("plugin metadata contains a null byte"),
                }
            }

            const API: #sdk::__abi::S2RPluginApi = #sdk::__abi::S2RPluginApi {
                version: #sdk::__abi::API_VERSION,
                struct_size: ::core::mem::size_of::<#sdk::__abi::S2RPluginApi>() as u32,
                info: #sdk::__abi::S2RPluginInfo {
                    name: __s2r_metadata(concat!(#name, "\0").as_bytes()),
                    version: __s2r_metadata(concat!(#version, "\0").as_bytes()),
                    author: __s2r_metadata(concat!(#author, "\0").as_bytes()),
                    description: __s2r_metadata(concat!(#description, "\0").as_bytes()),
                },
                on_load: Some(__s2r_legacy_load),
                on_unload: Some(__s2r_legacy_unload),
            };

            #[allow(unsafe_code)]
            unsafe extern "C" fn __s2r_legacy_load(host: *const #sdk::__abi::S2RHostApi) -> bool {
                unsafe { __s2r_on_load(host, false) }
            }

            #[allow(unsafe_code)]
            unsafe extern "C" fn __s2r_legacy_unload() {
                unsafe { __s2r_on_unload(false) };
            }

            #[allow(unsafe_code)]
            #[unsafe(no_mangle)]
            extern "C" fn s2r_get_plugin_lifecycle_api(version: u32) -> *const #sdk::__abi::S2RPluginLifecycleApi {
                const LIFECYCLE: #sdk::__abi::S2RPluginLifecycleApi = #sdk::__abi::S2RPluginLifecycleApi {
                    version: #sdk::__abi::API_VERSION,
                    struct_size: ::core::mem::size_of::<#sdk::__abi::S2RPluginLifecycleApi>() as u32,
                    on_load: Some(__s2r_on_load),
                    on_unload: Some(__s2r_on_unload),
                };
                if version == #sdk::__abi::API_VERSION {
                    &LIFECYCLE
                } else {
                    ::core::ptr::null()
                }
            }

            #[allow(unsafe_code)]
            #[unsafe(no_mangle)]
            extern "C" fn s2r_get_plugin_api(version: u32) -> *const #sdk::__abi::S2RPluginApi {
                if version == #sdk::__abi::API_VERSION {
                    &API
                } else {
                    ::core::ptr::null()
                }
            }

            #[allow(unsafe_code)]
            #[unsafe(no_mangle)]
            extern "C" fn s2r_get_plugin_dependency(index: usize) -> *const ::core::ffi::c_char {
                const NAMES: &[*const ::core::ffi::c_char] = &[
                    #(__s2r_metadata(concat!(#dependencies, "\0").as_bytes())),*
                ];
                NAMES.get(index).copied().unwrap_or(::core::ptr::null())
            }
        };
    }
}
