use proc_macro2::{Span, TokenStream};
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Expr, Ident, LitInt, LitStr, Token};

pub(super) struct CommandAttribute {
    pub(super) name: LitStr,
    pub(super) description: LitStr,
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

pub(super) struct CommandOptions {
    pub(super) commands: Vec<CommandAttribute>,
    pub(super) min_args: LitInt,
    pub(super) usage: LitStr,
    pub(super) who: Option<Ident>,
    pub(super) permissions: Option<Expr>,
    pub(super) group: LitStr,
}

impl CommandOptions {
    pub(super) fn parse(attr: TokenStream, attributes: &mut Vec<Attribute>) -> syn::Result<Self> {
        let mut options = Self {
            commands: vec![syn::parse2(attr)?],
            min_args: syn::parse_quote_spanned!(Span::mixed_site()=> 0usize),
            usage: syn::parse_quote_spanned!(Span::mixed_site()=> ""),
            who: None,
            permissions: None,
            group: syn::parse_quote_spanned!(Span::mixed_site()=> ""),
        };

        let mut retained = Vec::new();
        for attribute in std::mem::take(attributes) {
            if attribute.path().is_ident("console_command") {
                options.commands.push(attribute.parse_args()?);
            } else if attribute.path().is_ident("requires_permissions") {
                if options.permissions.is_some() {
                    return Err(syn::Error::new_spanned(attribute, "duplicate requires_permissions attribute"));
                }
                options.permissions = Some(attribute.parse_args()?);
            } else if attribute.path().is_ident("command_helper") {
                attribute.parse_nested_meta(|meta| {
                    if meta.path.is_ident("min_args") {
                        options.min_args = meta.value()?.parse()?;
                    } else if meta.path.is_ident("group") {
                        options.group = meta.value()?.parse()?;
                    } else if meta.path.is_ident("usage") {
                        options.usage = meta.value()?.parse()?;
                    } else if meta.path.is_ident("who_can_execute") {
                        options.who = Some(parse_executor(meta)?);
                    } else {
                        return Err(meta.error("unknown command helper option"));
                    }

                    Ok(())
                })?;
            } else {
                retained.push(attribute);
            }
        }

        *attributes = retained;

        Ok(options)
    }
}

fn parse_executor(meta: syn::meta::ParseNestedMeta<'_>) -> syn::Result<Ident> {
    let expected = "expected ClientOnly, ServerOnly or ClientAndServer";
    let expr: Expr = meta.value()?.parse()?;
    let name = match expr {
        Expr::Path(path) => path.path.segments.last().ok_or_else(|| meta.error(expected))?.ident.clone(),
        Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(value), ..
        }) => syn::parse_str(&value.value())?,
        _ => return Err(meta.error(expected)),
    };

    if !matches!(name.to_string().as_str(), "ClientOnly" | "ServerOnly" | "ClientAndServer") {
        return Err(meta.error(expected));
    }

    Ok(name)
}
