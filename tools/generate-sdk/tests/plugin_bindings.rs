use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(command: &mut Command) -> Output {
    let output = command.output().unwrap();
    assert!(output.status.success(), "{command:?}\n{}", String::from_utf8_lossy(&output.stderr));
    output
}

#[test]
fn game_features_require_a_supported_selection() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    let target = tempfile::tempdir().unwrap();
    let check = |package: &str| {
        let mut command = Command::new(env!("CARGO"));
        command
            .current_dir(root)
            .env_remove("SOURCE2RUST_SDK")
            .env_remove("SOURCE2RUST_PREPARE_SDK")
            .env_remove("SOURCE2RUST_PLUGIN_BINDINGS")
            .args(["check", "--locked", "-p", package, "--target-dir"])
            .arg(target.path());
        command
    };
    run(&mut check("source2rust-sys"));
    run(check("source2rust-sys").args(["--no-default-features", "--features", "cs2"]));

    for package in ["source2rust-sys", "source2rust-sys-extension"] {
        let rejected = check(package).arg("--no-default-features").output().unwrap();
        assert!(!rejected.status.success());
        assert!(String::from_utf8_lossy(&rejected.stderr).contains("select exactly one game feature"));
    }

    let rejected = check("source2rust-sys-extension")
        .env("SOURCE2RUST_SDK", "deadlock")
        .arg("--message-format=json")
        .output()
        .unwrap();

    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("does not match the selected game feature (cs2)"));

    let artifact = String::from_utf8_lossy(&rejected.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|message| {
            message["reason"] == "compiler-artifact"
                && message["target"]["kind"] == serde_json::json!(["custom-build"])
                && message["package_id"]
                    .as_str()
                    .is_some_and(|id| id.contains("source2rust-sys-extension"))
        })
        .expect("Cargo did not report the extension build script");
    let executable_name = format!("build-script-build{}", std::env::consts::EXE_SUFFIX);
    let executable = artifact["filenames"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|file| Path::new(file).file_name().unwrap() == executable_name.as_str())
        .unwrap();
    let workspace = target.path().join("selection");
    let config = workspace.join("crates/source2rust-mm/build_config.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    let missing_sources = format!(
        "required directory is missing: {}",
        workspace.join("crates/source2rust-mm/cpp").display()
    )
    .replace('\\', "/");

    for (configured, override_sdk, valid) in [
        (None, None, true),
        (Some("cs2"), None, true),
        (None, Some("cs2"), true),
        (Some("dota"), Some("cs2"), true),
        (Some("dota"), None, false),
        (Some("cs2"), Some("deadlock"), false),
    ] {
        let value = configured.map_or_else(|| serde_json::json!({}), |sdk| serde_json::json!({"sdk": sdk}));
        fs::write(&config, value.to_string()).unwrap();
        let mut command = Command::new(executable);
        command
            .env("CARGO_MANIFEST_DIR", workspace.join("crates/source2rust-sys-extension"))
            .env("OUT_DIR", workspace.join("out"))
            .env(
                "TARGET",
                if cfg!(windows) {
                    "x86_64-pc-windows-msvc"
                } else {
                    "x86_64-unknown-linux-gnu"
                },
            )
            .env("SOURCE2RUST_PREPARE_SDK", "1")
            .env_remove("SOURCE2RUST_PLUGIN_BINDINGS")
            .env_remove("SOURCE2RUST_SDK");
        if let Some(sdk) = override_sdk {
            command.env("SOURCE2RUST_SDK", sdk);
        }

        let output = command.output().unwrap();
        assert!(!output.status.success());

        let stderr = String::from_utf8_lossy(&output.stderr).replace('\\', "/");
        let expected = if valid {
            missing_sources.as_str()
        } else {
            "does not match the selected game feature (cs2)"
        };
        assert!(stderr.contains(expected), "config={value}, override={override_sdk:?}: {stderr}");
    }
}

#[test]
fn rejects_unavailable_games_and_conflicting_native_selection() {
    let temp = tempfile::tempdir().unwrap();
    let config = temp.path().join("bindings.json");

    for game in ["deadlock", "dota2"] {
        fs::write(
            &config,
            serde_json::json!({"extension": "selection", "headers": [], "types": [], "game": game}).to_string(),
        )
        .unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_generate-sdk"))
            .args(["--plugin"])
            .arg(temp.path())
            .arg("--build")
            .output()
            .unwrap();

        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("unsupported SDK game"));
    }

    fs::write(config, r#"{"extension":"selection","headers":[],"types":[],"game":"cs2"}"#).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_generate-sdk"))
        .env("SOURCE2RUST_SDK", "deadlock")
        .arg("--plugin")
        .arg(temp.path())
        .arg("--build")
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("SOURCE2RUST_SDK must match"));
    assert!(!temp.path().join("generated").exists());
}

#[test]
#[ignore = "builds a native SDK provider; requires initialized submodules, libclang and a C++ toolchain"]
fn package_external_bindings() {
    let temp = tempfile::tempdir().unwrap();
    let plugin = temp.path().join("plugin with spaces");
    let project = plugin.join("bindings");
    fs::create_dir_all(&project).unwrap();
    fs::create_dir(plugin.join("src")).unwrap();
    let sdk_crate = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/source2rust-sdk");
    fs::write(plugin.join("Cargo.toml"), format!(
        "[package]\nname='fixture-plugin'\nversion='0.1.0'\nedition='2024'\n[lib]\nname='gameplay'\ncrate-type=['cdylib']\n[dependencies]\ntest-bindings={{path='bindings'}}\nsource2rust-sdk={{path={}}}\n[workspace]\n",
        serde_json::json!(sdk_crate)
    )).unwrap();
    fs::write(
        plugin.join("src/lib.rs"),
        r#"
use source2rust_sdk::prelude::*;
plugin! {
    name: "Bindings fixture", version: "1", author: "Tests", description: "Plugin bindings smoke test",
    fn on_load(_hot_reload: bool) -> bool { test_bindings::Sdk::connect().is_ok() }
    fn on_unload(_hot_reload: bool) {}
}
"#,
    )
    .unwrap();
    let host = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/source2rust-host");
    fs::write(project.join("Cargo.toml"), format!(
        "[package]\nname='test-bindings'\nversion='0.1.0'\nedition='2024'\n[lib]\npath='generated/src/lib.rs'\n[dependencies]\nsource2rust-host={{path={}}}\n",
        serde_json::json!(host)
    )).unwrap();
    let mut config = serde_json::json!({
        "headers": ["engine2/isource2serverconfig.h", "resourcesystem/iresourcesystem.h", "filesystem/ifilesystem.h", "networkbasetypes.pb.h", "tier0/icvar.h", "mathlib/mathlib.h", "steam/steam_gameserver.h", "steam/steam_api_flat.h",
            "matchmaking/igametypes.h", "resourcesystem/imanifestregistry.h", "engine2/iengineservicemgr.h"
        ],
        "types": ["ISource2ServerConfig", "IResourceSystem", "IMemoryMappedFile", "CheckFileSignature_t", "CPlayerSlot",
            "IGameTypes", "IResourceManifestRegistry", "IEngineServiceMgr", "IEngineService", "ILocalize",
            "ISteamInventory", "ISteamNetworkingSockets", "ISteamNetworkingMessages", "ISteamNetworkingUtils",
            "SteamNetworkingMessage_t", "SteamInventoryResultReady_t", "SteamNetConnectionStatusChangedCallback_t"
        ],
        "functions": ["GetBarycentricCoords2D", "SteamGameServer", "SteamAPI_ISteamGameServer_BUpdateUserData",
            "SteamGameServerInventory", "SteamGameServerNetworkingSockets", "SteamGameServerNetworkingMessages", "SteamNetworkingUtils"
        ],
        "linked": ["SteamAPI_ISteamGameServer_BUpdateUserData"],
        "sdk_libraries": {"windows": ["steam_api64.lib"], "linux": ["libsteam_api.so"]},
        "callbacks": {"IConVarListener": {"owner": "ICvar", "register": "RegisterCreationListeners", "unregister": "RemoveCreationListeners"}},
        "virtual_hooks": true,
        "typed_virtual_hooks": true,
        "steam_callbacks": true,
        "ergonomic": {"inline_values": ["CPlayerSlot"]}
    });
    let config_path = project.join("bindings.json");
    fs::write(&config_path, config.to_string()).unwrap();
    let sdk = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_generate-sdk"));
        command.current_dir(&project).args(["--plugin", "."]);
        command
    };
    let package_plugin = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_generate-sdk"));
        command.arg("--plugin").arg(&plugin).arg("--build");
        command
    };
    run(&mut package_plugin());
    let (platform, suffix) = if cfg!(windows) {
        ("win64", "dll")
    } else {
        ("linuxsteamrt64", "so")
    };
    let report = project.join(format!("generated/coverage/{}.json", std::env::consts::OS));
    let coverage: serde_json::Value = serde_json::from_slice(&fs::read(&report).unwrap()).unwrap();
    let id = coverage["shared_provider"].as_str().unwrap();
    let package = plugin.join("target/package").join(platform);
    let providers = package.join("plugins/_bindings").join(platform);
    let library = providers.join(format!("{id}.{suffix}"));
    assert!(library.is_file());
    let gameplay = package
        .join("plugins")
        .join(format!("{}gameplay.{suffix}", std::env::consts::DLL_PREFIX));
    assert!(gameplay.is_file());
    assert!(!package.join("extensions").exists());
    let generated = project.join(format!("generated/src/generated/{}.rs", std::env::consts::OS));
    let client = fs::read_to_string(&generated).unwrap();
    assert!(client.contains(&format!("RS.Bindings.cs2.{id}.Api001")));
    assert!(client.contains(&format!("RS.Bindings.cs2.{id}.Diagnostics001")));

    let independent = temp.path().join("another-author");
    fs::create_dir(&independent).unwrap();
    fs::write(independent.join("bindings.json"), serde_json::to_string_pretty(&config).unwrap()).unwrap();
    run(Command::new(env!("CARGO_BIN_EXE_generate-sdk")).arg("--plugin").arg(&independent));
    assert_eq!(
        fs::read_to_string(independent.join(generated.strip_prefix(&project).unwrap())).unwrap(),
        client
    );
    fs::create_dir(project.join("tests")).unwrap();
    fs::write(
        project.join("tests/state.rs"),
        r#"
use test_bindings::{Sdk, Subscription, api, types};

pub struct State { pub sdk: Sdk, pub listener: Subscription }

unsafe extern "C" fn release(_: *mut core::ffi::c_void) {}

pub unsafe fn load(sdk: Sdk, owner: *mut types::ICvar) -> Result<Option<State>, test_bindings::CallError> {
    let listener = unsafe { api::i_con_var_listener::subscribe(&sdk, owner, core::ptr::null_mut(), None, None, Some(release))? };
    Ok(listener.map(|listener| State { sdk, listener }))
}
"#,
    )
    .unwrap();
    run(Command::new(env!("CARGO")).current_dir(&project).args(["check", "--tests"]));
    run(sdk().arg("--check"));

    let previous = fs::read(&report).unwrap();
    config["abi_revisions"] = serde_json::json!({"ISource2ServerConfig_GetNetworkVersion": 1});
    fs::write(&config_path, config.to_string()).unwrap();
    let rejected = sdk().output().unwrap();

    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("binding compatibility requires review"));
    assert_eq!(fs::read(&report).unwrap(), previous);

    let coverage: serde_json::Value = serde_json::from_slice(&previous).unwrap();
    assert_eq!(coverage["game"], "cs2");
    assert!(coverage["sdk_inputs"]["public/steam/steam_gameserver.h"].is_string());
    assert!(coverage["operation_contracts"]["SteamAPI_ISteamGameServer_BUpdateUserData"].is_string());
    assert_eq!(
        coverage["public_api"]["fn functions::barycentric_coords2_d"],
        "(&crate::Sdk, *const types::Vector2D, *const types::Vector2D, *const types::Vector2D, *const types::Vector2D, *mut f32) -> ()"
    );

    let protobuf = coverage["protobuf_inputs"].as_object().unwrap();
    assert!(protobuf.contains_key("networkbasetypes.pb.h"));
    assert!(protobuf.contains_key("network_connection.pb.h"));
    assert!(!protobuf.contains_key("cs/cs_usercmd.pb.h"));

    let entries = coverage["declarations"].as_array().unwrap();
    let restricted = |name: &str| {
        let entry = entries
            .iter()
            .find(|e| e["declaration"].as_str().unwrap().starts_with(name))
            .unwrap();

        assert_eq!(entry["status"], "excluded");
        assert!(!entry["reason"].as_str().unwrap().is_empty());
        entry["declaration"].as_str().unwrap()
    };
    let callback = restricted("IResourceSystem::QueueFrameUpdateCallback ");
    let destructor = restricted("IMemoryMappedFile::~IMemoryMappedFile ");
    restricted("ILocalize::~ILocalize ");
    restricted("IGameTypes::~IGameTypes ");
    restricted("IEngineService::~IEngineService ");
    let operations = coverage["operation_contracts"].as_object().unwrap();

    for name in [
        "IGameTypes_GetCurrentGameMode",
        "IGameTypes_CreateOrUpdateWorkshopMapGroup",
        "IGameTypes_GetMapGroupMapList",
        "IResourceManifestRegistry_RegisterNamedManifest",
        "IResourceManifestRegistry_UnregisterNamedManifest",
        "IEngineServiceMgr_FindService",
        "ISteamNetworkingSockets_CreateSocketPair",
        "ISteamNetworkingMessages_ReceiveMessagesOnChannel",
        "SteamNetworkingMessage_t_Release",
        "ISteamInventory_DestroyResult",
        "SteamGameServerInventory",
        "SteamGameServerNetworkingSockets",
        "SteamGameServerNetworkingMessages",
        "SteamNetworkingUtils",
        "source2rust::sdk_adapters::SteamInventoryResultReady_t_Subscribe",
        "source2rust::sdk_adapters::SteamNetConnectionStatusChangedCallback_t_Subscribe",
    ] {
        assert!(operations.contains_key(name), "missing SDK operation: {name}");
    }

    assert!(!operations.contains_key("SteamNetworkingMessage_t_destroy"));
    assert!(!operations.contains_key("ILocalize_destroy"));
    assert!(!operations.contains_key("IGameTypes_destroy"));
    assert!(!operations.contains_key("IEngineService_destroy"));
    assert!(
        operations
            .keys()
            .any(|op| op.starts_with("source2rust::sdk_adapters::ISource2ServerConfig_HookGetNetworkVersion"))
    );
    assert!(operations.contains_key("source2rust::sdk_adapters::CheckFileSignature_t_CallResult"));
    assert!(
        coverage["ergonomic_api"]
            .as_object()
            .unwrap()
            .values()
            .any(|signature| { signature.as_str().unwrap().contains("Value<'sdk, types::CPlayerSlot>") })
    );
    assert!(
        !operations
            .keys()
            .any(|op| op.starts_with("IResourceSystem_QueueFrameUpdateCallback"))
    );
    assert!(!operations.contains_key("IMemoryMappedFile_destroy"));
    assert!(operations.contains_key("IMemoryMappedFile_Release"));
    config.as_object_mut().unwrap().remove("abi_revisions");
    config["unsafe_allow"] = serde_json::json!(["IResourceSystem::QueueFrameUpdateCallback"]);
    fs::write(&config_path, config.to_string()).unwrap();
    let rejected = sdk().output().unwrap();

    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("invalid unsafe_allow entry"));
    assert_eq!(fs::read(&report).unwrap(), previous);

    config["unsafe_allow"] = serde_json::json!([callback]);
    fs::write(&config_path, config.to_string()).unwrap();
    run(&mut sdk());
    let updated: serde_json::Value = serde_json::from_slice(&fs::read(&report).unwrap()).unwrap();
    let entries = updated["declarations"].as_array().unwrap();

    assert!(entries.iter().any(|e| e["declaration"] == callback && e["status"] == "generated"));
    assert!(entries.iter().any(|e| e["declaration"] == destructor && e["status"] == "excluded"));

    config["exclude"] = serde_json::json!({"IResourceSystem::QueueFrameUpdateCallback": "Disabled for this provider."});
    fs::write(&config_path, config.to_string()).unwrap();
    let rejected = sdk().output().unwrap();

    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("invalid unsafe_allow entry"));

    let stock = serde_json::json!({"headers":["tier0/logging.h"], "functions":["LoggingSystem_GetChannelCount"], "linked":["LoggingSystem_GetChannelCount"]});
    fs::write(&config_path, stock.to_string()).unwrap();

    let manifest = plugin.join("Cargo.toml");
    let renamed = fs::read_to_string(&manifest)
        .unwrap()
        .replace("name='gameplay'", "name='renamed_gameplay'");
    fs::write(manifest, renamed).unwrap();
    run(package_plugin().arg("--accept-breaking"));
    assert!(fs::read_to_string(generated).unwrap().contains("RS.Sdk.cs2.Api001"));
    assert!(
        gameplay
            .with_file_name(format!("{}renamed_gameplay.{suffix}", std::env::consts::DLL_PREFIX))
            .is_file()
    );
    assert!(!gameplay.exists(), "stale gameplay library after renaming the Cargo target");
    assert!(!library.exists(), "stale provider after switching to bundled Sys");
}
