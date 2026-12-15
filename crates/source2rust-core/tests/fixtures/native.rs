use std::path::{Path, PathBuf};

pub(crate) fn compile(output: &Path, name: &str, source: &Path, defines: &[&str]) -> PathBuf {
    compile_linked(output, name, source, defines, &[])
}

pub(crate) fn compile_linked(output: &Path, name: &str, source: &Path, defines: &[&str], link_args: &[&str]) -> PathBuf {
    let target = if cfg!(windows) {
        "x86_64-pc-windows-msvc"
    } else {
        "x86_64-unknown-linux-gnu"
    };
    let mut build = cc::Build::new();
    build
        .include(Path::new(env!("RS_ABI_HEADER")).parent().unwrap())
        .cpp(true)
        .target(target)
        .host(target)
        .opt_level(0)
        .cargo_metadata(false);
    for &name in defines {
        build.define(name, None);
    }
    let mut command = build.get_compiler().to_command();
    command.current_dir(output);
    if cfg!(windows) {
        command
            .args(["/nologo", "/std:c++20", "/EHsc", "/MD", "/LD"])
            .arg(source)
            .arg("/link")
            .arg(format!("/OUT:{name}.dll"))
            .arg(format!("/IMPLIB:{name}.lib"));
    } else {
        command
            .args(["-std=c++20", "-shared", "-fPIC"])
            .arg(source)
            .arg("-o")
            .arg(format!("{name}.so"));
    }
    let result = command.args(link_args).output().unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    output.join(name).with_extension(std::env::consts::DLL_EXTENSION)
}
