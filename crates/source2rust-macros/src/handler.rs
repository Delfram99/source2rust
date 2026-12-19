use syn::parse::ParseStream;
use syn::{GenericParam, Ident, Path, Signature, Token};

pub(crate) fn is_valid_handler(signature: &Signature) -> bool {
    signature.asyncness.is_none()
        && !matches!(signature.safety, syn::Safety::Unsafe(_))
        && signature
            .generics
            .params
            .iter()
            .all(|param| matches!(param, GenericParam::Lifetime(_)))
}

/// Parses `handler` or `mode, handler`, including an optional trailing comma.
pub(crate) fn mode_and_handler(input: ParseStream<'_>, default: Ident, expected: &str) -> syn::Result<(Ident, Path)> {
    let first: Path = input.parse()?;
    let has_separator = input.parse::<Option<Token![,]>>()?.is_some();

    let (mode, handler) = if has_separator && !input.is_empty() {
        let mode = first
            .get_ident()
            .cloned()
            .ok_or_else(|| syn::Error::new_spanned(&first, expected))?;
        (mode, input.parse()?)
    } else {
        (default, first)
    };

    input.parse::<Option<Token![,]>>()?;
    Ok((mode, handler))
}

#[cfg(test)]
mod tests {
    use super::mode_and_handler;
    use quote::quote;
    use syn::parse::{ParseStream, Parser};
    use syn::parse_quote;

    #[test]
    fn accepts_qualified_handlers_and_requires_a_single_identifier_for_modes() {
        let parse = |input: ParseStream<'_>| mode_and_handler(input, parse_quote!(post), "expected pre or post");

        for (input, expected) in [(quote!(module::callback,), "post"), (quote!(pre, module::callback,), "pre")] {
            let (mode, handler) = parse.parse2(input).unwrap();
            assert_eq!(mode, expected);
            assert_eq!(quote!(#handler).to_string(), quote!(module::callback).to_string());
        }

        let error = parse.parse2(quote!(module::pre, handler)).err().unwrap();
        assert_eq!(error.to_string(), "expected pre or post");
    }
}
