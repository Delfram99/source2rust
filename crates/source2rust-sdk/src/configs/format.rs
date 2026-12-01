use std::path::Path;

use serde::{Serialize, de::DeserializeOwned};

use super::fail;

const JSONC_OPTIONS: jsonc_parser::ParseOptions = jsonc_parser::ParseOptions {
    allow_comments: true,
    allow_trailing_commas: true,
    allow_loose_object_property_names: false,
    allow_missing_commas: false,
    allow_single_quoted_strings: false,
    allow_hexadecimal_numbers: false,
    allow_unary_plus_numbers: false,
    allow_bare_decimal_point_numbers: false,
    allow_non_finite_numbers: false,
    allow_extended_string_escapes: false,
};

#[derive(Clone, Copy)]
pub(super) enum Format {
    Json,
    KeyValues,
}

impl Format {
    pub(super) fn from_path(path: &Path) -> Self {
        match path.extension().and_then(|value| value.to_str()) {
            Some("jsonc" | "json") => Self::Json,
            Some("kv") => Self::KeyValues,
            _ => fail(path, "supported config extensions are .jsonc, .json and .kv"),
        }
    }

    pub(super) fn parse<T: DeserializeOwned>(self, text: &str, path: &Path) -> (T, String) {
        let text = text.trim_start_matches('\u{feff}');

        match self {
            Self::Json => {
                let value = jsonc_parser::parse_to_serde_value(text, &JSONC_OPTIONS).unwrap_or_else(|error| fail(path, error));
                (value, String::new())
            }
            Self::KeyValues => {
                let document = keyvalues_serde::parser::parse(text).unwrap_or_else(|error| fail(path, error));
                if !document.bases.is_empty() {
                    fail(path, "KeyValues #base directives are not supported");
                }

                let (value, root) = keyvalues_serde::from_vdf_with_key(document.into_vdf()).unwrap_or_else(|error| fail(path, error));
                (value, root.into_owned())
            }
        }
    }

    pub(super) fn prepare<T: Serialize + DeserializeOwned>(self, value: &T, root: &str, path: &Path) -> (String, T) {
        let text = self.serialize(value, root, path);
        let (loaded, _) = self.parse::<T>(&text, path);

        let expected = serde_json::to_value(value).unwrap_or_else(|error| fail(path, error));
        let actual = serde_json::to_value(&loaded).unwrap_or_else(|error| fail(path, error));
        if expected != actual {
            let reason = match self {
                Self::Json => "values change when reloaded; check Serde defaults and serialization attributes",
                Self::KeyValues => "KV cannot preserve these values; check Serde attributes or use JSONC for empty/optional values",
            };
            fail(path, reason);
        }

        (text, loaded)
    }

    fn serialize<T: Serialize>(self, value: &T, root: &str, path: &Path) -> String {
        match self {
            Self::Json => format!(
                "{}\n",
                serde_json::to_string_pretty(value).unwrap_or_else(|error| fail(path, error))
            ),
            Self::KeyValues => keyvalues_serde::to_string_with_key(value, root).unwrap_or_else(|error| fail(path, error)),
        }
    }
}
