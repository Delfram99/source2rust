use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

const USAGE: &str = "Usage: cargo source2rust new <path>";
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    // Cargo passes the subcommand name as the first argument.
    let mut args = env::args_os().skip(1).peekable();
    args.next_if_eq("source2rust");
    let is_new = args.next_if_eq("new").is_some();
    let args: Vec<_> = args.collect();

    match (is_new, args.as_slice()) {
        (false, []) => println!("{USAGE}"),
        (false, [flag]) if flag == "--version" || flag == "-V" => println!("cargo-source2rust {VERSION}"),
        (_, [flag]) if flag == "--help" || flag == "-h" => println!("Create a Source2Rust plugin for CS2.\n\n{USAGE}"),
        (true, [path]) => {
            return create_plugin(Path::new(path)).unwrap_or_else(|error| {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            });
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}

fn create_plugin(path: &Path) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("expected a plugin directory name")?;

    // Let Cargo validate names, handle workspaces and reject existing destinations.
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(&cargo)
        .args(["new", "--lib", "--vcs", "none", "--"])
        .arg(path)
        .status()?;

    if !status.success() {
        return Ok(ExitCode::FAILURE);
    }

    let manifest = format!(include_str!("../template/Cargo.toml.in"), name = name);
    let readme = format!(include_str!("../template/README.md.in"), name = name);

    fs::write(path.join("Cargo.toml"), manifest)?;
    fs::write(path.join("src/lib.rs"), include_str!("../template/lib.rs"))?;
    fs::write(path.join(".gitignore"), "/target\n")?;
    fs::write(path.join("README.md"), readme)?;

    let status = Command::new(cargo).current_dir(path).args(["add", "source2rust-cs2"]).status()?;

    if !status.success() {
        eprintln!("Project created. Retry `cargo add source2rust-cs2` in {}.", path.display());
        return Ok(ExitCode::FAILURE);
    }

    Ok(ExitCode::SUCCESS)
}
