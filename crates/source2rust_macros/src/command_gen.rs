use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, ItemFn, LitStr, Token};

pub(crate) fn callback(
    handler: TokenStream,
    listener: bool,
    argument: TokenStream,
    required: bool,
    validation: TokenStream,
) -> TokenStream {
    let player = if required {
        quote! { let Some(player) = info.caller() else { return; }; }
    } else {
        quote! { let player = info.caller(); }
    };
    let (return_type, call, wrapper) = if listener {
        (
            quote!(-> i32),
            quote!(::source2rust_sdk::commands::IntoAction::into_action((#handler)(player, #argument)) as i32),
            quote!(CommandListenerCallback),
        )
    } else {
        (quote!(), quote! { (#handler)(player, #argument); }, quote!(CommandCallback))
    };
    quote! {{
        #[allow(unsafe_code)]
        unsafe extern "C" fn __s2r_command_callback(slot: i32, context: i32, args: *const ::source2rust_sdk::__abi::S2RCommandArgs) #return_type {
            ::source2rust_sdk::__runtime::panic_guard::catch_or_default("command", || {
                unsafe { ::source2rust_sdk::__host::events::commands::with_arguments(args, |arguments| {
                    let info = ::source2rust_sdk::commands::CommandInfo::new(slot, context, arguments);
                    #validation
                    #player
                    #call
                }) }
            })
        }
        #[allow(unsafe_code)]
        unsafe { ::source2rust_sdk::commands::#wrapper::new(__s2r_command_callback) }
    }}
}

pub(crate) struct Registration {
    name: Expr,
    middle: Expr,
    handler: Expr,
}

impl Parse for Registration {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![,]>()?;
        let middle = input.parse()?;
        input.parse::<Token![,]>()?;
        let handler = input.parse()?;
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { name, middle, handler })
    }
}

pub(crate) fn register(input: Registration) -> TokenStream {
    let Registration {
        name,
        middle: description,
        handler,
    } = input;
    let callback = callback(quote!(#handler), false, quote!(info.arguments().full()), false, quote!());
    quote!(::source2rust_sdk::commands::register_command(#name, #description, #callback))
}

pub(crate) struct ListenerRegistration {
    name: Expr,
    mode: Expr,
    handler: Expr,
}

impl Parse for ListenerRegistration {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![,]>()?;
        let (mode, handler) = if input.peek(Ident) && input.peek2(Token![=]) {
            let keyword: Ident = input.parse()?;
            if keyword != "mode" {
                return Err(syn::Error::new_spanned(keyword, "expected mode"));
            }
            input.parse::<Token![=]>()?;
            let mode = input.parse()?;
            input.parse::<Token![,]>()?;
            (mode, input.parse()?)
        } else {
            (syn::parse_quote!(::source2rust_sdk::commands::HookMode::Pre), input.parse()?)
        };
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { name, mode, handler })
    }
}

pub(crate) fn register_listener(input: ListenerRegistration) -> TokenStream {
    let ListenerRegistration { name, mode, handler } = input;
    let callback = callback(quote!(#handler), true, quote!(&info), false, quote!());
    quote!(::source2rust_sdk::commands::add_listener_with_mode(#name, #mode, #callback))
}

struct CommandAttribute {
    name: LitStr,
    description: LitStr,
}
impl Parse for CommandAttribute {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![,]>()?;
        let description = input.parse()?;
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { name, description })
    }
}

fn validate(function: &ItemFn) -> syn::Result<()> {
    if function.sig.inputs.len() != 2
        || function.sig.asyncness.is_some()
        || matches!(function.sig.safety, syn::Safety::Unsafe(_))
        || !function.sig.generics.params.is_empty()
    {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "expected a safe, synchronous function with player and command parameters",
        ));
    }
    Ok(())
}

fn automatic(function: ItemFn, registrations: TokenStream) -> syn::Result<TokenStream> {
    let configuration = function
        .attrs
        .iter()
        .filter_map(|attr| crate::listener_gen::configuration_meta(&attr.meta).transpose())
        .collect::<syn::Result<Vec<_>>>()?;
    Ok(quote! {
        #function
        #(#[#configuration])*
        const _: () = {
            fn __s2r_register_command() -> ::core::result::Result<(), ::source2rust_sdk::ApiError> {
                #registrations
                Ok(())
            }
            ::source2rust_sdk::__host::__inventory::submit! {
                ::source2rust_sdk::__host::events::commands::CommandRegistration { register: __s2r_register_command }
            }
        };
    })
}

pub(crate) fn console_command(attr: TokenStream, mut function: ItemFn) -> syn::Result<TokenStream> {
    validate(&function)?;
    let mut commands = vec![syn::parse2::<CommandAttribute>(attr)?];
    let mut min_args = syn::parse_quote!(0usize);
    let mut usage = syn::parse_quote!("");
    let mut who: Option<Ident> = None;
    let mut permissions: Option<Expr> = None;
    let mut group: LitStr = syn::parse_quote!("");
    let mut attributes = Vec::new();
    for attribute in std::mem::take(&mut function.attrs) {
        if attribute.path().is_ident("console_command") {
            commands.push(attribute.parse_args()?);
        } else if attribute.path().is_ident("requires_permissions") {
            if permissions.is_some() {
                return Err(syn::Error::new_spanned(attribute, "duplicate requires_permissions attribute"));
            }
            permissions = Some(attribute.parse_args()?);
        } else if attribute.path().is_ident("command_helper") {
            attribute.parse_nested_meta(|meta| {
                if meta.path.is_ident("min_args") {
                    min_args = meta.value()?.parse::<syn::LitInt>()?;
                } else if meta.path.is_ident("group") {
                    group = meta.value()?.parse::<LitStr>()?;
                } else if meta.path.is_ident("usage") {
                    usage = meta.value()?.parse::<LitStr>()?;
                } else if meta.path.is_ident("who_can_execute") {
                    let expr: Expr = meta.value()?.parse()?;
                    let name = match expr {
                        Expr::Path(path) => path.path.segments.last().unwrap().ident.clone(),
                        Expr::Lit(syn::ExprLit {
                            lit: syn::Lit::Str(value), ..
                        }) => syn::parse_str(&value.value())?,
                        _ => return Err(meta.error("expected ClientOnly, ServerOnly or ClientAndServer")),
                    };
                    if !matches!(name.to_string().as_str(), "ClientOnly" | "ServerOnly" | "ClientAndServer") {
                        return Err(meta.error("expected ClientOnly, ServerOnly or ClientAndServer"));
                    }
                    who = Some(name);
                } else {
                    return Err(meta.error("unknown command helper option"));
                }
                Ok(())
            })?;
        } else {
            attributes.push(attribute);
        }
    }
    function.attrs = attributes;
    let syn::FnArg::Typed(player) = &function.sig.inputs[0] else {
        return Err(syn::Error::new_spanned(&function.sig, "expected player parameter"));
    };
    let required = matches!(player.ty.as_ref(), syn::Type::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == "CCSPlayerController"));
    let who = who.unwrap_or_else(|| {
        if required {
            syn::parse_quote!(ClientOnly)
        } else {
            syn::parse_quote!(ClientAndServer)
        }
    });
    let syn::FnArg::Typed(command) = &function.sig.inputs[1] else {
        return Err(syn::Error::new_spanned(&function.sig, "expected command parameter"));
    };
    let argument = match command.ty.as_ref() {
        syn::Type::Reference(reference) => match reference.elem.as_ref() {
            syn::Type::Path(path) if path.path.is_ident("str") => quote!(info.arguments().full()),
            syn::Type::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == "CommandArgs") => {
                quote!(info.arguments())
            }
            _ => quote!(&info),
        },
        syn::Type::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == "CommandArgs") => {
            quote!(info.into_arguments())
        }
        _ => quote!(info),
    };
    let name = &function.sig.ident;
    let callback = callback(
        quote!(#name),
        false,
        argument,
        required,
        quote! {
            if !info.validate(::source2rust_sdk::commands::CommandUsage::#who, #min_args, #usage) { return; }
        },
    );
    let permissions = permissions.unwrap_or_else(|| syn::parse_quote!(::source2rust_sdk::admin::AdminFlags::empty()));
    let registrations = commands
        .iter()
        .map(|command| {
            let CommandAttribute { name, description } = command;
            quote! { ::source2rust_sdk::__host::events::commands::register_admin_command(#name, #description, #callback, (#permissions).bits(), #group)?; }
        })
        .collect();
    automatic(function, registrations)
}

struct ListenerAttribute {
    name: LitStr,
    mode: Ident,
}
impl Parse for ListenerAttribute {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        let mode = if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            input.parse()?
        } else {
            syn::parse_quote!(pre)
        };
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { name, mode })
    }
}

pub(crate) fn command_listener(attr: TokenStream, function: ItemFn) -> syn::Result<TokenStream> {
    validate(&function)?;
    let ListenerAttribute { name, mode } = syn::parse2(attr)?;
    let mode = match mode.to_string().to_ascii_lowercase().as_str() {
        "pre" => quote!(Pre),
        "post" => quote!(Post),
        _ => return Err(syn::Error::new_spanned(mode, "expected pre or post")),
    };
    let function_name = &function.sig.ident;
    let callback = callback(quote!(#function_name), true, quote!(&info), false, quote!());
    automatic(
        function,
        quote! {
            ::source2rust_sdk::__host::events::commands::add_listener(#name, ::source2rust_sdk::commands::HookMode::#mode as i32, #callback)?;
        },
    )
}
