use source2rust_cs2::commands::TargetError;

#[test]
fn every_core_language_has_target_errors() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../addons/cs2/source2rust/translations/core");
    let errors = [
        TargetError::NoMatch,
        TargetError::EmptyFilter,
        TargetError::Ambiguous,
        TargetError::NotAlive,
        TargetError::NotDead,
        TargetError::NotInGame,
        TargetError::Immune,
        TargetError::NotHuman,
    ];

    for file in std::fs::read_dir(directory).unwrap() {
        let path = file.unwrap().path();

        if path.extension().is_none_or(|extension| extension != "jsonc") {
            continue;
        }

        let contents = std::fs::read_to_string(&path).unwrap();
        let catalog = jsonc_parser::parse_to_serde_value::<serde_json::Value>(&contents, &Default::default()).unwrap();

        for error in errors {
            assert!(
                catalog[error.translation_key()].as_str().is_some_and(|text| !text.is_empty()),
                "{}: {error}",
                path.display()
            );

            if path.file_stem().unwrap() == "en" {
                assert_eq!(catalog[error.translation_key()], error.to_string());
            }
        }
    }
}
