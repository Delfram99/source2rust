use proc_macro2::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{Attribute, Meta, Token};

pub(crate) fn registration_conditions(attributes: &[Attribute]) -> syn::Result<Vec<TokenStream>> {
    conditions(attributes, "expected cfg_attr condition")
}

pub(crate) fn config_conditions(attributes: &[Attribute]) -> syn::Result<Vec<TokenStream>> {
    conditions(attributes, "cfg_attr requires a condition")
}

// Generated items follow the same cfg gates as their source. Other cfg_attr
// payloads, such as derive and serde, belong only to the original item.
fn conditions(attributes: &[Attribute], missing_condition: &str) -> syn::Result<Vec<TokenStream>> {
    attributes
        .iter()
        .filter_map(|attr| condition(&attr.meta, missing_condition).transpose())
        .collect()
}

fn condition(meta: &Meta, missing_condition: &str) -> syn::Result<Option<TokenStream>> {
    if meta.path().is_ident("cfg") {
        return Ok(Some(quote!(#meta)));
    }

    let Meta::List(list) = meta else { return Ok(None) };

    if !list.path.is_ident("cfg_attr") {
        return Ok(None);
    }

    let mut args = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?.into_iter();
    let predicate = args.next().ok_or_else(|| syn::Error::new_spanned(meta, missing_condition))?;
    let nested = args
        .filter_map(|arg| condition(&arg, missing_condition).transpose())
        .collect::<syn::Result<Vec<_>>>()?;

    Ok((!nested.is_empty()).then(|| quote!(cfg_attr(#predicate, #(#nested),*))))
}

#[cfg(test)]
mod tests {
    use super::{config_conditions, registration_conditions};
    use quote::quote;
    use syn::{Attribute, parse_quote};

    #[test]
    fn propagates_only_cfg_gates_in_source_order() {
        let attributes: Vec<Attribute> = vec![
            parse_quote!(#[allow(dead_code)]),
            parse_quote!(#[cfg(unix)]),
            parse_quote!(#[cfg_attr(test, derive(Debug), cfg_attr(unix, cfg(debug_assertions), allow(dead_code)), cfg(all()))]),
            parse_quote!(#[cfg_attr(windows, derive(Clone))]),
        ];
        let expected = quote!(#[cfg(unix)] #[cfg_attr(test, cfg_attr(unix, cfg(debug_assertions)), cfg(all()))]);

        for select in [registration_conditions, config_conditions] {
            let gates = select(&attributes).unwrap();
            assert_eq!(quote!(#(#[#gates])*).to_string(), expected.to_string());
        }
    }

    #[test]
    fn empty_nested_cfg_attr_preserves_each_diagnostic() {
        let attributes = [parse_quote!(#[cfg_attr(unix, cfg_attr())])];

        assert_eq!(
            registration_conditions(&attributes).unwrap_err().to_string(),
            "expected cfg_attr condition"
        );
        assert_eq!(
            config_conditions(&attributes).unwrap_err().to_string(),
            "cfg_attr requires a condition"
        );
    }
}
