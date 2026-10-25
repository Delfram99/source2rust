#![deny(unsafe_code)]
#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

use proc_macro::TokenStream;
use quote::quote;
use syn::parse_macro_input;

mod command_gen;
mod config_gen;
mod entity_output_gen;
mod event_gen;
mod interface_gen;
mod listener_gen;
mod plugin_macro;
mod user_message_gen;

/// Declares a shared plugin contract and generates `NameClient` and
/// `NameRegistrar`: `#[plugin_interface(name = "my:service", version = 1)]`.
///
/// Methods must be synchronous declarations with `&self`, no generics or default
/// bodies. Scalars are passed by value; arguments can also use `&str` and `&[u8]`,
/// and results can use `String` or `Vec<u8>`. The SDK's `interfaces` module contains
/// the provider/consumer example and the complete supported-value rules.
#[proc_macro_attribute]
pub fn plugin_interface(attr: TokenStream, item: TokenStream) -> TokenStream {
    interface_gen::expand(attr.into(), parse_macro_input!(item as syn::ItemTrait))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Declares a typed configuration and its defaults. Generates Serde, Default and
/// `Settings::load()`. Arguments: `"plugin_folder"[, "config.jsonc"]`.
/// Fields accept `#[config(default = expression)]`; other fields use Default.
#[proc_macro_attribute]
pub fn plugin_config(attr: TokenStream, item: TokenStream) -> TokenStream {
    config_gen::expand(attr.into(), parse_macro_input!(item as syn::ItemStruct))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Creates a timer: `add_timer!(seconds, callback[, flags])`.
/// Without flags, the timer runs once and survives map changes.
#[proc_macro]
pub fn add_timer(input: TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();
    let arguments = parse_macro_input!(input with syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated);
    let arguments: Vec<_> = arguments.into_iter().collect();
    let (interval, callback, flags) = match arguments.as_slice() {
        [interval, callback] => (interval, callback, quote!(#sdk::timers::TimerFlags::empty())),
        [interval, callback, flags] => (interval, callback, quote!(#flags)),
        _ => {
            return syn::Error::new(proc_macro2::Span::call_site(), "expected interval, callback, and optional flags")
                .into_compile_error()
                .into();
        }
    };

    quote!(#sdk::timers::add_timer(#interval, #callback, #flags)).into()
}

/// Registers a typed game event handler. Defaults to Post: `register_event!(PlayerDeathEvent, handler)`.
///
/// Supply `pre` or `post` before the handler to select timing explicitly.
/// Returns an `EventHook`; dropping it leaves the registration active.
/// Use `unregister()` for early removal. The game SDK's `events` module documents
/// supported handler signatures, snapshots and live event access.
#[proc_macro]
pub fn register_event(input: TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();
    event_gen::expand(parse_macro_input!(input as event_gen::EventInput))
        .map(|registration| quote!(#sdk::__host::expect_api(#registration, "register_event")))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Registers a typed game event handler automatically. Defaults to Post.
///
/// Use `#[game_event_handler(pre)]` for changes before dispatch. The first handler
/// argument is a generated event snapshot; an optional second `GameEventInfo`
/// argument provides live event access. Returning `Action` is optional.
/// Changing snapshot fields does not change the engine event.
#[proc_macro_attribute]
pub fn game_event_handler(attr: TokenStream, item: TokenStream) -> TokenStream {
    event_gen::attribute(attr.into(), parse_macro_input!(item as syn::ItemFn))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Hooks entity outputs automatically. Defaults to Pre; "*" matches any class or output name.
#[proc_macro_attribute]
pub fn entity_output_hook(attr: TokenStream, item: TokenStream) -> TokenStream {
    entity_output_gen::attribute(attr.into(), parse_macro_input!(item as syn::ItemFn))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Registers an entity output handler: `register_entity_output!("*", "OnPressed"[, pre/post], handler)`.
#[proc_macro]
pub fn register_entity_output(input: TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();
    entity_output_gen::expand(parse_macro_input!(input as entity_output_gen::Registration))
        .map(|registration| quote!(#sdk::__host::expect_api(#registration, "register_entity_output")))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Declares plugin metadata and lifecycle functions.
///
/// Invoke once per plugin library. The four required metadata entries are `name`,
/// `version`, `author` and `description`; use string literals or compile-time macros
/// such as `env!("CARGO_PKG_VERSION")`. They cannot contain NUL bytes.
/// `dependencies: ["Provider Plugin"]` is optional and uses exact plugin names,
/// not crate or file names. Providers load first and consumers unload first.
///
/// | Optional callback | Signature | Behavior |
/// | --- | --- | --- |
/// | `on_load` | `fn(hot_reload: bool) -> bool` | Runs after host initialization and attributed registrations; `false` rejects loading |
/// | `on_unload` | `fn(hot_reload: bool)` | Release plugin state and signal blocking jobs to finish before runtime shutdown |
/// | `on_map_start` | `fn(map_name: &str)` | Shorthand for an `OnMapStart` listener |
/// | `on_tick` | `fn()` | Shorthand for `OnGameFrame`, only when `simulating` is true |
///
/// All callbacks run on the game thread. Omitted `on_load` succeeds by default;
/// the other omitted callbacks do nothing.
///
/// `hot_reload` is true for individual load/unload/reload operations (manual or automatic)
/// and late host loading, false for normal startup and full host shutdown. Failed-load
/// cleanup receives the same flag as `on_load`. Signatures without the boolean remain
/// supported. Older hosts always supply false through the legacy entry point.
/// Do not also register the same work
/// through listener attributes. See the SDK crate's introduction for a complete
/// plugin example, and its `listeners` module for the full lifecycle catalog.
/// Keep `panic = "unwind"` enabled so generated FFI boundaries can catch Rust panics.
#[proc_macro]
pub fn plugin(input: TokenStream) -> TokenStream {
    plugin_macro::expand(parse_macro_input!(input as plugin_macro::PluginInput)).into()
}

/// Registers a Rust function, with optional listener priority.
///
/// Syntax: `register_listener!(OnMapStart, handler)` or
/// `register_listener!(OnMapStart, handler, 10)`. The SDK's `listeners` module
/// contains the complete listener catalog and exact handler signatures.
/// Higher priorities run first; the default is `0`.
///
/// Call from the active plugin on the game thread. The returned `ListenerHandle`
/// supports explicit unregistration; dropping it leaves the registration intact.
/// Plugin unload removes the registration automatically.
#[proc_macro]
pub fn register_listener(input: TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();
    listener_gen::expand(parse_macro_input!(input as listener_gen::ListenerInput))
        .map(|registration| quote!(#sdk::__host::expect_api(#registration, "register_listener")))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Registers a listener automatically when the plugin loads.
///
/// Syntax: `#[listener(OnMapStart)]` on a module-level function. Choose the
/// listener name and handler signature from your SDK's `listeners` catalog.
/// The attribute accepts only the name; Pre/Post timing is part of that name
/// where supported. The plugin entry point registers the handler at priority `0`.
/// Use `register_listener!` instead for conditional registration or a custom priority.
#[proc_macro_attribute]
pub fn listener(attr: TokenStream, item: TokenStream) -> TokenStream {
    listener_gen::expand_attribute(parse_macro_input!(attr as syn::Ident), parse_macro_input!(item as syn::ItemFn))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Formats an informational server log message with standard `format!` arguments.
///
/// Example: `info!("Loaded {} items", count)`. Import from your SDK prelude.
#[proc_macro]
pub fn info(input: TokenStream) -> TokenStream {
    log(input, quote!(LOG_INFO))
}

/// Formats a warning-level server log message with standard `format!` arguments.
#[proc_macro]
pub fn warn(input: TokenStream) -> TokenStream {
    log(input, quote!(LOG_WARN))
}

/// Formats an error-level server log message with standard `format!` arguments.
#[proc_macro]
pub fn error(input: TokenStream) -> TokenStream {
    log(input, quote!(LOG_ERROR))
}

/// Registers a typed command automatically on plugin load.
///
/// Syntax: `#[console_command("s2r_name", "Description")]`. The handler receives
/// `Option<PlayerController>` and `&CommandInfo` from the selected SDK.
/// Place `command_helper` and `requires_permissions` below this attribute.
/// Plugin unload removes the command; see the SDK `commands` module for examples.
#[proc_macro_attribute]
pub fn console_command(attr: TokenStream, item: TokenStream) -> TokenStream {
    command_gen::console_command(attr.into(), parse_macro_input!(item as syn::ItemFn))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Configures validation for the preceding `console_command` attribute.
///
/// Options are `min_args`, `usage`, `who_can_execute` (`ClientOnly`, `ServerOnly`,
/// or `ClientAndServer`) and the admin command `group`. Argument validation runs
/// before the handler. This helper must appear below `#[console_command(...)]`.
#[proc_macro_attribute]
pub fn command_helper(_: TokenStream, item: TokenStream) -> TokenStream {
    syn::Error::new_spanned(
        proc_macro2::TokenStream::from(item),
        "place #[command_helper] below #[console_command]",
    )
    .to_compile_error()
    .into()
}

/// Registers a command listener automatically on plugin load.
///
/// Syntax: `#[command_listener("name")]` or add `mode = HookMode::Post`.
/// Pre is the default. The handler receives an optional player and `&CommandInfo`
/// and returns `Action` or `()`. Plugin unload removes the listener.
#[proc_macro_attribute]
pub fn command_listener(attr: TokenStream, item: TokenStream) -> TokenStream {
    command_gen::command_listener(attr.into(), parse_macro_input!(item as syn::ItemFn))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Builds a panic-guarded low-level callback from a Rust command handler.
///
/// The handler receives an optional player and the full command text as `&str`.
/// Use with the SDK command registration functions, not with automatic attributes.
#[proc_macro]
pub fn on_command(input: TokenStream) -> TokenStream {
    let handler = parse_macro_input!(input as syn::Expr);
    let info = syn::Ident::new("info", proc_macro2::Span::mixed_site());
    command_gen::callback(quote!(#handler), false, quote!(#info.arguments().full()), false, quote!()).into()
}

/// Builds a panic-guarded low-level listener callback.
///
/// The handler receives an optional player and `&CommandInfo`, returning `Action` or `()`.
#[proc_macro]
pub fn on_command_listener(input: TokenStream) -> TokenStream {
    let handler = parse_macro_input!(input as syn::Expr);
    let info = syn::Ident::new("info", proc_macro2::Span::mixed_site());
    command_gen::callback(quote!(#handler), true, quote!(&#info), false, quote!()).into()
}

/// Registers a command at runtime: `register_command!(name, description, handler)`.
///
/// The manual handler receives an optional player and the full command text, unlike
/// the automatic `console_command` handler's `&CommandInfo`. Unload removes the command.
#[proc_macro]
pub fn register_command(input: TokenStream) -> TokenStream {
    command_gen::register(parse_macro_input!(input as command_gen::Registration)).into()
}

/// Alias of [`register_command!`] with the same arguments and handler signature.
#[proc_macro]
pub fn hook_command(input: TokenStream) -> TokenStream {
    register_command(input)
}

/// Registers a listener at runtime and returns its `CommandHook`.
///
/// Syntax: `hook_command_listener!(name, handler)` or
/// `hook_command_listener!(name, mode = HookMode::Post, handler)`. Pre is the default.
/// Call `unregister` to remove it early; dropping the handle alone leaves it registered.
#[proc_macro]
pub fn hook_command_listener(input: TokenStream) -> TokenStream {
    command_gen::register_listener(parse_macro_input!(input as command_gen::ListenerRegistration)).into()
}

fn log(input: TokenStream, level: proc_macro2::TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();
    let arguments = proc_macro2::TokenStream::from(input);
    quote! {
        { let _ = #sdk::__host::log(#sdk::__abi::#level, &::std::format!(#arguments)); }
    }
    .into()
}

/// Registers a UserMessage hook by string literal, enum or numeric ID. Defaults to Post; accepts pre/post or incoming in any ASCII case.
#[proc_macro]
pub fn register_user_message(input: TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();
    user_message_gen::expand(parse_macro_input!(input as user_message_gen::Registration))
        .map(|registration| quote!(#sdk::__host::expect_api(#registration, "register_user_message")))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Registers a UserMessage hook by string literal, enum or numeric ID when the plugin loads. Defaults to Post; incoming selects client-to-server filtering.
#[proc_macro_attribute]
pub fn user_message_handler(attr: TokenStream, item: TokenStream) -> TokenStream {
    user_message_gen::attribute(attr.into(), parse_macro_input!(item as syn::ItemFn))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Requires every specified admin flag. Place below `#[console_command]`.
#[proc_macro_attribute]
pub fn requires_permissions(_: TokenStream, item: TokenStream) -> TokenStream {
    syn::Error::new_spanned(
        proc_macro2::TokenStream::from(item),
        "place #[requires_permissions] below #[console_command]",
    )
    .to_compile_error()
    .into()
}

/// Resolve the SDK facade in the consuming manifest, including renamed dependencies.
/// Integration tests and doctests of an SDK use its public crate name as well.
fn sdk_path() -> syn::Path {
    for package in ["source2rust-cs2", "source2rust-sdk"] {
        match proc_macro_crate::crate_name(package) {
            Ok(proc_macro_crate::FoundCrate::Name(name)) => {
                let name = syn::Ident::new(&name, proc_macro2::Span::call_site());
                return syn::parse_quote!(::#name);
            }
            Ok(proc_macro_crate::FoundCrate::Itself) => {
                let name = syn::Ident::new(&package.replace('-', "_"), proc_macro2::Span::call_site());
                return syn::parse_quote!(::#name);
            }
            Err(_) => {}
        }
    }
    // Keeps syntax-only macro tests independent of an SDK dependency.
    syn::parse_quote!(::source2rust_sdk)
}
