mod docs;
mod emit;
mod kv1;
mod source;

#[cfg(test)]
#[path = "../tests/unit/mod.rs"]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("generate-events: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let mut input = None;
    let mut offline = false;
    let mut check = false;

    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--input") => input = Some(PathBuf::from(args.next().ok_or("--input requires a directory")?)),
            Some("--offline") => offline = true,
            Some("--check") => check = true,
            Some("--help" | "-h") => {
                println!("cargo events [--offline | --input <directory>] [--check]");
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {}", arg.to_string_lossy()).into()),
        }
    }

    if offline && input.is_some() {
        return Err("--input and --offline cannot be combined".into());
    }

    let paths = match input {
        Some(path) => ["core", "game", "mod"].map(|name| path.join(format!("{name}.gameevents"))),
        None => source::fetch(workspace, offline)?,
    };
    let events = load_events(paths)?;

    let output = workspace.join("crates/source2rust-cs2/src/events/generated.rs");
    let generated = emit::generate(&events)?;

    if check {
        if fs::read_to_string(output)?.replace("\r\n", "\n") != generated {
            return Err("generated events are out of date".into());
        }
    } else {
        fs::create_dir_all(output.parent().unwrap())?;
        fs::write(output, generated)?;
    }

    println!(
        "Generated {} events, {} fields.",
        events.len(),
        events.values().map(|event| event.fields.len()).sum::<usize>()
    );

    Ok(())
}

fn load_events(paths: [PathBuf; 3]) -> Result<kv1::Events> {
    let mut events = kv1::Events::new();
    for path in paths {
        let source = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let parsed = kv1::parse(&source).map_err(|error| format!("{}: {error}", path.display()))?;

        for (name, event) in parsed {
            events.entry(name).or_default().merge(event);
        }
    }

    Ok(events)
}
