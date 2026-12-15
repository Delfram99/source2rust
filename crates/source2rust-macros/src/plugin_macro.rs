mod input;

use proc_macro2::TokenStream;
use quote::quote;

pub(crate) use input::PluginInput;

pub(crate) fn expand(input: PluginInput) -> TokenStream {
    let sdk = crate::sdk_path();
    let PluginInput {
        name,
        version,
        author,
        description,
        chat_prefix,
        dependencies,
        on_load,
        on_unload,
        on_map_start,
        on_tick,
    } = input;

    let chat_prefix = chat_prefix.map(|prefix| {
        quote! {
            #sdk::console::__set_chat_prefix(const { #prefix });
        }
    });

    let load = on_load.as_ref().map_or_else(
        || quote!(true),
        |_| {
            quote! {
                let callback: fn(bool) -> bool = on_load;
                callback(_hot_reload)
            }
        },
    );

    let unload = on_unload.as_ref().map(|_| {
        quote! {
            let callback: fn(bool) = on_unload;
            callback(_hot_reload);
        }
    });

    let map_start = on_map_start.as_ref().map(|_| {
        quote! {
            #sdk::register_listener!(OnMapStart, on_map_start);
        }
    });

    let tick = on_tick.as_ref().map(|_| {
        quote! {
            fn __rs_tick(simulating: bool, _: bool, _: bool) {
                let callback: fn() = on_tick;
                if simulating {
                    callback();
                }
            }

            #sdk::register_listener!(OnGameFrame, __rs_tick);
        }
    });

    quote! {
        #[cfg(all(target_os = "linux", target_env = "gnu", not(test)))]
        #sdk::__host::__plugin_tls!();

        const _: () = {
            #on_load
            #on_unload
            #on_map_start
            #on_tick

            extern "C" fn __rs_async_frame(_: bool, _: bool, _: bool) {
                #sdk::__runtime::panic_guard::catch_or_ignore("async frame", || {
                    #sdk::__runtime::tasks::dispatch(false);
                });
            }

            extern "C" fn __rs_async_world(_: bool) {
                #sdk::__runtime::panic_guard::catch_or_ignore("async world update", || {
                    #sdk::__runtime::tasks::dispatch(true);
                });
            }

            #[allow(unsafe_code)]
            fn __rs_register_async() -> Result<(), #sdk::ApiError> {
                let frame = unsafe {
                    #sdk::__host::events::listeners::register(
                        #sdk::__abi::LISTENER_ON_GAME_FRAME,
                        (__rs_async_frame as *const ()).cast(),
                        0,
                    )?
                };

                let world = unsafe {
                    #sdk::__host::events::listeners::register(
                        #sdk::__abi::LISTENER_ON_PRE_WORLD_UPDATE,
                        (__rs_async_world as *const ()).cast(),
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
            unsafe extern "C" fn __rs_on_load(host: *const #sdk::__abi::RSHostApi, _hot_reload: bool) -> bool {
                #sdk::__runtime::panic_guard::catch_or_default("on_load", || {
                    let Some(host) = (unsafe { host.as_ref() }) else {
                        return false;
                    };

                    if !unsafe { #sdk::__host::init_host(host) } {
                        return false;
                    }

                    #chat_prefix
                    #sdk::__runtime::tasks::initialize(__rs_register_async);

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
            unsafe extern "C" fn __rs_on_unload(_hot_reload: bool) {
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

            #[allow(unsafe_code)]
            unsafe extern "C" fn __rs_on_finalize() {
                #sdk::__host::clear_host();

                // SAFETY: Workers have joined and the game thread still owns the
                // library. Run destructors before dlclose takes the loader lock.
                #[cfg(all(target_os = "linux", target_env = "gnu", not(test)))]
                unsafe { #sdk::__host::plugin_tls::cleanup() }
            }

            const fn __rs_metadata(value: &'static [u8]) -> *const ::core::ffi::c_char {
                match ::core::ffi::CStr::from_bytes_with_nul(value) {
                    Ok(value) => value.as_ptr(),
                    Err(_) => panic!("plugin metadata contains a null byte"),
                }
            }

            const API: #sdk::__abi::RSPluginApi = #sdk::__abi::RSPluginApi {
                version: #sdk::__abi::API_VERSION,
                struct_size: ::core::mem::size_of::<#sdk::__abi::RSPluginApi>() as u32,
                info: #sdk::__abi::RSPluginInfo {
                    name: __rs_metadata(concat!(#name, "\0").as_bytes()),
                    version: __rs_metadata(concat!(#version, "\0").as_bytes()),
                    author: __rs_metadata(concat!(#author, "\0").as_bytes()),
                    description: __rs_metadata(concat!(#description, "\0").as_bytes()),
                },
                on_load: Some(__rs_on_load),
                on_unload: Some(__rs_on_unload),
                on_finalize: Some(__rs_on_finalize),
            };

            #[allow(unsafe_code)]
            #[unsafe(no_mangle)]
            extern "C" fn rs_plugin_entry() -> *const #sdk::__abi::RSPluginApi {
                &API
            }

            #[allow(unsafe_code)]
            #[unsafe(no_mangle)]
            extern "C" fn rs_get_plugin_dependency(index: usize) -> *const ::core::ffi::c_char {
                const NAMES: &[*const ::core::ffi::c_char] = &[
                    #(__rs_metadata(concat!(#dependencies, "\0").as_bytes())),*
                ];
                NAMES.get(index).copied().unwrap_or(::core::ptr::null())
            }
        };
    }
}
