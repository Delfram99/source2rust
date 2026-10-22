#![deny(unsafe_code)]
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
#[proc_macro]
pub fn register_event(input: TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();
    event_gen::expand(parse_macro_input!(input as event_gen::EventInput))
        .map(|registration| quote!(#sdk::__host::expect_api(#registration, "register_event")))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Registers a typed game event handler automatically. Defaults to Post.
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
#[proc_macro]
pub fn plugin(input: TokenStream) -> TokenStream {
    plugin_macro::expand(parse_macro_input!(input as plugin_macro::PluginInput)).into()
}

/// Registers a Rust function, with optional listener priority.
#[proc_macro]
pub fn register_listener(input: TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();
    listener_gen::expand(parse_macro_input!(input as listener_gen::ListenerInput))
        .map(|registration| quote!(#sdk::__host::expect_api(#registration, "register_listener")))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Registers a listener automatically when the plugin loads.
#[proc_macro_attribute]
pub fn listener(attr: TokenStream, item: TokenStream) -> TokenStream {
    listener_gen::expand_attribute(parse_macro_input!(attr as syn::Ident), parse_macro_input!(item as syn::ItemFn))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro]
pub fn info(input: TokenStream) -> TokenStream {
    log(input, quote!(LOG_INFO))
}

#[proc_macro]
pub fn warn(input: TokenStream) -> TokenStream {
    log(input, quote!(LOG_WARN))
}

#[proc_macro]
pub fn error(input: TokenStream) -> TokenStream {
    log(input, quote!(LOG_ERROR))
}

#[proc_macro_attribute]
pub fn console_command(attr: TokenStream, item: TokenStream) -> TokenStream {
    command_gen::console_command(attr.into(), parse_macro_input!(item as syn::ItemFn))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro_attribute]
pub fn command_helper(_: TokenStream, item: TokenStream) -> TokenStream {
    syn::Error::new_spanned(
        proc_macro2::TokenStream::from(item),
        "place #[command_helper] below #[console_command]",
    )
    .to_compile_error()
    .into()
}

#[proc_macro_attribute]
pub fn command_listener(attr: TokenStream, item: TokenStream) -> TokenStream {
    command_gen::command_listener(attr.into(), parse_macro_input!(item as syn::ItemFn))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro]
pub fn on_command(input: TokenStream) -> TokenStream {
    let handler = parse_macro_input!(input as syn::Expr);
    let info = syn::Ident::new("info", proc_macro2::Span::mixed_site());
    command_gen::callback(quote!(#handler), false, quote!(#info.arguments().full()), false, quote!()).into()
}

#[proc_macro]
pub fn on_command_listener(input: TokenStream) -> TokenStream {
    let handler = parse_macro_input!(input as syn::Expr);
    let info = syn::Ident::new("info", proc_macro2::Span::mixed_site());
    command_gen::callback(quote!(#handler), true, quote!(&#info), false, quote!()).into()
}

#[proc_macro]
pub fn register_command(input: TokenStream) -> TokenStream {
    command_gen::register(parse_macro_input!(input as command_gen::Registration)).into()
}

#[proc_macro]
pub fn hook_command(input: TokenStream) -> TokenStream {
    register_command(input)
}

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

/// Registers a UserMessage hook by string literal, enum or numeric ID. Defaults to Post; accepts pre/post in any ASCII case.
#[proc_macro]
pub fn register_user_message(input: TokenStream) -> TokenStream {
    let sdk = crate::sdk_path();
    user_message_gen::expand(parse_macro_input!(input as user_message_gen::Registration))
        .map(|registration| quote!(#sdk::__host::expect_api(#registration, "register_user_message")))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Registers a UserMessage hook by string literal, enum or numeric ID when the plugin loads. Defaults to Post.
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
