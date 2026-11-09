use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::{FnArg, ItemTrait, LitInt, LitStr, Pat, ReturnType, TraitItem, Type};

#[derive(Clone, Copy)]
enum WireType {
    Scalar,
    Str,
    Bytes,
    String,
    Vec,
    Unit,
}

fn wire_type(ty: &Type, output: bool) -> syn::Result<(WireType, String)> {
    if let Type::Path(path) = ty
        && path.qself.is_none()
        && path.path.segments.len() == 1
    {
        let segment = &path.path.segments[0];
        let name = segment.ident.to_string();
        if segment.arguments.is_empty() {
            if matches!(
                name.as_str(),
                "bool" | "u8" | "i8" | "u16" | "i16" | "u32" | "i32" | "u64" | "i64" | "usize" | "isize" | "f32" | "f64"
            ) {
                return Ok((WireType::Scalar, name));
            }
            if output && name == "String" {
                return Ok((WireType::String, name));
            }
        }
        if output && name == "Vec" && quote!(#ty).to_string().replace(' ', "") == "Vec<u8>" {
            return Ok((WireType::Vec, "Vec<u8>".into()));
        }
    }
    if !output
        && let Type::Reference(reference) = ty
        && reference.mutability.is_none()
        && reference.lifetime.is_none()
    {
        let element = &reference.elem;
        match quote!(#element).to_string().replace(' ', "").as_str() {
            "str" => return Ok((WireType::Str, "&str".into())),
            "[u8]" => return Ok((WireType::Bytes, "&[u8]".into())),
            _ => {}
        }
    }
    if output && matches!(ty, Type::Tuple(tuple) if tuple.elems.is_empty()) {
        return Ok((WireType::Unit, "()".into()));
    }
    Err(syn::Error::new_spanned(
        ty,
        "interface types: numeric primitives, bool, &str or &[u8] arguments; primitive, (), String or Vec<u8> results",
    ))
}

pub(crate) fn expand(arguments: TokenStream, item: ItemTrait) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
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

    let name = name.ok_or_else(|| syn::Error::new_spanned(&item.ident, "missing interface name"))?;
    if name.value().is_empty() || name.value().contains('\0') {
        return Err(syn::Error::new_spanned(name, "interface name must be nonempty without null bytes"));
    }

    let version = version
        .ok_or_else(|| syn::Error::new_spanned(&item.ident, "missing interface version"))?
        .base10_parse::<u32>()?;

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

    let visibility = &item.vis;
    let client = format_ident!("{trait_name}Client");
    let registrar = format_ident!("{trait_name}Registrar");
    let module = format_ident!("__s2r_interface_{trait_name}");

    let mut contract = String::from("s2r-interface/1;");
    let mut structures = Vec::new();
    let mut arms = Vec::new();
    let mut methods = Vec::new();

    for (index, member) in item.items.iter().enumerate() {
        let TraitItem::Fn(method) = member else {
            return Err(syn::Error::new_spanned(member, "interfaces contain only methods"));
        };
        let sig = &method.sig;
        if method.default.is_some()
            || !matches!(sig.safety, syn::Safety::Default)
            || sig.asyncness.is_some()
            || sig.abi.is_some()
            || sig.constness.is_some()
            || sig.variadic.is_some()
            || !sig.generics.params.is_empty()
            || sig.generics.where_clause.is_some()
        {
            return Err(syn::Error::new_spanned(
                sig,
                "interface methods must be synchronous declarations without generics",
            ));
        }
        // Conditional methods would change indices without changing the contract.
        if method.attrs.iter().any(|attr| !attr.path().is_ident("doc")) {
            return Err(syn::Error::new_spanned(
                method,
                "only documentation attributes are supported on interface methods",
            ));
        }
        if !matches!(sig.inputs.first(), Some(FnArg::Receiver(receiver)) if quote!(#receiver).to_string().replace(' ', "") == "&self") {
            return Err(syn::Error::new_spanned(
                sig,
                "interface methods must take &self; use interior mutability for provider state",
            ));
        }
        let args_type = format_ident!("Arguments{index}");
        let method_id = index as u32;
        let method_name = &sig.ident;
        let mut fields = Vec::new();
        let mut values = Vec::new();
        let mut invoke_args = Vec::new();
        contract.push_str(&format!("{method_name}("));
        for (argument_index, argument) in sig.inputs.iter().skip(1).enumerate() {
            let FnArg::Typed(argument) = argument else {
                return Err(syn::Error::new_spanned(argument, "expected a named argument"));
            };
            let Pat::Ident(pattern) = argument.pat.as_ref() else {
                return Err(syn::Error::new_spanned(argument, "expected a named argument"));
            };
            if pattern.by_ref.is_some() || pattern.subpat.is_some() || !argument.attrs.is_empty() {
                return Err(syn::Error::new_spanned(argument, "expected a plain named argument"));
            }
            let ident = &pattern.ident;
            let field = format_ident!("arg{argument_index}");
            let ty = &argument.ty;
            let (kind, wire_name) = wire_type(ty, false)?;
            contract.push_str(&wire_name);
            contract.push(',');
            match kind {
                WireType::Scalar => {
                    fields.push(quote!(#field: #ty));
                    values.push(quote!(#field: #ident));
                    invoke_args.push(quote!(arguments.#field));
                }
                WireType::Str | WireType::Bytes => {
                    fields.push(quote!(#field: #sdk::__abi::S2RInterfaceBytes));
                    values.push(quote!(#field: #sdk::__abi::S2RInterfaceBytes { data: #ident.as_ptr(), length: #ident.len() }));
                    let bytes = quote!(unsafe { ::core::slice::from_raw_parts(arguments.#field.data, arguments.#field.length) });
                    invoke_args.push(if matches!(kind, WireType::Str) {
                        // The matching contract passes a borrowed Rust str, so
                        // UTF-8 was already established by the caller's type.
                        quote!(unsafe { ::core::str::from_utf8_unchecked(#bytes) })
                    } else {
                        bytes
                    });
                }
                _ => unreachable!(),
            }
        }
        let return_type: Type = match &sig.output {
            ReturnType::Default => syn::parse_quote!(()),
            ReturnType::Type(_, ty) => (**ty).clone(),
        };
        let (kind, wire_name) = wire_type(&return_type, true)?;
        contract.push_str(&format!(")->{wire_name};"));
        structures.push(quote!(#[repr(C)] struct #args_type { #(#fields),* }));
        let call = quote!(provider.#method_name(#(#invoke_args),*));
        let (write, receive) = match kind {
            WireType::String | WireType::Vec => {
                let result = if matches!(kind, WireType::String) {
                    // The provider returned String; its copied bytes are UTF-8.
                    quote!(unsafe { ::std::string::String::from_utf8_unchecked(bytes) })
                } else {
                    quote!(bytes)
                };
                (
                    quote! {
                        let value = #call;
                        let output = unsafe { &*output.cast::<#sdk::__abi::S2RInterfaceBuffer>() };
                        unsafe { (output.write)(output.context, value.as_ptr(), value.len()) };
                    },
                    quote! {
                        let mut bytes = ::std::vec::Vec::new();
                        let mut output = #sdk::__host::interfaces::output_buffer(&mut bytes);
                        #sdk::__host::expect_api(unsafe { self.handle.invoke(#method_id, (&arguments as *const #args_type).cast(), (&mut output as *mut #sdk::__abi::S2RInterfaceBuffer).cast()) }, stringify!(#method_name));
                        #result
                    },
                )
            }
            WireType::Unit | WireType::Scalar => (
                quote! {
                    let value = #call;
                    unsafe { output.cast::<#return_type>().write(value) };
                },
                quote! {
                    let mut output = ::core::mem::MaybeUninit::<#return_type>::uninit();
                    #sdk::__host::expect_api(unsafe { self.handle.invoke(#method_id, (&arguments as *const #args_type).cast(), output.as_mut_ptr().cast()) }, stringify!(#method_name));
                    unsafe { output.assume_init() }
                },
            ),
            _ => unreachable!(),
        };
        arms.push(quote!(#method_id => {
            let arguments = unsafe { &*arguments.cast::<#args_type>() };
            let _ = arguments;
            #write
            true
        }));
        let docs = &method.attrs;
        methods.push(quote!(#(#docs)* #sig {
            let arguments = #args_type { #(#values),* };
            #receive
        }));
    }

    let mut definition = item.clone();
    definition.vis = syn::parse_quote!(pub);

    Ok(quote! {
        #visibility use #module::{#trait_name, #client, #registrar};
        #[doc(hidden)]
        #[allow(unsafe_code, non_snake_case)]
        mod #module {
            #definition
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
                /// Looks up the provider once; cache this client for later calls.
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
                    unsafe { #sdk::__host::interfaces::register(#client::NAME, #client::VERSION, #client::CONTRACT, provider, dispatch) };
                }
            }
            unsafe fn dispatch<T: #trait_name>(provider: &T, method: u32, arguments: *const ::core::ffi::c_void, output: *mut ::core::ffi::c_void) -> bool {
                match method { #(#arms,)* _ => false }
            }
        }
    })
}
