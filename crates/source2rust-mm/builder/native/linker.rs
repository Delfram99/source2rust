use super::Target;
use crate::builder::BuildResult;
use crate::builder::config::{ArchitectureSdk, BuildConfig, PlatformSdk};
use crate::builder::headers::write_if_changed;
use crate::builder::paths::{ProjectPaths, validate_relative};

pub(super) fn configure(
    paths: &ProjectPaths,
    config: &BuildConfig,
    platform: &PlatformSdk,
    architecture: &ArchitectureSdk,
    target: Target,
) -> BuildResult<()> {
    for library in architecture.libs.iter().chain(&architecture.postlink_libs) {
        emit_sdk_library(paths, library, target, true)?;
    }
    for library in &architecture.dynamic_libs {
        emit_sdk_library(paths, library, target, false)?;
    }

    match target {
        Target::WindowsX64 => configure_windows(&config.windows_exports),
        Target::LinuxX64 => configure_linux(paths, platform, &config.linux_exports),
    }
}

fn configure_windows(exports: &[String]) -> BuildResult<()> {
    for library in [
        "legacy_stdio_definitions",
        "kernel32",
        "user32",
        "gdi32",
        "winspool",
        "comdlg32",
        "advapi32",
        "shell32",
        "ole32",
        "oleaut32",
        "uuid",
        "odbc32",
        "odbccp32",
        "ws2_32",
        "userenv",
        "bcrypt",
        "ntdll",
        "dbghelp",
        "synchronization",
    ] {
        println!("cargo::rustc-link-lib=dylib={library}");
    }

    println!("cargo::rustc-link-arg-cdylib=/SUBSYSTEM:WINDOWS");
    println!("cargo::rustc-link-arg-cdylib=/IGNORE:4099");

    for export in exports {
        validate_symbol(export)?;
        println!("cargo::rustc-link-arg-cdylib=/EXPORT:{export}");
    }

    Ok(())
}

fn configure_linux(paths: &ProjectPaths, platform: &PlatformSdk, exports: &[String]) -> BuildResult<()> {
    println!("cargo::rustc-link-arg-cdylib=-Wl,-z,defs");
    for library in ["dl", "pthread", "m"] {
        println!("cargo::rustc-link-lib=dylib={library}");
    }

    if platform.uses_system_cxxlib {
        println!("cargo::rustc-link-lib=dylib=stdc++");
    } else {
        println!("cargo::rustc-link-lib=static:-bundle=stdc++");
    }

    if !exports.is_empty() {
        let mut script = String::from("{ global:");
        for export in exports {
            validate_symbol(export)?;
            script.push(' ');
            script.push_str(export);
            script.push(';');
        }
        script.push_str(" };\n");

        let path = paths.out_dir.join("cpp_exports.ver");
        write_if_changed(&path, script.as_bytes())?;
        println!("cargo::rustc-link-arg-cdylib=-Wl,--version-script={}", path.display());
    }

    Ok(())
}

fn emit_sdk_library(paths: &ProjectPaths, relative: &str, target: Target, static_library: bool) -> BuildResult<()> {
    validate_relative(relative)?;
    let path = paths.sdk.join(relative);
    if !path.is_file() {
        return Err(format!("SDK library does not exist: {}", path.display()).into());
    }

    let parent = path
        .parent()
        .ok_or_else(|| format!("SDK library has no parent: {}", path.display()))?;
    let file = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("SDK library has an invalid file name: {}", path.display()))?;

    println!("cargo::rustc-link-search=native={}", parent.display());
    match (target, static_library) {
        (Target::WindowsX64, _) => {
            let name = path
                .file_stem()
                .and_then(|name| name.to_str())
                .ok_or_else(|| format!("invalid library name: {file}"))?;
            let kind = if static_library { "static" } else { "dylib" };
            println!("cargo::rustc-link-lib={kind}={name}");
        }
        (Target::LinuxX64, true) => println!("cargo::rustc-link-lib=static:+verbatim={file}"),
        (Target::LinuxX64, false) => {
            let name = file.strip_prefix("lib").unwrap_or(file).strip_suffix(".so").unwrap_or(file);
            println!("cargo::rustc-link-lib=dylib={name}");
        }
    }

    Ok(())
}

fn validate_symbol(symbol: &str) -> BuildResult<()> {
    if symbol.is_empty()
        || !symbol
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'?' | b'@' | b'$'))
    {
        return Err(format!("invalid linker export symbol: {symbol}").into());
    }

    Ok(())
}
