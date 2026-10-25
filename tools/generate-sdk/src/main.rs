mod emit;
mod model;
#[cfg(test)]
mod tests;

use clang::{Clang, Index, Unsaved};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct Config {
    headers: Vec<String>,
    types: Vec<String>,
    #[serde(default)]
    aliases: BTreeMap<String, String>,
    #[serde(default)]
    functions: Vec<String>,
    #[serde(default)]
    linked: Vec<String>,
    #[serde(default)]
    globals: Vec<String>,
    #[serde(default)]
    exclude: BTreeMap<String, String>,
    #[serde(default)]
    adapters: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    unavailable: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct CompileCommand {
    directory: PathBuf,
    arguments: Vec<String>,
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("generate-sdk: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let mut root = workspace.to_path_buf();
    let mut database = None;
    let mut target = None;
    let mut check = false;
    let mut extra = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => root = args.next().ok_or("--root requires a path")?.into(),
            "--compile-commands" => database = Some(PathBuf::from(args.next().ok_or("--compile-commands requires a path")?)),
            "--target" => target = args.next(),
            "--clang-arg" => extra.push(args.next().ok_or("--clang-arg requires a value")?),
            "--check" => check = true,
            "--help" | "-h" => {
                println!("cargo sdk --target <linux|windows> --compile-commands <path> [--clang-arg <arg>] [--check]");
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    let target = target.ok_or("--target is required")?;
    let triple = match target.as_str() {
        "linux" => "x86_64-unknown-linux-gnu",
        "windows" => "x86_64-pc-windows-msvc",
        _ => return Err("target must be linux or windows".into()),
    };
    let database = database.ok_or("--compile-commands is required; build the native host first")?;
    let commands: Vec<CompileCommand> = serde_json::from_slice(&fs::read(database)?)?;
    let command = commands.first().ok_or("empty compilation database")?;
    let mut clang_args = compilation_args(command);
    clang_args.extend([
        "-x".into(),
        "c++".into(),
        "-std=c++20".into(),
        format!("--target={triple}"),
        "-ferror-limit=10".into(),
    ]);
    clang_args.extend(extra);
    let directory = root.join("crates/source2rust-sys");
    clang_args.insert(0, format!("-I{}", directory.join("native").display()));
    let config_bytes = fs::read(directory.join("bindings.json"))?;
    let mut config: Config = serde_json::from_slice(&config_bytes)?;
    let mut source = config
        .headers
        .iter()
        .map(|header| format!("#include <{header}>\n"))
        .collect::<String>();
    for (name, cpp) in &config.aliases {
        source.push_str(&format!("using {name} = {cpp};\nstatic_assert(sizeof({name}) > 0);\n"));
    }
    let clang = Clang::new()?;
    // libclang installs TLS destructors; keep the DLL loaded until process exit.
    #[cfg(windows)]
    std::mem::forget(clang_sys::get_library());
    let index = Index::new(&clang, false, false);
    let input = directory.join("bindings-input.cpp");
    let mut unit = index
        .parser(&input)
        .arguments(&clang_args)
        .detailed_preprocessing_record(true)
        .unsaved(&[Unsaved::new(&input, &source)])
        .parse()?;
    check_diagnostics(&unit)?;
    let sdk_inputs = input_hashes(&unit, &root.join("external/s2sdk"), "/external/s2sdk/")?;
    let binding_inputs = input_hashes(&unit, &directory.join("native"), "/crates/source2rust-sys/native/")?;
    let mut complete = false;
    for _ in 0..16 {
        let probes = model::template_probes(unit.get_entity(), &config)?;
        let parse_source = format!("{source}\n{probes}");
        unit = index
            .parser(&input)
            .arguments(&clang_args)
            .unsaved(&[Unsaved::new(&input, &parse_source)])
            .parse()?;
        check_diagnostics(&unit)?;
        let additions = model::template_bases(unit.get_entity(), &config);
        if additions.is_empty() {
            complete = true;
            break;
        }
        for (name, cpp) in additions {
            source.push_str(&format!("using {name} = {cpp};\nstatic_assert(sizeof({name}) > 0);\n"));
            config.aliases.insert(name, cpp);
        }
    }
    if !complete {
        return Err("template base discovery did not converge".into());
    }
    let sdk = root.join("external/s2sdk");
    let revision = git(&sdk, &["rev-parse", "HEAD"])?;
    if !git(&sdk, &["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        return Err("s2sdk has local changes; bindings must be generated from a pinned SDK revision".into());
    }
    let model = model::extract(unit.get_entity(), &config)?;
    let (rust, cpp) = emit::generate(&model, &source)?;
    let validation_source = format!(
        "#include \"{}\"\n{cpp}",
        directory.join("native/bridge.hpp").display().to_string().replace('\\', "/")
    );
    let validation = index
        .parser(&input)
        .arguments(&clang_args)
        .unsaved(&[Unsaved::new(&input, &validation_source)])
        .parse()?;
    let errors = validation
        .get_diagnostics()
        .into_iter()
        .filter(|d| d.get_severity() >= clang::diagnostic::Severity::Error)
        .collect::<Vec<_>>();
    if !errors.is_empty() {
        return Err(format!(
            "generated C++ did not compile:\n{}",
            errors.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n")
        )
        .into());
    }
    let contract = format!(
        "{:x}",
        Sha256::digest(format!(
            "{triple}\n{revision}\n{}\n{}\n{rust}\n{cpp}",
            serde_json::to_string(&sdk_inputs)?,
            serde_json::to_string(&binding_inputs)?
        ))
    );
    let rust = rust.replace("@CONTRACT@", &contract).replace("@REVISION@", &revision);
    let cpp = cpp.replace("@CONTRACT@", &contract);
    let report = serde_json::to_string_pretty(&serde_json::json!({
        "sdk_revision": revision,
        "target": triple,
        "contract": contract,
        "config_hash": text_hash(&config_bytes)?,
        "sdk_inputs": sdk_inputs,
        "binding_inputs": binding_inputs,
        "functions": model.functions.len(),
        "types": model.types.len(),
        "declarations": model.coverage,
    }))? + "\n";
    for (path, contents) in [
        (directory.join(format!("src/generated/{target}.rs")), rust),
        (directory.join(format!("native/generated/{target}.inc")), cpp),
        (directory.join(format!("coverage/{target}.json")), report),
    ] {
        if check {
            if fs::read_to_string(&path)?.replace("\r\n", "\n") != contents {
                return Err(format!("{} is out of date", path.display()).into());
            }
        } else {
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, contents)?;
        }
    }
    println!(
        "{target}: {} operations, {} types; contract {contract}",
        model.functions.len(),
        model.types.len()
    );
    Ok(())
}

fn check_diagnostics(unit: &clang::TranslationUnit<'_>) -> Result<()> {
    let errors = unit
        .get_diagnostics()
        .into_iter()
        .filter(|d| d.get_severity() >= clang::diagnostic::Severity::Error)
        .map(|d| d.to_string())
        .collect::<Vec<_>>();
    if !errors.is_empty() {
        return Err(errors.join("\n").into());
    }
    Ok(())
}

fn text_hash(bytes: &[u8]) -> Result<String> {
    Ok(format!(
        "{:x}",
        Sha256::digest(std::str::from_utf8(bytes)?.replace("\r\n", "\n").as_bytes())
    ))
}

fn input_hashes(unit: &clang::TranslationUnit<'_>, directory: &Path, prefix: &str) -> Result<BTreeMap<String, String>> {
    let mut inputs = BTreeMap::new();
    for entity in unit.get_entity().get_children() {
        if entity.get_kind() != clang::EntityKind::InclusionDirective {
            continue;
        }
        let Some(file) = entity.get_file() else {
            continue;
        };
        let path = file.get_path();
        let spelling = path.to_string_lossy().replace('\\', "/");
        let Some((_, relative)) = spelling.split_once(prefix) else {
            continue;
        };
        let hash = text_hash(&fs::read(&path)?)?;
        if hash != text_hash(&fs::read(directory.join(relative))?)? {
            return Err(format!("compilation database uses different headers: {}", path.display()).into());
        }
        inputs.insert(relative.to_owned(), hash);
    }
    if inputs.is_empty() {
        return Err(format!("no headers found for {prefix} in the compilation database").into());
    }
    Ok(inputs)
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git").arg("-C").arg(root).args(args).output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn compilation_args(command: &CompileCommand) -> Vec<String> {
    let mut result = vec![format!("-working-directory={}", command.directory.display())];
    let mut args = command.arguments.iter().skip(1);
    while let Some(arg) = args.next() {
        if matches!(arg.as_str(), "-I" | "-D" | "-isystem" | "-include") {
            result.push(arg.clone());
            if let Some(value) = args.next() {
                result.push(value.clone());
            }
        } else if arg.starts_with("-I") || arg.starts_with("-D") {
            result.push(arg.clone());
        } else if let Some(value) = arg.strip_prefix("/external:I").or_else(|| arg.strip_prefix("/I")) {
            result.push(format!("-I{value}"));
        } else if let Some(value) = arg.strip_prefix("/D") {
            result.push(format!("-D{value}"));
        }
    }
    result
}
