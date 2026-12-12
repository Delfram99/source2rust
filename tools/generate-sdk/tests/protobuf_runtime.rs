use std::fs;
use std::path::Path;
use std::process::Command;

fn run(command: &mut Command) {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{:?} {:?}: {}\n{}\n{}",
        command.get_program(),
        command.get_args().collect::<Vec<_>>(),
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn reflection_keeps_lazy_descriptors_in_the_owning_runtime() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let sdk = root.join("external/s2sdk");
    let protobuf = sdk.join("thirdparty/protobuf-3.21.8/src");
    let temp = tempfile::tempdir().unwrap();
    let out = temp.path();
    fs::write(
        out.join("child.proto"),
        r#"syntax = "proto2";
message Child {
    optional float x = 1 [deprecated = true];
    optional float y = 2;
    optional float z = 3;
    optional Child next = 4;
    optional string text = 5;
}
enum Status { FIRST = 7; SECOND = 9; }
"#,
    )
    .unwrap();
    fs::write(
        out.join("parent.proto"),
        r#"syntax = "proto2";
import "child.proto";
message Root {
    option deprecated = true;
    optional Child direction = 1;
    repeated Child samples = 2;
    optional Status status = 3;
    optional string text = 10;
    repeated string labels = 11;
    optional bytes blob = 12;
    optional string caption = 13 [default = "fallback"];
    repeated int32 scores = 14 [packed = true];
    optional uint32 count = 15;
    optional int64 signed_value = 16;
    optional uint64 unsigned_value = 17;
    optional bool enabled = 18;
    optional double ratio = 19;
}
message OneofRoot { oneof choice { Child direction = 1; Status status = 2; } }
message MapRoot { map<string, Child> children = 1; }
message ExtendedRoot { extensions 100 to max; }
extend ExtendedRoot {
    optional string label = 100;
    optional Child detail = 101;
}
message ForeignOptions {
    optional bytes padding = 100;
    optional bool weak = 10;
    optional bool map_entry = 7;
}
"#,
    )
    .unwrap();
    fs::write(
        out.join("implicit.proto"),
        r#"syntax = "proto3";
message Implicit {
    string text = 1;
    bytes blob = 2;
    repeated string labels = 3;
    uint32 count = 4;
}
"#,
    )
    .unwrap();
    let protoc = sdk.join(if cfg!(windows) {
        "devtools/bin/protoc.exe"
    } else {
        "devtools/bin/linux/protoc"
    });
    run(Command::new(protoc)
        .current_dir(out)
        .args(["-I.", "--cpp_out=.", "child.proto", "parent.proto", "implicit.proto"]));

    let abi = root.join("crates/source2rust-abi");
    cbindgen::Builder::new()
        .with_src(abi.join("src/lib.rs"))
        .with_config(cbindgen::Config::from_file(abi.join("cbindgen.toml")).unwrap())
        .generate()
        .unwrap()
        .write_to_file(out.join("rust_abi.hpp"));

    let target = if cfg!(windows) {
        "x86_64-pc-windows-msvc"
    } else {
        "x86_64-unknown-linux-gnu"
    };
    let compiler = cc::Build::new()
        .cpp(true)
        .target(target)
        .host(target)
        .opt_level(0)
        .static_crt(true)
        .cargo_metadata(false)
        .include(out)
        .include(&protobuf)
        .include(sdk.join("public"))
        .include(sdk.join("public/tier0"))
        .include(sdk.join("public/tier1"))
        .include(sdk.join("public/mathlib"))
        .include(root.join("crates/source2rust-mm/cpp"))
        .include(root.join("extensions/sdk-cs2/native"))
        .get_compiler();
    let source = root.join("tools/generate-sdk/tests/protobuf_runtime.cpp");
    let build = |name: &str, define: Option<&str>, exports: &[&str]| {
        let filename = if cfg!(windows) {
            format!("{name}.{}", if define.is_some() { "dll" } else { "exe" })
        } else if define.is_some() {
            format!("{name}.so")
        } else {
            name.to_owned()
        };
        let output = out.join(filename);
        let mut command = compiler.to_command();
        command.current_dir(out);
        if compiler.is_like_msvc() {
            command.args([
                "/nologo",
                "/std:c++20",
                "/EHsc",
                "/MT",
                "/D_ITERATOR_DEBUG_LEVEL=0",
                "/DPLATFORM_64BITS",
                "/DCOMPILER_MSVC",
            ]);
            if let Some(define) = define {
                command.arg("/LD").arg(format!("/D{define}"));
            }
            command.arg(format!("/Fe:{}", output.display()));
        } else {
            command.args([
                "-std=c++20",
                "-pthread",
                "-fPIC",
                "-D_GLIBCXX_USE_CXX11_ABI=0",
                "-DPOSIX",
                "-DLINUX",
                "-DCOMPILER_GCC",
                "-DPLATFORM_64BITS",
            ]);
            if compiler.is_like_gnu() {
                command.arg("-fno-gnu-unique");
            }
            if let Some(define) = define {
                command.arg("-shared").arg(format!("-D{define}"));
                command.args(["-static-libstdc++", "-static-libgcc"]);
                let map = out.join(format!("{name}.map"));
                fs::write(&map, format!("{{ global: {}; local: *; }};", exports.join("; "))).unwrap();
                command.arg(format!("-Wl,--version-script={}", map.display()));
            }
            command.arg("-o").arg(&output);
        }
        command.arg(&source);
        if define.is_some() {
            command.args([out.join("parent.pb.cc"), out.join("child.pb.cc"), out.join("implicit.pb.cc")]);
        }
        if define == Some("CONSUMER") {
            command.arg(root.join("crates/source2rust-mm/cpp/core/sdk/protobuf.cpp"));
        }
        if define.is_some() {
            command.arg(sdk.join(if cfg!(windows) {
                "lib/public/win64/2015/libprotobuf.lib"
            } else {
                "lib/linux64/release/libprotobuf.a"
            }));
        }
        if cfg!(unix) {
            command.arg("-ldl");
        }
        run(&mut command);
        output
    };

    let owner = build(
        "owner",
        Some("OWNER"),
        &[
            "create_message",
            "verify_owner",
            "verify_message",
            "destroy_message",
            "shutdown_owner",
        ],
    );
    let consumer = build("consumer", Some("CONSUMER"), &["consume"]);
    let runner = build("runner", None, &[]);

    for mode in [
        "control",
        "safe",
        "sys",
        "scalar-direct",
        "oneof-safe",
        "oneof-sys",
        "map-safe",
        "map-sys",
        "oneof-wire",
        "map-wire",
        "extension-wire",
        "options",
        "lifetime-safe",
        "lifetime-sys",
        "arena-safe",
        "arena-sys",
        "implicit-safe",
        "implicit-sys",
        "implicit-arena-safe",
        "implicit-arena-sys",
    ] {
        run(Command::new(&runner).current_dir(out).arg(&owner).arg(&consumer).arg(mode));
    }
}
