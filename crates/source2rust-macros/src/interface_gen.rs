mod method;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::{ItemTrait, LitInt, LitStr};

pub(crate) fn expand(arguments: TokenStream, mut item: ItemTrait) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
    let (name, version) = interface_options(arguments, &item.ident)?;

    if item.unsafety.is_some()
        || item.modifiers.auto_token.is_some()
        || !item.generics.params.is_empty()
        || item.generics.where_clause.is_some()
        || !item.supertraits.is_empty()
    {
        return Err(syn::Error::new_spanned(
            &item,
            "interfaces must be plain traits without generics or supertraits",
        ));
    }

    let trait_name = &item.ident;
    if item.items.is_empty() {
        return Err(syn::Error::new_spanned(trait_name, "an interface must declare at least one method"));
    }

    let visibility = std::mem::replace(&mut item.vis, syn::parse_quote!(pub));
    let client = format_ident!("{trait_name}Client");
    let registrar = format_ident!("{trait_name}Registrar");
    let module = format_ident!("__rs_interface_{trait_name}");

    let mut contract = String::from("rs-interface/1;");
    let mut structures = Vec::new();
    let mut arms = Vec::new();
    let mut methods = Vec::new();

    for (index, member) in item.items.iter().enumerate() {
        let method = method::expand(index, member, &sdk)?;
        contract.push_str(&method.contract);
        structures.push(method.layout);
        arms.push(method.dispatch_arm);
        methods.push(method.implementation);
    }

    Ok(quote! {
        #visibility use #module::{#trait_name, #client, #registrar};
        #[doc(hidden)]
        #[allow(unsafe_code, non_snake_case)]
        mod #module {
            #item

            #(#structures)*
            #[doc = concat!("Cached game-thread client for [`", stringify!(#trait_name), "`].")]
            ///
            /// Import the interface trait to call its methods. This client does not keep
            /// the provider loaded or reconnect after a reload. Resolve it again when a
            /// new provider is registered; a call through a stale client panics.
            #[derive(Clone, Copy, Debug)]
            pub struct #client { handle: #sdk::__host::interfaces::InterfaceHandle }

            impl #client {
                /// Exact service name used to look up the provider.
                pub const NAME: &'static str = #name;
                /// Exact required interface version; this is not a minimum version.
                pub const VERSION: u32 = #version;
                /// Generated wire signature checked in addition to name and version.
                pub const CONTRACT: &'static str = #contract;

                /// Cache the client for a declared dependency. For an optional
                /// provider, look it up when needed so reloads are picked up.
                ///
                /// Returns `None` for a missing provider or a version/contract mismatch.
                /// Requires the initialized host API on the game thread.
                pub fn get() -> Option<Self> {
                    #sdk::__host::interfaces::find(Self::NAME, Self::VERSION, Self::CONTRACT).map(|handle| Self { handle })
                }
            }

            impl #trait_name for #client { #(#methods)* }
            #[doc = concat!("Registers the owning provider for [`", stringify!(#trait_name), "`].")]
            pub struct #registrar;

            impl #registrar {
                /// Transfers the provider to the host until this plugin unloads.
                ///
                /// Call on the game thread from the active provider plugin, normally
                /// during `on_load`. Registration failures panic; no handle must be retained.
                pub fn register(provider: impl #trait_name + 'static) {
                    unsafe {
                        #sdk::__host::interfaces::register(#client::NAME, #client::VERSION, #client::CONTRACT, provider, dispatch)
                    };
                }
            }

            unsafe fn dispatch<T: #trait_name>(
                provider: &T,
                method: u32,
                arguments: *const ::core::ffi::c_void,
                output: *mut ::core::ffi::c_void
            ) -> bool {
                match method { #(#arms,)* _ => false }
            }
        }
    })
}

fn interface_options(arguments: TokenStream, trait_name: &syn::Ident) -> syn::Result<(LitStr, u32)> {
    let mut name = None;
    let mut version = None;

    syn::meta::parser(|meta| {
        if meta.path.is_ident("name") && name.is_none() {
            name = Some(meta.value()?.parse::<LitStr>()?);
        } else if meta.path.is_ident("version") && version.is_none() {
            version = Some(meta.value()?.parse::<LitInt>()?);
        } else {
            return Err(meta.error("expected name = \"namespace:service\", version = 1"));
        }

        Ok(())
    })
    .parse2(arguments)?;

    let name = name.ok_or_else(|| syn::Error::new_spanned(trait_name, "missing interface name"))?;

    if name.value().is_empty() || name.value().contains('\0') {
        return Err(syn::Error::new_spanned(name, "interface name must be nonempty without null bytes"));
    }

    let version = version
        .ok_or_else(|| syn::Error::new_spanned(trait_name, "missing interface version"))?
        .base10_parse::<u32>()?;

    Ok((name, version))
}
