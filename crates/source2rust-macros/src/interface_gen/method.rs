use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, Pat, ReturnType, TraitItem, Type};

pub(super) struct Method {
    pub(super) contract: String,
    pub(super) layout: TokenStream,
    pub(super) dispatch_arm: TokenStream,
    pub(super) implementation: TokenStream,
}

pub(super) fn expand(index: usize, member: &TraitItem, sdk: &syn::Path) -> syn::Result<Method> {
    let TraitItem::Fn(method) = member else {
        return Err(syn::Error::new_spanned(member, "interfaces contain only methods"));
    };
    validate(method)?;

    let sig = &method.sig;
    let args_type = format_ident!("Arguments{index}");
    let method_id = index as u32;
    let method_name = &sig.ident;

    let arguments = sig
        .inputs
        .iter()
        .skip(1)
        .enumerate()
        .map(|(index, input)| argument(index, input, sdk))
        .collect::<syn::Result<Vec<_>>>()?;

    let mut contract = format!("{method_name}(");

    for arg in &arguments {
        contract.push_str(&arg.wire_name);
        contract.push(',');
    }

    let fields = arguments.iter().map(|arg| &arg.layout);
    let values = arguments.iter().map(|arg| &arg.value);
    let invoke_args = arguments.iter().map(|arg| &arg.read);

    let return_type: Type = match &sig.output {
        ReturnType::Default => syn::parse_quote!(()),
        ReturnType::Type(_, ty) => (**ty).clone(),
    };

    let (kind, wire_name) = wire_type(&return_type, true)?;
    contract.push_str(&format!(")->{wire_name};"));

    let layout = quote!(#[repr(C)] struct #args_type { #(#fields),* });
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
                    let output = unsafe { &*output.cast::<#sdk::__abi::RSInterfaceBuffer>() };
                    unsafe { (output.write)(output.context, value.as_ptr(), value.len()) };
                },
                quote! {
                    let mut bytes = ::std::vec::Vec::new();
                    let mut output = #sdk::__host::interfaces::output_buffer(&mut bytes);
                    #sdk::__host::expect_api(
                        unsafe {
                            self.handle.invoke(
                                #method_id,
                                (&arguments as *const #args_type).cast(),
                                (&mut output as *mut #sdk::__abi::RSInterfaceBuffer).cast()
                            )
                        },
                        stringify!(#method_name)
                    );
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
                #sdk::__host::expect_api(
                    unsafe {
                        self.handle.invoke(
                            #method_id,
                            (&arguments as *const #args_type).cast(),
                            output.as_mut_ptr().cast()
                        )
                    },
                    stringify!(#method_name)
                );
                unsafe { output.assume_init() }
            },
        ),
        _ => unreachable!(),
    };

    let dispatch_arm = quote!(#method_id => {
        let arguments = unsafe { &*arguments.cast::<#args_type>() };
        let _ = arguments;
        #write
        true
    });

    let docs = &method.attrs;
    let implementation = quote!(#(#docs)* #sig {
        let arguments = #args_type { #(#values),* };
        #receive
    });

    Ok(Method {
        contract,
        layout,
        dispatch_arm,
        implementation,
    })
}

fn validate(method: &syn::TraitItemFn) -> syn::Result<()> {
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

    Ok(())
}

struct Argument {
    wire_name: String,
    layout: TokenStream,
    value: TokenStream,
    read: TokenStream,
}

fn argument(index: usize, argument: &FnArg, sdk: &syn::Path) -> syn::Result<Argument> {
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
    let field = format_ident!("arg{index}");
    let ty = &argument.ty;
    let (kind, wire_name) = wire_type(ty, false)?;

    let (layout, value, read) = match kind {
        WireType::Scalar => (quote!(#field: #ty), quote!(#field: #ident), quote!(arguments.#field)),
        WireType::Str | WireType::Bytes => {
            let layout = quote!(#field: #sdk::__abi::RSInterfaceBytes);
            let value = quote!(#field: #sdk::__abi::RSInterfaceBytes { data: #ident.as_ptr(), length: #ident.len() });
            let bytes = quote!(unsafe { ::core::slice::from_raw_parts(arguments.#field.data, arguments.#field.length) });

            let read = if matches!(kind, WireType::Str) {
                // The matching contract passes a borrowed Rust str, so
                // UTF-8 was already established by the caller's type.
                quote!(unsafe { ::core::str::from_utf8_unchecked(#bytes) })
            } else {
                bytes
            };
            (layout, value, read)
        }
        _ => unreachable!(),
    };

    Ok(Argument {
        wire_name,
        layout,
        value,
        read,
    })
}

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
