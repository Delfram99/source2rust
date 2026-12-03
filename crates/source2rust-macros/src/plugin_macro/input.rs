use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, ItemFn, Token};

pub(crate) struct PluginInput {
    pub(super) name: Expr,
    pub(super) version: Expr,
    pub(super) author: Expr,
    pub(super) description: Expr,
    pub(super) chat_prefix: Option<Expr>,
    pub(super) dependencies: Vec<syn::LitStr>,
    pub(super) on_load: Option<ItemFn>,
    pub(super) on_unload: Option<ItemFn>,
    pub(super) on_map_start: Option<ItemFn>,
    pub(super) on_tick: Option<ItemFn>,
}

fn set_once<T>(slot: &mut Option<T>, value: T, name: &Ident) -> syn::Result<()> {
    if slot.replace(value).is_some() {
        return Err(syn::Error::new_spanned(name, format!("duplicate '{name}'")));
    }

    Ok(())
}

impl Parse for PluginInput {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut name = None;
        let mut version = None;
        let mut author = None;
        let mut description = None;
        let mut chat_prefix = None;
        let mut dependencies = None;

        let mut on_load = None;
        let mut on_unload = None;
        let mut on_map_start = None;
        let mut on_tick = None;

        while !input.is_empty() {
            if input.peek(Ident) && input.peek2(Token![:]) {
                let key: Ident = input.parse()?;
                input.parse::<Token![:]>()?;
                let value = input.parse::<Expr>()?;

                let slot = match key.to_string().as_str() {
                    "name" => &mut name,
                    "version" => &mut version,
                    "author" => &mut author,
                    "description" => &mut description,
                    "chat_prefix" => &mut chat_prefix,
                    "dependencies" => &mut dependencies,
                    _ => {
                        return Err(syn::Error::new_spanned(
                            key,
                            "expected name, version, author, description, chat_prefix or dependencies",
                        ));
                    }
                };

                set_once(slot, value, &key)?;
            } else {
                let function: ItemFn = input.parse()?;
                let key = function.sig.ident.clone();

                let slot = match key.to_string().as_str() {
                    "on_load" => &mut on_load,
                    "on_unload" => &mut on_unload,
                    "on_map_start" => &mut on_map_start,
                    "on_tick" => &mut on_tick,
                    _ => return Err(syn::Error::new_spanned(key, "expected on_load, on_unload, on_map_start or on_tick")),
                };

                set_once(slot, function, &key)?;
            }

            input.parse::<Option<Token![,]>>()?;
        }

        let dependencies = dependency_names(dependencies)?;

        Ok(Self {
            name: name.ok_or_else(|| input.error("missing name"))?,
            version: version.ok_or_else(|| input.error("missing version"))?,
            author: author.ok_or_else(|| input.error("missing author"))?,
            description: description.ok_or_else(|| input.error("missing description"))?,
            chat_prefix,
            dependencies,
            on_load,
            on_unload,
            on_map_start,
            on_tick,
        })
    }
}

fn dependency_names(dependencies: Option<Expr>) -> syn::Result<Vec<syn::LitStr>> {
    let Some(dependencies) = dependencies else {
        return Ok(Vec::new());
    };

    let Expr::Array(array) = dependencies else {
        return Err(syn::Error::new_spanned(dependencies, "expected dependencies: [\"Plugin Name\"]"));
    };

    let mut names = Vec::with_capacity(array.elems.len());

    for entry in array.elems {
        let Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(name), ..
        }) = entry
        else {
            return Err(syn::Error::new_spanned(entry, "dependency names must be string literals"));
        };

        let value = name.value();
        if value.trim().is_empty() || value.contains('\0') {
            return Err(syn::Error::new_spanned(name, "dependency name must be nonempty without null bytes"));
        }

        names.push(name);
    }

    Ok(names)
}
