use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-source2rust"))
        .current_dir(dir)
        .arg("source2rust")
        .args(args)
        .output()
        .unwrap()
}

// Use Cargo's directory source so the tests also work before the first crates.io release.
fn offline_registry(dir: &Path, versions: &[&str]) {
    fs::create_dir(dir.join(".cargo")).unwrap();
    fs::write(
        dir.join(".cargo/config.toml"),
        r#"[net]
offline = true
[source.crates-io]
replace-with = "test"
[source.test]
directory = "vendor"
"#,
    )
    .unwrap();

    fs::create_dir(dir.join("vendor")).unwrap();
    for version in versions {
        let sdk = dir.join("vendor").join(format!("source2rust-cs2-{version}"));
        fs::create_dir_all(sdk.join("src")).unwrap();
        fs::write(sdk.join("src/lib.rs"), "").unwrap();
        fs::write(sdk.join(".cargo-checksum.json"), r#"{"files":{},"package":null}"#).unwrap();
        fs::write(
            sdk.join("Cargo.toml"),
            format!("[package]\nname = \"source2rust-cs2\"\nversion = \"{version}\"\nedition = \"2024\"\n"),
        )
        .unwrap();
    }
}

#[test]
fn creates_a_plugin_with_the_latest_stable_sdk() {
    let dir = tempfile::tempdir().unwrap();
    offline_registry(dir.path(), &["0.1.0", "0.4.5", "0.5.0-beta.1"]);

    let output = run(dir.path(), &["new", "plugins/my-plugin"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));

    let plugin = dir.path().join("plugins/my-plugin");
    let manifest = fs::read_to_string(plugin.join("Cargo.toml")).unwrap();
    assert!(manifest.contains(r#"name = "my-plugin""#));
    assert!(manifest.contains(r#"crate-type = ["cdylib"]"#));
    assert!(manifest.contains(r#"source2rust-cs2 = "0.4.5""#));
    let lock = fs::read_to_string(plugin.join("Cargo.lock")).unwrap();
    assert!(lock.contains("name = \"source2rust-cs2\"\nversion = \"0.4.5\""));

    assert_eq!(
        fs::read_to_string(plugin.join("src/lib.rs")).unwrap(),
        include_str!("../template/lib.rs")
    );
    assert!(plugin.join(".gitignore").is_file());
    assert!(plugin.join("README.md").is_file());
}

#[test]
fn reports_an_unavailable_sdk_and_keeps_the_project() {
    let dir = tempfile::tempdir().unwrap();
    offline_registry(dir.path(), &[]);

    let output = run(dir.path(), &["new", "my-plugin"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("cargo add source2rust-cs2"));
    assert!(dir.path().join("my-plugin/src/lib.rs").is_file());
}

#[test]
fn never_overwrites_an_existing_project() {
    let dir = tempfile::tempdir().unwrap();
    let plugin = dir.path().join("existing");
    fs::create_dir(&plugin).unwrap();
    fs::write(plugin.join("Cargo.toml"), "original").unwrap();

    let output = run(dir.path(), &["new", "existing"]);
    assert!(!output.status.success());
    assert_eq!(fs::read_to_string(plugin.join("Cargo.toml")).unwrap(), "original");
    assert!(!plugin.join("src").exists());
}

#[test]
fn rejects_invalid_commands_and_package_names() {
    let dir = tempfile::tempdir().unwrap();
    for args in [&["new"][..], &["new", "plugin", "extra"], &["init", "plugin"], &["new", "bad name"]] {
        let output = run(dir.path(), args);
        assert!(!output.status.success(), "{args:?}");
        assert!(!output.stderr.is_empty());
    }

    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}
