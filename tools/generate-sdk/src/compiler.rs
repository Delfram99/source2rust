use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;

use crate::Result;

#[derive(Deserialize)]
pub(super) struct CompileCommand {
    directory: PathBuf,
    arguments: Vec<String>,
}

pub(super) fn prepare_database(root: &Path, triple: &str, game: &str) -> Result<PathBuf> {
    let native = if cfg!(all(target_os = "windows", target_env = "msvc", target_arch = "x86_64")) {
        "x86_64-pc-windows-msvc"
    } else if cfg!(all(target_os = "linux", target_env = "gnu", target_arch = "x86_64")) {
        "x86_64-unknown-linux-gnu"
    } else {
        ""
    };
    if triple != native {
        return Err("automatic preparation requires the native target; provide --compile-commands for cross generation".into());
    }

    let (out, _) = run_extension_cargo(
        Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
            .current_dir(root)
            .env_remove("SOURCE2RUST_PLUGIN_BINDINGS")
            .env("SOURCE2RUST_PREPARE_SDK", "1")
            .env("SOURCE2RUST_SDK", game)
            .args([
                "check",
                "-p",
                "source2rust-extension-sdk-cs2",
                "--no-default-features",
                "--features",
                game,
                "--target",
                triple,
            ]),
    )?;

    let database = out.join("compile_commands.json");
    if !database.is_file() {
        return Err("native build did not provide compile_commands.json".into());
    }

    Ok(database)
}

pub(super) fn run_extension_cargo(command: &mut Command) -> Result<(PathBuf, Option<PathBuf>)> {
    let id = Command::new(command.get_program())
        .current_dir(command.get_current_dir().ok_or("missing SDK workspace directory")?)
        .args(["pkgid", "--locked", "-p", "source2rust-extension-sdk-cs2"])
        .output()?;
    if !id.status.success() {
        return Err(String::from_utf8_lossy(&id.stderr).into_owned().into());
    }
    let package_id = std::str::from_utf8(&id.stdout)?.trim();

    let mut child = command
        .arg("--message-format=json-render-diagnostics")
        .stdout(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().ok_or("failed to capture Cargo output")?;
    let mut build_output = None;
    let mut library = None;

    for line in BufReader::new(stdout).lines() {
        let line = line?;
        let Ok(message) = serde_json::from_str::<serde_json::Value>(&line) else {
            eprintln!("{line}");
            continue;
        };

        if message["reason"] == "compiler-message"
            && let Some(rendered) = message["message"]["rendered"].as_str()
        {
            eprint!("{rendered}");
        }

        if message["package_id"] != package_id {
            continue;
        }
        if message["reason"] == "build-script-executed" {
            build_output = message["out_dir"].as_str().map(PathBuf::from);
        }

        if message["reason"] == "compiler-artifact"
            && message["target"]["kind"] == serde_json::json!(["cdylib"])
            && let Some(files) = message["filenames"].as_array()
        {
            library = files
                .iter()
                .filter_map(|file| file.as_str())
                .map(PathBuf::from)
                .find(|file| matches!(file.extension().and_then(|suffix| suffix.to_str()), Some("dll" | "so")));
        }
    }

    if !child.wait()?.success() {
        return Err("Cargo could not build the native SDK extension".into());
    }

    Ok((build_output.ok_or("missing SDK extension build output")?, library))
}

pub(super) fn build_plugin(project: &Path, triple: &str) -> Result<PathBuf> {
    let manifest = project.join("Cargo.toml").canonicalize()?;
    let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(project)
        .args(["build", "--release", "--lib", "--target", triple, "--manifest-path"])
        .arg(&manifest)
        .arg("--message-format=json-render-diagnostics")
        .stderr(Stdio::inherit())
        .output()?;
    if !output.status.success() {
        return Err("Cargo could not build the gameplay plugin".into());
    }

    for line in output.stdout.split(|byte| *byte == b'\n') {
        let Ok(message) = serde_json::from_slice::<serde_json::Value>(line) else {
            continue;
        };
        if message["reason"] != "compiler-artifact"
            || !message["target"]["crate_types"]
                .as_array()
                .is_some_and(|types| types.iter().any(|kind| kind == "cdylib"))
            || message["manifest_path"]
                .as_str()
                .and_then(|path| Path::new(path).canonicalize().ok())
                .as_ref()
                != Some(&manifest)
        {
            continue;
        }
        if let Some(library) = message["filenames"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| s.as_str())
            .map(PathBuf::from)
            .find(|path| path.extension().is_some_and(|s| s == std::env::consts::DLL_EXTENSION))
        {
            return Ok(library);
        }
    }
    Err("the plugin manifest must define a cdylib library target".into())
}

pub(super) fn compilation_args(command: &CompileCommand) -> Vec<String> {
    let mut result = vec![format!("-working-directory={}", command.directory.display())];
    let mut args = command.arguments.iter().skip(1);

    while let Some(arg) = args.next() {
        let option = match arg.as_str() {
            "/I" | "/external:I" => "-I",
            "/D" => "-D",
            other => other,
        };

        if matches!(option, "-I" | "-D" | "-isystem" | "-include") {
            result.push(option.to_owned());
            if let Some(value) = args.next() {
                result.push(value.clone());
            }
        } else if arg.starts_with("-I") || arg.starts_with("-D") {
            result.push(arg.clone());
        } else if let Some(path) = arg.strip_prefix("/external:I").or_else(|| arg.strip_prefix("/I")) {
            result.push(format!("-I{path}"));
        } else if let Some(define) = arg.strip_prefix("/D") {
            result.push(format!("-D{define}"));
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_separate_and_joined_compiler_options_in_order() {
        let arguments = [
            "cl",
            "/I",
            "SDK headers",
            "/D",
            "CS2=1",
            "/external:I",
            "third party",
            "/Ilocal",
            "/external:Isystem",
            "/DINLINE",
            "-I",
            "include",
            "-DVALUE=2",
            "-isystem",
            "stdlib",
            "-include",
            "config.hpp",
            "/c",
            "source.cpp",
        ];
        let command = CompileCommand {
            directory: "root".into(),
            arguments: arguments.map(String::from).to_vec(),
        };

        assert_eq!(
            compilation_args(&command),
            [
                "-working-directory=root",
                "-I",
                "SDK headers",
                "-D",
                "CS2=1",
                "-I",
                "third party",
                "-Ilocal",
                "-Isystem",
                "-DINLINE",
                "-I",
                "include",
                "-DVALUE=2",
                "-isystem",
                "stdlib",
                "-include",
                "config.hpp"
            ]
        );
    }
}
