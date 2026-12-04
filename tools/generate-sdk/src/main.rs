mod adapters;
mod compiler;
mod coverage;
mod emit;
mod ergonomic;
#[path = "../../../crates/source2rust-mm/builder/input_hash.rs"]
mod input_hash;
#[path = "../../../extensions/sdk-cs2/builder/libraries.rs"]
mod libraries;
mod model;
mod provider;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use clang::{Clang, Index, TranslationUnit, Unsaved};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use compiler::{CompileCommand, compilation_args, prepare_database};
use coverage::coverage_changes;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct Config {
    #[serde(default = "default_game")]
    game: String,
    #[serde(default)]
    sdk_libraries: libraries::SdkLibraries,
    #[serde(default)]
    requirements: BTreeMap<String, BTreeSet<String>>,
    #[serde(skip)]
    generated_adapters: BTreeMap<String, String>,
    #[serde(skip)]
    unsupported_adapters: BTreeMap<String, String>,
    headers: Vec<String>,
    #[serde(default)]
    ergonomic: ergonomic::Config,
    #[serde(default)]
    abi_revisions: BTreeMap<String, u32>,
    #[serde(default)]
    types: Vec<String>,
    #[serde(default)]
    type_headers: Vec<String>,
    #[serde(default)]
    collections: BTreeMap<String, adapters::Collection>,
    #[serde(default)]
    callbacks: BTreeMap<String, adapters::Callback>,
    #[serde(default)]
    subscriptions: BTreeMap<String, String>,
    #[serde(default)]
    virtual_hooks: bool,
    #[serde(default)]
    steam_callbacks: bool,
    #[serde(default)]
    typed_virtual_hooks: bool,
    #[serde(default)]
    aliases: BTreeMap<String, String>,
    #[serde(default)]
    functions: Vec<String>,
    #[serde(default)]
    linked: Vec<String>,
    #[serde(default)]
    globals: Vec<String>,
    #[serde(default)]
    enum_headers: Vec<String>,
    #[serde(default)]
    constants: Vec<String>,
    #[serde(skip)]
    constant_probes: BTreeMap<String, String>,
    #[serde(default)]
    exclude: BTreeMap<String, String>,
    #[serde(skip)]
    safety_exclusions: BTreeMap<String, String>,
    #[serde(default)]
    unsafe_allow: BTreeSet<String>,
    #[serde(default)]
    adapters: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    unavailable: BTreeMap<String, String>,
}

impl Config {
    fn validate_game(&self) -> Result<()> {
        if self.game != "cs2" {
            return Err(format!("unsupported SDK game {:?}; currently supported: cs2", self.game).into());
        }

        Ok(())
    }

    fn exclusion(&self, name: &str, declaration: &str) -> Option<&String> {
        self.exclude.get(declaration).or_else(|| self.exclude.get(name)).or_else(|| {
            self.safety_exclusions
                .get(name)
                .filter(|_| !self.unsafe_allow.contains(declaration))
        })
    }
}

fn default_game() -> String {
    "cs2".into()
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
    let mut accept_breaking = false;
    let mut plugin = None;
    let mut build = false;
    let mut extra = Vec::new();

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => root = args.next().ok_or("--root requires a path")?.into(),
            "--plugin" => {
                plugin = Some(std::path::absolute(
                    args.next().ok_or("--plugin requires a plugin or bindings crate directory")?,
                )?)
            }
            "--build" => build = true,
            "--compile-commands" => database = Some(PathBuf::from(args.next().ok_or("--compile-commands requires a path")?)),
            "--target" => target = Some(args.next().ok_or("--target requires linux or windows")?),
            "--clang-arg" => extra.push(args.next().ok_or("--clang-arg requires a value")?),
            "--check" => check = true,
            "--accept-breaking" => accept_breaking = true,
            "--help" | "-h" => {
                println!(
                    "cargo sdk [--plugin <plugin-dir|bindings-crate> [--build]] [--target <linux|windows>] [--compile-commands <path>] [--clang-arg <arg>] [--check] [--accept-breaking]"
                );
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }

    if check && accept_breaking {
        return Err("--check cannot be combined with --accept-breaking".into());
    }
    if build && (plugin.is_none() || check) {
        return Err("--build requires --plugin and cannot be combined with --check".into());
    }
    if plugin.is_some() && (database.is_some() || !extra.is_empty()) {
        return Err("plugin bindings use the native extension compiler settings".into());
    }

    let root = std::path::absolute(root)?;
    let sys = root.join("crates/source2rust-sys");
    let native = root.join("extensions/sdk-cs2/native");
    let plugin_root = plugin.as_deref().filter(|dir| dir.join("bindings/bindings.json").is_file());
    let bindings = plugin_root.map(|dir| dir.join("bindings"));
    let project = bindings.as_deref().or(plugin.as_deref()).unwrap_or(&sys);

    let config_path = project.join("bindings.json");
    // Generation and packaging share target-specific files in the bindings crate.
    let _lock = if plugin.is_some() && config_path.is_file() {
        let target = project.join("target");
        fs::create_dir_all(&target)?;
        let lock = fs::File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(target.join("source2rust-bindings.lock"))?;
        lock.lock()?;
        Some(lock)
    } else {
        None
    };
    let config_bytes = fs::read(&config_path).map_err(|error| format!("cannot read {}: {error}", config_path.display()))?;
    let mut config: Config = serde_json::from_slice(&config_bytes)?;
    config.validate_game()?;
    if let Some(sdk) = std::env::var_os("SOURCE2RUST_SDK")
        && sdk != config.game.as_str()
    {
        return Err("SOURCE2RUST_SDK must match the game in bindings.json".into());
    }

    let safety_policy = fs::read(native.join("safety-exclusions.json"))?;
    config.safety_exclusions = serde_json::from_slice(&safety_policy)?;

    let target = target.unwrap_or_else(|| std::env::consts::OS.to_owned());
    let triple = match target.as_str() {
        "linux" => "x86_64-unknown-linux-gnu",
        "windows" => "x86_64-pc-windows-msvc",
        _ => return Err("target must be linux or windows".into()),
    };

    let libraries = config.sdk_libraries.resolve(&root.join("external/s2sdk"), &target)?;

    let can_use_bundled = libraries.is_empty() && config.requirements.is_empty() && config.aliases.is_empty();
    let database = match database {
        Some(path) => path,
        None => prepare_database(&root, triple, &config.game)?,
    };
    let commands: Vec<CompileCommand> = serde_json::from_slice(&fs::read(&database)?)?;
    let command = commands.first().ok_or("empty compilation database")?;

    let mut clang_args = compilation_args(command);
    clang_args.extend([
        "-x".into(),
        "c++".into(),
        "-std=c++20".into(),
        format!("--target={triple}"),
        "-ferror-limit=10".into(),
    ]);

    if target == "windows" {
        clang_args.extend(["-fms-extensions".into(), "-fms-compatibility".into()]);
    }

    let directory = if plugin.is_some() { project.join("generated") } else { sys.clone() };

    clang_args.insert(0, format!("-I{}", native.display()));
    let mut source = config
        .headers
        .iter()
        .map(|header| format!("#include <{header}>\n"))
        .collect::<String>();
    if plugin.is_some() {
        source.insert_str(0, "#include \"bridge.hpp\"\n");
    }
    source.insert_str(
        0,
        "#if !defined(SOURCE_ENGINE) || !defined(SE_CS2) || SOURCE_ENGINE != SE_CS2\n#error bindings.json game does not match the native compiler settings\n#endif\n",
    );

    for (name, cpp) in &config.aliases {
        source.push_str(&format!("using {name} = {cpp};\nstatic_assert(sizeof({name}) > 0);\n"));
    }

    source.push_str(&adapters::collections(&mut config)?);

    let clang = Clang::new()?;
    if !extra.iter().any(|arg| arg.starts_with("-resource-dir"))
        && let Some(resource) = clang_resource_directory()
    {
        clang_args.push(format!("-resource-dir={}", resource.display()));
    }
    clang_args.extend(extra);

    // libclang installs TLS destructors; keep the DLL loaded until process exit.
    #[cfg(windows)]
    std::mem::forget(clang_sys::get_library());

    let index = Index::new(&clang, false, false);
    let input = project.join("bindings-input.cpp");
    let mut unit = parse_bindings(&index, &input, &clang_args, &source, true)?;
    model::discover_types(unit.get_entity(), &mut config)?;

    let hook_probes = adapters::native_hook_probes(unit.get_entity(), &config)?;
    if !hook_probes.is_empty() {
        source.push_str(&hook_probes);
        unit = parse_bindings(&index, &input, &clang_args, &source, true)?;
    }

    let mut callbacks = adapters::callbacks(unit.get_entity(), &mut config)?;
    callbacks.push_str(&adapters::steam_callbacks(unit.get_entity(), &mut config)?);
    callbacks.push_str(&adapters::native_hooks(unit.get_entity(), &mut config)?);
    clang_args.push("-DRS_BINDINGS_PARSE".into());
    if !callbacks.is_empty() {
        source.push_str(&callbacks);
        unit = parse_bindings(&index, &input, &clang_args, &source, true)?;
    }

    let headers = included_headers(&unit);
    let sdk_inputs = input_hashes(&headers, &root.join("external/s2sdk"), "/external/s2sdk/")?;
    let mut binding_inputs = input_hashes(&headers, &native, "/extensions/sdk-cs2/native/")?;
    let protobuf_inputs = protobuf_input_hashes(&headers, &root.join("crates/source2rust-mm/build_config.json"))?;
    binding_inputs.insert("safety-exclusions.json".into(), input_hash::digest(&safety_policy));

    source.push_str(&model::constant_probes(unit.get_entity(), &mut config)?);

    let mut complete = false;
    for _ in 0..16 {
        let probes = model::template_probes(unit.get_entity(), &config)?;
        let parse_source = format!("{source}\n{probes}");
        unit = parse_bindings(&index, &input, &clang_args, &parse_source, false)?;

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

    let bytes = model::constant_bytes(unit.get_entity(), &config)?;
    if !bytes.is_empty() {
        source.push_str(&bytes);
        let probes = model::template_probes(unit.get_entity(), &config)?;
        unit = parse_bindings(&index, &input, &clang_args, &format!("{source}\n{probes}"), false)?;
    }

    let sdk = root.join("external/s2sdk");
    let revision = git(&sdk, &["rev-parse", "HEAD"])?;
    if !git(&sdk, &["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        return Err("s2sdk has local changes; bindings must be generated from a pinned SDK revision".into());
    }

    let mut model = model::extract(unit.get_entity(), &config)?;
    let probes = model::template_probes(unit.get_entity(), &config)?;
    let ownership_source = format!("{source}\n{probes}\n{}", ergonomic::ownership_probes(&model));
    let ownership = parse_bindings(&index, &input, &clang_args, &ownership_source, false)?;
    ergonomic::read_ownership(&mut model, ownership.get_entity())?;

    let operations = emit::contracts(&model, triple)?;
    let mut shared_id = None;
    let (mut rust, cpp) = if plugin.is_some() {
        if operations.is_empty() {
            return Err("the selected headers and declarations produced no SDK operations".into());
        }

        let bundled = sys.join(format!("coverage/{target}.json"));
        if can_use_bundled && provider::bundled_covers(&bundled, triple, &revision, &operations)? {
            emit::generate(&model, &source, triple)?
        } else {
            emit::generate_with_interface(&model, &source, triple, |cpp| {
                let id = provider::shared_id(&root, database.parent().unwrap(), cpp, &revision, &libraries)?;
                let prefix = format!("RS.Bindings.{}.{id}", config.game);
                shared_id = Some(id);
                Ok(prefix)
            })?
        }
    } else {
        emit::generate(&model, &source, triple)?
    };

    let validation_source = format!(
        "#include \"{}\"\n{cpp}",
        native.join("bridge.hpp").display().to_string().replace('\\', "/")
    );
    let validation = index
        .parser(&input)
        .arguments(&clang_args.iter().filter(|arg| *arg != "-DRS_BINDINGS_PARSE").collect::<Vec<_>>())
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
            errors
                .iter()
                .flat_map(|d| std::iter::once(d.to_string()).chain(d.get_children().iter().map(ToString::to_string).collect::<Vec<_>>()))
                .collect::<Vec<_>>()
                .join("\n")
        )
        .into());
    }

    let public_api = std::mem::take(&mut rust.public_api);
    let ergonomic_api = std::mem::take(&mut rust.ergonomic_api);
    let rust = rust.files(&target, &revision, &config.game, &root.join("rustfmt.toml"))?;

    let mut digest = Sha256::new();
    for (name, contents) in &rust {
        digest.update(name);
        digest.update([0]);
        digest.update(contents);
    }

    for input in [&sdk_inputs, &binding_inputs, &protobuf_inputs] {
        digest.update(serde_json::to_vec(input)?);
    }

    digest.update(triple);
    digest.update(&revision);
    digest.update(&cpp);
    let contract = hex::encode(digest.finalize());

    let mut report = serde_json::json!({
        "game": config.game,
        "sdk_revision": revision,
        "target": triple,
        "contract": contract,
        "config_hash": input_hash::digest(&config_bytes),
        "sdk_inputs": sdk_inputs,
        "binding_inputs": binding_inputs,
        "protobuf_inputs": protobuf_inputs,
        "functions": model.functions.len(),
        "types": model.types.len(),
        "declarations": model.coverage,
        "public_api": public_api,
        "ergonomic_api": ergonomic_api,
        "operation_contracts": operations,
    });
    if let Some(id) = &shared_id {
        report["shared_provider"] = serde_json::json!(id);
    }
    let report = serde_json::to_string_pretty(&report)? + "\n";

    let report_path = directory.join(format!("coverage/{target}.json"));
    if report_path.exists() {
        let changes = coverage_changes(&fs::read_to_string(&report_path)?, &report)?;
        for change in &changes.messages {
            println!("{change}");
        }

        if changes.breaking && !accept_breaking {
            return Err("binding compatibility requires review; check the reported changes and rerun with --accept-breaking".into());
        }
    }

    let native_output = if plugin.is_some() { directory.join("native") } else { native };
    let mut files = vec![(native_output.join(format!("generated/{target}.inc")), cpp), (report_path, report)];
    files.extend(
        rust.into_iter()
            .map(|(path, contents)| (directory.join("src/generated").join(path), contents)),
    );
    if plugin.is_some() {
        files.extend(provider::files(&directory));
    }

    for (path, contents) in files {
        let existing = match fs::read_to_string(&path) {
            Ok(contents) => Some(contents.replace("\r\n", "\n")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        if existing.as_deref() == Some(&contents) {
            continue;
        }

        if check {
            return Err(format!("{} is out of date", path.display()).into());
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

    if build {
        provider::package(&root, project, plugin_root, triple, &config.game, shared_id.as_deref())?;
    }

    Ok(())
}

fn clang_resource_directory() -> Option<PathBuf> {
    let library = clang_sys::get_library()?;
    let version = clang::get_version();
    let version = version.split("version ").nth(1)?.split_whitespace().next()?;
    let major = version.split('.').next()?;
    let parent = library.path().parent()?;
    // Windows distributions use bin/libclang.dll; Linux packages use lib/libclang.so.
    [parent.join("clang"), parent.parent()?.join("lib/clang")]
        .into_iter()
        .flat_map(|base| [base.join(version), base.join(major)])
        .find(|path| path.join("include/stddef.h").is_file())
}

fn parse_bindings<'idx>(
    index: &'idx Index<'_>,
    input: &Path,
    args: &[String],
    source: &str,
    record_preprocessing: bool,
) -> Result<TranslationUnit<'idx>> {
    let unit = index
        .parser(input)
        .arguments(args)
        .detailed_preprocessing_record(record_preprocessing)
        .unsaved(&[Unsaved::new(input, source)])
        .parse()?;
    check_diagnostics(&unit)?;

    Ok(unit)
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

fn included_headers(unit: &clang::TranslationUnit<'_>) -> BTreeSet<PathBuf> {
    unit.get_entity()
        .get_children()
        .into_iter()
        .filter(|entity| entity.get_kind() == clang::EntityKind::InclusionDirective)
        .filter_map(|entity| entity.get_file().map(|file| file.get_path()))
        .collect()
}

fn input_hashes(headers: &BTreeSet<PathBuf>, directory: &Path, prefix: &str) -> Result<BTreeMap<String, String>> {
    let mut inputs = BTreeMap::new();

    for path in headers {
        let spelling = path.to_string_lossy().replace('\\', "/");
        let Some((_, relative)) = spelling.split_once(prefix) else {
            continue;
        };

        let hash = input_hash::digest(&fs::read(path)?);
        if hash != input_hash::digest(&fs::read(directory.join(relative))?) {
            return Err(format!("compilation database uses different headers: {}", path.display()).into());
        }

        inputs.insert(relative.to_owned(), hash);
    }

    if inputs.is_empty() {
        return Err(format!("no headers found for {prefix} in the compilation database").into());
    }

    Ok(inputs)
}

fn protobuf_input_hashes(headers: &BTreeSet<PathBuf>, build_config: &Path) -> Result<BTreeMap<String, String>> {
    #[derive(Deserialize)]
    struct ProtobufSources {
        #[serde(default)]
        proto_files: Vec<PathBuf>,
        #[serde(default)]
        proto_optional_files: Vec<PathBuf>,
    }

    let sources: ProtobufSources = serde_json::from_slice(&fs::read(build_config)?)?;
    let mut outputs: Vec<_> = sources
        .proto_files
        .into_iter()
        .chain(sources.proto_optional_files)
        .map(|source| source.with_extension("pb.h"))
        .collect();
    outputs.sort_by_key(|name| std::cmp::Reverse(name.components().count()));
    let mut inputs = BTreeMap::new();

    for path in headers {
        let spelling = path.to_string_lossy().replace('\\', "/");
        if !spelling.ends_with(".pb.h") {
            continue;
        }
        let Some(relative) = outputs.iter().find(|name| path.ends_with(name)) else {
            if spelling.contains("/external/s2sdk/") {
                continue;
            }
            return Err(format!("protobuf header is not provided by the SDK build: {}", path.display()).into());
        };

        let name = relative.to_string_lossy().replace('\\', "/");
        let hash = input_hash::digest(&fs::read(path)?);
        if inputs.get(&name).is_some_and(|previous| previous != &hash) {
            return Err(format!("ambiguous protobuf header: {name}").into());
        }

        inputs.insert(name, hash);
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
