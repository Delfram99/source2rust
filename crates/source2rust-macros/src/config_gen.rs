use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Attribute, Expr, Fields, ItemStruct, Lit, LitStr, Meta, Token, parse_quote};

struct ConfigPath {
    plugin: LitStr,
    file: LitStr,
}

impl Parse for ConfigPath {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let plugin = input.parse()?;
        let file = if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            input.parse()?
        } else {
            LitStr::new("config.jsonc", input.span())
        };
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { plugin, file })
    }
}

pub(crate) fn expand(attr: TokenStream, mut item: ItemStruct) -> syn::Result<TokenStream> {
    let sdk = crate::sdk_path();
    let serde_path = format!("{}::serde", quote!(#sdk).to_string().replace(' ', ""));
    let ConfigPath { plugin, file } = syn::parse2(attr)?;
    let Fields::Named(fields) = &mut item.fields else {
        return Err(syn::Error::new_spanned(item, "plugin_config requires a struct with named fields"));
    };
    let mut defaults = Vec::new();
    let mut default_generics = item.generics.clone();
    for parameter in default_generics.type_params_mut() {
        parameter.bounds.push(parse_quote!(::core::default::Default));
    }
    for field in &mut fields.named {
        let mut value: Option<Expr> = None;
        let mut attributes = Vec::new();
        for attribute in std::mem::take(&mut field.attrs) {
            if attribute.path().is_ident("config") {
                attribute.parse_nested_meta(|meta| {
                    if !meta.path.is_ident("default") {
                        return Err(meta.error("expected default = expression"));
                    }
                    if value.is_some() {
                        return Err(meta.error("duplicate default"));
                    }
                    value = Some(meta.value()?.parse()?);
                    Ok(())
                })?;
            } else {
                attributes.push(attribute);
            }
        }
        field.attrs = attributes;
        let initializer = match value {
            // A string literal can initialize String without an explicit .into().
            Some(Expr::Lit(ref literal)) if matches!(literal.lit, Lit::Str(_)) => quote!(::core::convert::Into::into(#literal)),
            Some(value) => quote!(#value),
            None => quote!(::core::default::Default::default()),
        };
        let name = &field.ident;
        let conditions = conditions(&field.attrs)?;
        defaults.push(quote!(#(#[#conditions])* #name: #initializer));
    }

    let name = &item.ident;
    let (default_impl, type_generics, default_where) = default_generics.split_for_impl();
    let mut load_generics = item.generics.clone();
    load_generics.make_where_clause().predicates.push(parse_quote!(
        Self: #sdk::serde::Serialize + #sdk::serde::de::DeserializeOwned + ::core::default::Default
    ));
    let (load_impl, _, load_where) = load_generics.split_for_impl();
    let conditions = conditions(&item.attrs)?;

    Ok(quote! {
        #[derive(#sdk::serde::Serialize, #sdk::serde::Deserialize)]
        #[serde(crate = #serde_path, default)]
        #item

        #(#[#conditions])*
        impl #default_impl ::core::default::Default for #name #type_generics #default_where {
            fn default() -> Self {
                Self { #(#defaults),* }
            }
        }

        #(#[#conditions])*
        impl #load_impl #name #type_generics #load_where {
            /// Loads this configuration, creating it from .example or defaults if missing.
            #[track_caller]
            pub fn load() -> #sdk::configs::Config<Self> {
                #sdk::configs::Config::load_or_create(#plugin, #file)
            }
        }
    })
}

// Generated initializers and impls must follow the same cfg gates as the item.
// Other cfg_attr payloads (for example serde or derive) only belong to the struct.
fn conditions(attributes: &[Attribute]) -> syn::Result<Vec<TokenStream>> {
    fn select(meta: &Meta) -> syn::Result<Option<TokenStream>> {
        if meta.path().is_ident("cfg") {
            return Ok(Some(quote!(#meta)));
        }
        if let Meta::List(list) = meta
            && list.path.is_ident("cfg_attr")
        {
            let arguments = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
            let mut arguments = arguments.iter();
            let predicate = arguments
                .next()
                .ok_or_else(|| syn::Error::new_spanned(list, "cfg_attr requires a condition"))?;
            let nested: Vec<_> = arguments
                .map(select)
                .collect::<syn::Result<Vec<_>>>()?
                .into_iter()
                .flatten()
                .collect();
            if !nested.is_empty() {
                return Ok(Some(quote!(cfg_attr(#predicate, #(#nested),*))));
            }
        }
        Ok(None)
    }
    Ok(attributes
        .iter()
        .map(|attribute| select(&attribute.meta))
        .collect::<syn::Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_defaults_report_errors() {
        for input in [
            quote!(
                struct Settings {
                    #[config(value = 1)]
                    count: i32,
                }
            ),
            quote!(
                struct Settings {
                    #[config(default = 1, default = 2)]
                    count: i32,
                }
            ),
            quote!(
                struct Settings {
                    #[config(default = 1)]
                    #[config(default = 2)]
                    count: i32,
                }
            ),
            quote!(
                struct Settings(i32);
            ),
        ] {
            assert!(expand(quote!("test"), syn::parse2(input).unwrap()).is_err());
        }
    }
}
