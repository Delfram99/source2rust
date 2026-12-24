#![deny(unsafe_code)]
#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

use proc_macro::TokenStream;
use quote::quote;
use syn::parse_macro_input;

mod attributes;
mod command_gen;
mod config_gen;
mod entity_output_gen;
mod event_gen;
mod handler;
mod interface_gen;
mod listener_gen;
mod plugin_macro;
mod user_message_gen;

/// Declares plugin metadata and lifecycle functions.
///
/// Invoke once per plugin library. The four required metadata entries are `name`,
/// `version`, `author` and `description`; use string literals or compile-time macros
/// such as `env!("CARGO_PKG_VERSION")`. They cannot contain NUL bytes.
/// `dependencies: ["Provider Plugin"]` is optional and uses exact plugin names,
/// not crate or file names. Providers load first and consumers unload first.
/// Omit `chat_prefix` to write your own tags, or set it to a literal such as `"[Shop]"`.
/// Use `chat_prefix: Localizer::new("shop").message("chat.prefix", &[])` to label chat
/// and command replies in the recipient's language. Server replies use the server language.
///
/// | Optional callback | Signature | Behavior |
/// | --- | --- | --- |
/// | `on_load` | `fn(hot_reload: bool) -> bool` | Runs after the host initializes and registers attributed handlers. CS2 game events are available here. Return `false` to reject loading. |
/// | `on_unload` | `fn(hot_reload: bool)` | Release plugin state and signal blocking jobs to finish before runtime shutdown |
/// | `on_map_start` | `fn(map_name: &str)` | Shorthand for an `OnMapStart` listener |
/// | `on_tick` | `fn()` | Shorthand for `OnGameFrame`, only when `simulating` is true |
///
/// All callbacks run on the game thread. Omitted `on_load` succeeds by default;
/// the other omitted callbacks do nothing.
///
/// `hot_reload` is true for individual load/unload/reload operations (manual or automatic)
/// and late host loading, false for normal startup and full host shutdown. Failed-load
/// cleanup receives the same flag as `on_load`.
/// Avoid registering the same callback through both `plugin!` and a listener attribute.
/// See the [CS2 plugin guide](https://docs.rs/source2rust-cs2) for a complete example
/// and the CS2 SDK's `listeners` module for the full lifecycle catalog.
/// Keep `panic = "unwind"` enabled so generated FFI boundaries can catch Rust panics.
#[proc_macro]
pub fn plugin(input: TokenStream) -> TokenStream {
    plugin_macro::expand(parse_macro_input!(input as plugin_macro::PluginInput)).into()
}

/// Declares a shared plugin contract and generates `NameClient` and
/// `NameRegistrar`: `#[plugin_interface(name = "my:service", version = 1)]`.
///
/// Methods must be synchronous declarations with `&self`, no generics or default
/// bodies. Scalars are passed by value; arguments can also use `&str` and `&[u8]`,
/// and results can use `String` or `Vec<u8>`. The SDK's `interfaces` module contains
/// the provider/consumer example and the complete supported-value rules.
#[proc_macro_attribute]
pub fn plugin_interface(attr: TokenStream, item: TokenStream) -> TokenStream {
    finish(interface_gen::expand(attr.into(), parse_macro_input!(item as syn::ItemTrait)))
}

/// Declares a typed configuration and its defaults. Generates Serde, Default and
/// `Settings::load()`. Arguments: `"plugin_folder"[, "config.jsonc"]`.
/// Fields accept `#[config(default = expression)]`; other fields use Default.
#[proc_macro_attribute]
pub fn plugin_config(attr: TokenStream, item: TokenStream) -> TokenStream {
    finish(config_gen::expand(attr.into(), parse_macro_input!(item as syn::ItemStruct)))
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
/// The handler takes a snapshot or a borrowed `GameEvent<'_>` and optionally
/// `GameEventInfo`, just like [`game_event_handler`].
/// Returns an `EventHook`; dropping it leaves the registration active.
/// Use `unregister()` for early removal. The game SDK's `events` module documents
/// supported handler signatures, snapshots and live event access.
#[proc_macro]
pub fn register_event(input: TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();

    finish(
        event_gen::expand(parse_macro_input!(input as event_gen::EventInput))
            .map(|registration| quote!(#sdk::__host::expect_api(#registration, "register_event"))),
    )
}

/// Registers a typed game event handler automatically. Defaults to Post.
///
/// A snapshot parameter selects the event type. To read only selected fields,
/// specify the type in the attribute and take `GameEvent<'_>` instead.
/// Use `#[game_event_handler(pre)]` or `#[game_event_handler(PlayerHurtEvent, pre)]`
/// to run before dispatch. Both forms accept an optional second `GameEventInfo`
/// argument and can return `Action` or `()`.
#[proc_macro_attribute]
pub fn game_event_handler(attr: TokenStream, item: TokenStream) -> TokenStream {
    finish(event_gen::attribute(attr.into(), parse_macro_input!(item as syn::ItemFn)))
}

/// Hooks entity outputs automatically. Defaults to Pre; "*" matches any class or output name.
#[proc_macro_attribute]
pub fn entity_output_hook(attr: TokenStream, item: TokenStream) -> TokenStream {
    finish(entity_output_gen::attribute(attr.into(), parse_macro_input!(item as syn::ItemFn)))
}

/// Registers an entity output handler: `register_entity_output!("*", "OnPressed"[, pre/post], handler)`.
#[proc_macro]
pub fn register_entity_output(input: TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();

    finish(
        entity_output_gen::expand(parse_macro_input!(input as entity_output_gen::Registration))
            .map(|registration| quote!(#sdk::__host::expect_api(#registration, "register_entity_output"))),
    )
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

    finish(
        listener_gen::expand(parse_macro_input!(input as listener_gen::ListenerInput))
            .map(|registration| quote!(#sdk::__host::expect_api(#registration, "register_listener"))),
    )
}

/// Registers a listener automatically when the plugin loads.
///
/// Use `#[listener(OnMapStart)]` or `#[listener(OnMapStart, 10)]` for a custom priority.
/// Higher priorities run first. The default is `0`, as in [`register_listener!`].
/// Choose the listener name and signature from your SDK's `listeners` catalog.
#[proc_macro_attribute]
pub fn listener(attr: TokenStream, item: TokenStream) -> TokenStream {
    finish(listener_gen::expand_attribute(attr.into(), parse_macro_input!(item as syn::ItemFn)))
}

/// Registers a typed command automatically on plugin load.
///
/// Use `#[console_command("rs_name", "Description")]` on a synchronous function
/// with two parameters and no return value. The name and description can be `&str` constants.
/// A player parameter requires a client. Wrap it in `Option` to allow the server console.
/// Both `ServerOnly` and `ClientAndServer` require an optional player.
/// The second parameter can be `&CommandInfo`, `CommandInfo`, `&CommandArgs`, `CommandArgs`
/// or the full command line as `&str`. [`register_command!`] accepts the same handlers.
/// Place `command_helper` and `requires_permissions` below this attribute.
/// Plugin unload removes the command; see the SDK `commands` module for examples.
#[proc_macro_attribute]
pub fn console_command(attr: TokenStream, item: TokenStream) -> TokenStream {
    finish(command_gen::console_command(attr.into(), parse_macro_input!(item as syn::ItemFn)))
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

/// Registers a command listener automatically on plugin load.
///
/// Syntax: `#[command_listener("name")]` or `#[command_listener("name", post)]`.
/// Pre is the default. The handler receives an optional player and `&CommandInfo`
/// and returns `Action` or `()`. Plugin unload removes the listener.
#[proc_macro_attribute]
pub fn command_listener(attr: TokenStream, item: TokenStream) -> TokenStream {
    finish(command_gen::command_listener(attr.into(), parse_macro_input!(item as syn::ItemFn)))
}

/// Builds a panic-guarded low-level callback from a Rust command handler.
///
/// Accepts the same handlers as [`console_command`] for use with the SDK's
/// low-level command registration functions.
#[proc_macro]
pub fn on_command(input: TokenStream) -> TokenStream {
    command_gen::on_command(parse_macro_input!(input as syn::Expr)).into()
}

/// Builds a panic-guarded low-level listener callback.
///
/// The handler receives an optional player and `&CommandInfo`, returning `Action` or `()`.
#[proc_macro]
pub fn on_command_listener(input: TokenStream) -> TokenStream {
    command_gen::on_command_listener(parse_macro_input!(input as syn::Expr)).into()
}

/// Registers a command at runtime: `register_command!(name, description, handler)`.
///
/// Accepts the same handler signatures as [`console_command`]. Untyped closures
/// receive an optional player and `&CommandInfo`. After the handler you can pass
/// `min_args`, `usage`, `who_can_execute`, `requires_permissions` and `group` as
/// named arguments, e.g. `register_command!("rs_kick", "Kick", kick, min_args = 1,
/// requires_permissions = AdminFlags::KICK)`. Unload removes the command.
#[proc_macro]
pub fn register_command(input: TokenStream) -> TokenStream {
    command_gen::register(parse_macro_input!(input as command_gen::Registration)).into()
}

/// Registers a listener at runtime and returns its `CommandHook`.
///
/// Syntax: `hook_command_listener!(name, handler)` or
/// `hook_command_listener!(name, post, handler)`. Pre is the default.
/// Both forms of registration also accept `mode = HookMode::Post`.
/// Call `unregister` to remove it early; dropping the handle alone leaves it registered.
#[proc_macro]
pub fn hook_command_listener(input: TokenStream) -> TokenStream {
    command_gen::register_listener(parse_macro_input!(input as command_gen::ListenerRegistration)).into()
}

/// Registers a user-message hook by numeric ID. The CS2 SDK also accepts
/// names (`&str`) and generated message constants.
/// Modes are `pre`, `post` (default), `incoming` and `direct`, in any ASCII case.
#[proc_macro]
pub fn register_user_message(input: TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();

    finish(
        user_message_gen::expand(parse_macro_input!(input as user_message_gen::Registration))
            .map(|registration| quote!(#sdk::__host::expect_api(#registration, "register_user_message"))),
    )
}

/// Registers a user-message hook on plugin load. Accepts the same IDs and modes as [`register_user_message!`].
#[proc_macro_attribute]
pub fn user_message_handler(attr: TokenStream, item: TokenStream) -> TokenStream {
    finish(user_message_gen::attribute(attr.into(), parse_macro_input!(item as syn::ItemFn)))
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

fn finish(expansion: syn::Result<proc_macro2::TokenStream>) -> TokenStream {
    expansion.unwrap_or_else(syn::Error::into_compile_error).into()
}

fn log(input: TokenStream, level: proc_macro2::TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();
    let arguments = proc_macro2::TokenStream::from(input);

    quote! {
        { let _ = #sdk::__host::log(#sdk::__abi::#level, &::std::format!(#arguments)); }
    }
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
