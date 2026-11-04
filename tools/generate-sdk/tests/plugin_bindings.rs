use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(command: &mut Command) -> Output {
    let output = command.output().unwrap();
    assert!(output.status.success(), "{command:?}\n{}", String::from_utf8_lossy(&output.stderr));
    output
}

#[test]
#[ignore = "builds a native SDK provider; requires initialized submodules, libclang and a C++ toolchain"]
fn package_external_bindings() {
    let temp = tempfile::tempdir().unwrap();
    let project = temp.path().join("bindings with spaces");
    fs::create_dir(&project).unwrap();
    let host = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/source2rust-host");
    fs::write(project.join("Cargo.toml"), format!(
        "[package]\nname='test-bindings'\nversion='0.1.0'\nedition='2024'\n[lib]\npath='generated/src/lib.rs'\n[dependencies]\nsource2rust-host={{path={}}}\n[workspace]\n",
        serde_json::json!(host)
    )).unwrap();
    let mut config = serde_json::json!({
        "extension": "test-server-config",
        "headers": ["engine2/isource2serverconfig.h"],
        "types": ["ISource2ServerConfig"]
    });
    let config_path = project.join("bindings.json");
    fs::write(&config_path, config.to_string()).unwrap();
    let sdk = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_generate-sdk"));
        command.current_dir(&project).args(["--plugin", "."]);
        command
    };
    run(sdk().arg("--build"));
    let (platform, suffix) = if cfg!(windows) {
        ("win64", "dll")
    } else {
        ("linuxsteamrt64", "so")
    };
    let package = project.join("target/package").join(platform).join("extensions");
    let name = "bindings-test-server-config";
    assert!(package.join(platform).join(format!("{name}.{suffix}")).is_file());
    let manifest: serde_json::Value = serde_json::from_slice(&fs::read(package.join(format!("{name}.json"))).unwrap()).unwrap();
    assert_eq!(
        manifest["interfaces"],
        serde_json::json!([
            "S2R.Bindings.test-server-config.Api001",
            "S2R.Bindings.test-server-config.Diagnostics001"
        ])
    );
    run(Command::new(env!("CARGO")).current_dir(&project).arg("check"));
    run(sdk().arg("--check"));

    let report = project.join(format!("generated/coverage/{}.json", std::env::consts::OS));
    let previous = fs::read(&report).unwrap();
    config["abi_revisions"] = serde_json::json!({"ISource2ServerConfig_GetNetworkVersion": 1});
    fs::write(config_path, config.to_string()).unwrap();
    let rejected = sdk().output().unwrap();
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("binding compatibility requires review"));
    assert_eq!(fs::read(report).unwrap(), previous);
}
