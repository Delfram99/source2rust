mod options;

use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::{Expr, ItemFn, Token};

use self::options::{CommandAttribute, CommandOptions};

enum CallbackKind<'a> {
    Command(&'a CommandOptions),
    Listener,
}

fn callback(handler: &impl ToTokens, kind: CallbackKind<'_>) -> TokenStream {
    let sdk = crate::sdk_path();
    let (return_type, call, wrapper) = match kind {
        CallbackKind::Listener => (
            quote_spanned!(Span::mixed_site()=> -> i32),
            quote_spanned!(Span::mixed_site()=> #sdk::commands::IntoAction::into_action((#handler)(info.caller(), &info)) as i32),
            quote_spanned!(Span::mixed_site()=> CommandListenerCallback),
        ),
        CallbackKind::Command(options) => {
            let CommandOptions { who, min_args, usage, .. } = options;
            // The server console has no player.
            let caller = match who {
                Some(who) if who == "ServerOnly" || who == "ClientAndServer" => {
                    quote_spanned!(Span::mixed_site()=> ::core::option::Option<#sdk::commands::CommandPlayer>)
                }
                _ => quote_spanned!(Span::mixed_site()=> _),
            };
            let who = match who {
                Some(who) => quote_spanned!(Span::mixed_site()=> ::core::option::Option::Some(#sdk::commands::CommandUsage::#who)),
                None => quote_spanned!(Span::mixed_site()=> ::core::option::Option::None),
            };

            (
                quote_spanned!(Span::mixed_site()=> ),
                quote_spanned! {Span::mixed_site()=>
                    #sdk::commands::CommandHandler::<#caller, _>::dispatch(#handler, info, #who, #min_args, #usage);
                },
                quote_spanned!(Span::mixed_site()=> CommandCallback),
            )
        }
    };

    quote_spanned! {Span::mixed_site()=>{
        fn __rs_dispatch_command(slot: i32, context: i32, arguments: #sdk::commands::CommandArgs<'_>) #return_type {
            let info = #sdk::commands::CommandInfo::new(slot, context, arguments);
            #call
        }

        unsafe extern "C" fn __rs_command_callback(slot: i32, context: i32, args: *const #sdk::__abi::RSCommandArgs) #return_type {
            #sdk::__runtime::panic_guard::catch_or_default("command", || {
                // SAFETY: The host keeps the arguments and strings alive for this callback.
                unsafe {
                    #sdk::__host::events::commands::with_arguments(args, |arguments| __rs_dispatch_command(slot, context, arguments))
                }
            })
        }

        // SAFETY: The generated callback matches the selected command ABI and lives in the plugin.
        unsafe { #sdk::commands::#wrapper::new(__rs_command_callback) }
    }}
}

// Function items carry their signature. Inline closures need defaults when
// the caller omits one or both parameter types.
fn command_handler(handler: Expr) -> Expr {
    let mut closure = match handler {
        Expr::Closure(closure) => closure,
        Expr::Group(group) if group.attrs.is_empty() => return command_handler(*group.expr),
        Expr::Paren(paren) if paren.attrs.is_empty() => return command_handler(*paren.expr),
        _ => return handler,
    };

    let sdk = crate::sdk_path();
    let defaults = [
        quote_spanned!(Span::mixed_site()=> ::core::option::Option<#sdk::commands::CommandPlayer>),
        quote_spanned!(Span::mixed_site()=> &#sdk::commands::CommandInfo<'_>),
    ];
    for (parameter, ty) in closure.inputs.iter_mut().zip(defaults) {
        if !matches!(parameter, syn::Pat::Type(_)) {
            *parameter = syn::Pat::Type(syn::parse_quote!(#parameter: #ty));
        }
    }

    Expr::Closure(closure)
}

pub(crate) fn on_command(handler: Expr) -> TokenStream {
    callback(&command_handler(handler), CallbackKind::Command(&CommandOptions::default()))
}

pub(crate) fn on_command_listener(handler: Expr) -> TokenStream {
    callback(&command_handler(handler), CallbackKind::Listener)
}

pub(crate) struct Registration {
    name: Expr,
    description: Expr,
    handler: Expr,
    options: CommandOptions,
}

impl Parse for Registration {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![,]>()?;
        let description = input.parse()?;
        input.parse::<Token![,]>()?;
        let handler = command_handler(input.parse()?);
        let options = CommandOptions::from_arguments(input)?;
        Ok(Self {
            name,
            description,
            handler,
            options,
        })
    }
}

fn registration(name: &impl ToTokens, description: &impl ToTokens, handler: &impl ToTokens, options: &CommandOptions) -> TokenStream {
    let sdk = crate::sdk_path();
    let callback = callback(handler, CallbackKind::Command(options));
    let group = &options.group;
    let flags = match &options.permissions {
        Some(permissions) => quote_spanned!(Span::mixed_site()=> (#permissions).bits()),
        None => quote_spanned!(Span::mixed_site()=> 0),
    };

    quote_spanned!(Span::mixed_site()=> #sdk::__host::events::commands::register_admin_command(
        #name, #description, #callback, #flags, #group
    ))
}

pub(crate) fn register(input: Registration) -> TokenStream {
    let sdk = crate::sdk_path();
    let registration = registration(&input.name, &input.description, &input.handler, &input.options);
    quote_spanned!(Span::mixed_site()=> #sdk::__host::expect_api(#registration, "register_command"))
}

pub(crate) struct ListenerRegistration {
    name: Expr,
    mode: Expr,
    handler: Expr,
}

fn listener_mode(mode: Option<Expr>) -> syn::Result<Expr> {
    let sdk = crate::sdk_path();
    let variant = match mode {
        None => quote_spanned!(Span::mixed_site()=> Pre),
        Some(Expr::Assign(assign)) if matches!(&*assign.left, Expr::Path(path) if path.path.is_ident("mode")) => {
            return Ok(*assign.right);
        }
        Some(Expr::Path(path)) => match path.path.get_ident().map(|name| name.to_string().to_ascii_lowercase()).as_deref() {
            Some("pre") => quote_spanned!(Span::mixed_site()=> Pre),
            Some("post") => quote_spanned!(Span::mixed_site()=> Post),
            _ => return Err(syn::Error::new_spanned(path, "expected pre or post")),
        },
        Some(expr) => return Err(syn::Error::new_spanned(expr, "expected pre, post or mode = HookMode::...")),
    };
    Ok(syn::parse_quote_spanned!(Span::mixed_site()=> #sdk::commands::HookMode::#variant))
}

impl Parse for ListenerRegistration {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![,]>()?;
        let first = input.parse()?;
        let (mode, handler) = if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let handler = input.parse()?;
            input.parse::<Option<Token![,]>>()?;
            (Some(first), handler)
        } else {
            (None, first)
        };
        Ok(Self {
            name,
            mode: listener_mode(mode)?,
            handler,
        })
    }
}

pub(crate) fn register_listener(input: ListenerRegistration) -> TokenStream {
    let sdk = crate::sdk_path();
    let ListenerRegistration { name, mode, handler } = input;
    let callback = on_command_listener(handler);
    quote_spanned!(Span::mixed_site()=> #sdk::commands::add_listener_with_mode(#name, #mode, #callback))
}

fn validate(function: &ItemFn) -> syn::Result<()> {
    if function.sig.inputs.len() != 2 || !crate::handler::is_valid_handler(&function.sig) {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "expected a safe, synchronous function with player and command parameters",
        ));
    }

    Ok(())
}

fn automatic(function: ItemFn, registrations: TokenStream) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();

    let configuration = crate::attributes::registration_conditions(&function.attrs)?;
    Ok(quote_spanned! {Span::mixed_site()=>
        #function
        #(#[#configuration])*
        const _: () = {
            fn __rs_register_command() -> ::core::result::Result<(), #sdk::ApiError> {
                #registrations
                Ok(())
            }

            #sdk::__host::__inventory::submit! {
                #sdk::__host::events::commands::CommandRegistration { register: __rs_register_command }
            }
        };
    })
}

pub(crate) fn console_command(attr: TokenStream, mut function: ItemFn) -> syn::Result<TokenStream> {
    validate(&function)?;
    let (commands, options) = CommandOptions::from_attributes(attr, &mut function.attrs)?;
    let registrations = commands
        .iter()
        .map(|CommandAttribute { name, description }| {
            let registration = registration(name, description, &function.sig.ident, &options);
            quote_spanned!(Span::mixed_site()=> #registration?;)
        })
        .collect();

    automatic(function, registrations)
}

struct ListenerAttribute {
    name: Expr,
    mode: Expr,
}

impl Parse for ListenerAttribute {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        let mode = if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let mode = input.parse()?;
            input.parse::<Option<Token![,]>>()?;
            Some(mode)
        } else {
            None
        };
        Ok(Self {
            name,
            mode: listener_mode(mode)?,
        })
    }
}

pub(crate) fn command_listener(attr: TokenStream, function: ItemFn) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
    validate(&function)?;

    let ListenerAttribute { name, mode } = syn::parse2(attr)?;
    let callback = callback(&function.sig.ident, CallbackKind::Listener);
    automatic(
        function,
        quote_spanned! {Span::mixed_site()=>
            let mode: #sdk::commands::HookMode = #mode;
            #sdk::__host::events::commands::add_listener(#name, mode as i32, #callback)?;
        },
    )
}
