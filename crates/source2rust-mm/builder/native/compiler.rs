use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::Target;
use crate::builder::BuildResult;
use crate::builder::config::{BuildConfig, PlatformSdk, SdkManifest};
use crate::builder::headers::write_if_changed;
use crate::builder::paths::ProjectPaths;

pub(super) struct IncludePaths {
    project: Vec<PathBuf>,
    external: Vec<PathBuf>,
}

impl IncludePaths {
    fn all(&self) -> impl Iterator<Item = &PathBuf> {
        self.project.iter().chain(&self.external)
    }
}

pub(super) fn collect_includes(
    paths: &ProjectPaths,
    config: &BuildConfig,
    sdk: &SdkManifest,
    extension_sources: Option<&[PathBuf]>,
) -> BuildResult<IncludePaths> {
    let mut project = vec![paths.generated.clone(), paths.protobuf.clone()];
    let mut external = vec![paths.metamod.join("core"), paths.khook_include.clone()];
    external.extend(sdk.include_paths.iter().map(|include| paths.sdk.join(include)));

    for include in &config.additional_include_paths {
        let path = paths.resolve_workspace_path(include)?;
        if !path.is_dir() {
            return Err(format!("additional include directory does not exist: {}", path.display()).into());
        }
        external.push(path);
    }

    if let Some(sources) = extension_sources {
        let directories: BTreeSet<_> = sources.iter().filter_map(|source| source.parent()).collect();
        for directory in directories {
            project.push(directory.to_path_buf());
            println!("cargo::rerun-if-changed={}", directory.display());
        }
    } else {
        project.insert(0, paths.cpp_dir.clone());
        println!("cargo::rerun-if-changed={}", paths.cpp_dir.display());
    }

    Ok(IncludePaths { project, external })
}

pub(super) fn collect_defines(
    config: &BuildConfig,
    platform: &PlatformSdk,
    engine_defines: &[String],
    target: Target,
) -> Vec<(String, Option<String>)> {
    let mut raw = vec![
        "_CRT_SECURE_NO_DEPRECATE".to_owned(),
        "_CRT_SECURE_NO_WARNINGS".to_owned(),
        "_CRT_NONSTDC_NO_DEPRECATE".to_owned(),
        "GAME_DLL".to_owned(),
        "RAD_TELEMETRY_DISABLED".to_owned(),
        "X64BITS".to_owned(),
        "PLATFORM_64BITS".to_owned(),
    ];

    match target {
        Target::WindowsX64 => raw.extend(["WIN32", "_WINDOWS", "WIN64", "NOMINMAX", "COMPILER_MSVC", "COMPILER_MSVC64"].map(str::to_owned)),
        Target::LinuxX64 => raw.extend(
            [
                "POSIX",
                "LINUX",
                "_LINUX",
                "GNUC",
                "GNUCLIKE",
                "COMPILER_GCC",
                "stricmp=strcasecmp",
                "_stricmp=strcasecmp",
                "_snprintf=snprintf",
                "_vsnprintf=vsnprintf",
                "HAVE_STDINT_H",
                "_FILE_OFFSET_BITS=64",
            ]
            .map(str::to_owned),
        ),
    }

    if std::env::var("PROFILE").as_deref() == Ok("release") {
        raw.push("NDEBUG".to_owned());
    }

    raw.extend(engine_defines.iter().cloned());
    raw.extend(platform.defines.iter().cloned());
    raw.extend(config.defines.iter().cloned());
    raw.into_iter().map(split_define).collect()
}

fn split_define(value: String) -> (String, Option<String>) {
    match value.split_once('=') {
        Some((name, value)) => (name.to_owned(), Some(value.to_owned())),
        None => (value, None),
    }
}

pub(super) fn compile(
    paths: &ProjectPaths,
    config: &BuildConfig,
    target: Target,
    project_sources: &[PathBuf],
    dependency_sources: &[PathBuf],
    includes: &IncludePaths,
    defines: &[(String, Option<String>)],
) -> BuildResult<()> {
    let mut project = base_build(config, target, defines);
    project.warnings(true).extra_warnings(true);

    for include in &includes.project {
        project.include(include);
    }
    for include in &includes.external {
        match target {
            Target::WindowsX64 => {
                project.flag(format!("/external:I{}", include.display()));
            }
            Target::LinuxX64 => {
                project.flag("-isystem").flag(include.as_os_str());
            }
        }
    }
    if target == Target::WindowsX64 {
        project.flag_if_supported("/external:W0");
    }

    project.files(project_sources);
    let compiler = project.get_compiler();

    let mut dependencies = base_build(config, target, defines);
    dependencies.warnings(false);
    for include in includes.all() {
        dependencies.include(include);
    }
    dependencies.files(dependency_sources);
    let dependency_compiler = dependencies.get_compiler();

    write_compilation_database(
        &paths.out_dir.join("compile_commands.json"),
        &paths.root,
        [(&compiler, project_sources), (&dependency_compiler, dependency_sources)],
    )?;

    println!("cargo::rerun-if-env-changed=SOURCE2RUST_PREPARE_SDK");
    if std::env::var_os("SOURCE2RUST_PREPARE_SDK").as_deref() == Some(std::ffi::OsStr::new("1")) {
        return Ok(());
    }

    project.try_compile("source2rust_native")?;
    dependencies.try_compile("source2rust_dependencies")?;
    Ok(())
}

fn base_build(config: &BuildConfig, target: Target, defines: &[(String, Option<String>)]) -> cc::Build {
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std(&config.cxx_standard)
        .force_frame_pointer(true)
        .link_lib_modifier("+whole-archive")
        // The SDK manifest controls C++ runtime linkage below.
        .cpp_link_stdlib(None);

    match target {
        Target::WindowsX64 => {
            build
                .static_crt(true)
                .flag_if_supported("/utf-8")
                .flag_if_supported("/EHsc")
                .flag_if_supported("/Zc:__cplusplus")
                .flag_if_supported("/Oy-");
        }
        Target::LinuxX64 => {
            build
                .flag_if_supported("-fPIC")
                .flag_if_supported("-fvisibility=hidden")
                .flag_if_supported("-fvisibility-inlines-hidden")
                .flag_if_supported("-fno-strict-aliasing")
                .flag_if_supported("-msse")
                .flag_if_supported("-mfpmath=sse");
        }
    }

    for (name, value) in defines {
        build.define(name, value.as_deref());
    }

    build
}

#[derive(Serialize)]
struct CompilationEntry {
    directory: String,
    file: String,
    arguments: Vec<String>,
}

fn write_compilation_database(path: &Path, root: &Path, groups: [(&cc::Tool, &[PathBuf]); 2]) -> BuildResult<()> {
    let mut entries = Vec::new();
    for (compiler, sources) in groups {
        let mut common = vec![compiler.path().display().to_string()];
        common.extend(compiler.args().iter().map(|argument| argument.to_string_lossy().into_owned()));

        if compiler.is_like_msvc() {
            let includes = compiler
                .get_envs()
                .find(|(name, _)| name.eq_ignore_ascii_case("INCLUDE"))
                .map(|(_, value)| value.to_owned())
                .or_else(|| std::env::var_os("INCLUDE"));
            if let Some(includes) = includes {
                common.extend(std::env::split_paths(&includes).map(|path| format!("/I{}", path.display())));
            }
        }

        common.push(if compiler.is_like_msvc() { "/c" } else { "-c" }.to_owned());
        for source in sources {
            let mut arguments = common.clone();
            arguments.push(source.display().to_string());
            entries.push(CompilationEntry {
                directory: root.display().to_string(),
                file: source.display().to_string(),
                arguments,
            });
        }
    }

    write_if_changed(path, serde_json::to_string_pretty(&entries)?.as_bytes())
}
