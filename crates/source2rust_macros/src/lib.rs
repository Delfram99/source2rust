#![deny(unsafe_code)]

use proc_macro::TokenStream;
use quote::quote;
use syn::parse_macro_input;

mod event_gen;
mod listener_gen;
mod plugin_macro;

/// Registers a typed game event handler: `register_event!(PlayerDeathEvent, pre, handler)`.
#[proc_macro]
pub fn register_event(input: TokenStream) -> TokenStream {
    event_gen::expand(parse_macro_input!(input as event_gen::EventInput))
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

/// Declares plugin metadata and lifecycle functions.
#[proc_macro]
pub fn plugin(input: TokenStream) -> TokenStream {
    plugin_macro::expand(parse_macro_input!(input as plugin_macro::PluginInput)).into()
}

/// Registers a Rust function, with optional listener priority.
#[proc_macro]
pub fn register_listener(input: TokenStream) -> TokenStream {
    listener_gen::expand(parse_macro_input!(input as listener_gen::ListenerInput))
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

fn log(input: TokenStream, level: proc_macro2::TokenStream) -> TokenStream {
    let arguments = proc_macro2::TokenStream::from(input);
    quote! {
        { let _ = ::source2rust_sdk::__host::log(::source2rust_sdk::__abi::#level, &::std::format!(#arguments)); }
    }
    .into()
}
