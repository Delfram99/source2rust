mod build_command;
mod format_cpp;

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

type TaskResult<T> = Result<T, Box<dyn std::error::Error>>;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("xtask failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> TaskResult<()> {
    let mut arguments = env::args().skip(1);
    let command = arguments.next().unwrap_or_else(|| "build".to_owned());

    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask must be located directly inside the workspace")?;

    match command.as_str() {
        "build" => build_command::run(root, arguments),
        "fmt-cpp" => {
            if let Some(argument) = arguments.next() {
                return Err(format!("unexpected argument for fmt-cpp: {argument}").into());
            }

            format_cpp::run(root)
        }
        _ => Err(format!("unknown command {command}; expected build or fmt-cpp").into()),
    }
}

fn plugin_crate(root: &Path) -> PathBuf {
    root.join("crates/source2rust-mm")
}
