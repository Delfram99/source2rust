mod emit;
mod enums;
mod headers;
mod model;
mod select;
mod source;
mod wrappers;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("generate-schema: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let mut input = None;
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let mut output = workspace.join("crates/source2rust-cs2/src/schema/generated");
    let mut check = false;
    let mut offline = false;

    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--input") => {
                input = Some(PathBuf::from(
                    args.next().ok_or("--input requires the DumpSource2/schemas directory")?,
                ))
            }
            Some("--output") => output = PathBuf::from(args.next().ok_or("--output requires a directory")?),
            Some("--check") => check = true,
            Some("--offline") => offline = true,
            Some("--help" | "-h") => {
                println!(
                    "Usage: cargo schema [--offline | --input <DumpSource2/schemas>] [--output <directory>] [--check]\n\nDownloads or updates GameTracking-CS2 by default.\nDefault output: crates/source2rust-cs2/src/schema/generated\n--offline uses the cached dump.\n--check verifies existing files without writing."
                );
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {}", arg.to_string_lossy()).into()),
        }
    }

    if input.is_some() && offline {
        return Err("--input and --offline cannot be combined".into());
    }

    let (input, origin) = if let Some(input) = input {
        (input, "local SteamTracking schema dump".to_owned())
    } else {
        source::fetch(workspace, offline)?
    };

    let mut schema = headers::load(&input)?;
    let missing = select::select(&mut schema)?;

    for root in missing {
        eprintln!("Warning: root class '{root}' not found in schema, skipping.");
    }

    let mut files = emit::generate(&schema)?;
    files
        .get_mut("mod.rs")
        .unwrap()
        .insert_str(emit::HEADER.len(), &format!("// Source: {origin}\n"));
    write_output(&output, &files, check)?;

    println!(
        "{} {} classes, {} fields and {} enums in {}",
        if check { "Verified" } else { "Generated" },
        schema.classes.len(),
        schema.classes.values().map(|class| class.fields.len()).sum::<usize>(),
        schema.enums.len(),
        output.display()
    );
    Ok(())
}

fn write_output(output: &Path, files: &BTreeMap<String, String>, check: bool) -> Result<()> {
    let existing = read_existing(output)?;
    if check {
        if &existing != files {
            return Err("generated schema is out of date; run without --check".into());
        }
        return Ok(());
    }

    fs::create_dir_all(output.join("classes"))?;
    fs::create_dir_all(output.join("enums"))?;
    fs::create_dir_all(output.join("wrappers"))?;

    for (path, contents) in files {
        if existing.get(path) != Some(contents) {
            fs::write(output.join(path), contents)?;
        }
    }

    for path in existing.keys().filter(|path| !files.contains_key(*path)) {
        fs::remove_file(output.join(path))?;
    }

    Ok(())
}

fn read_existing(output: &Path) -> Result<BTreeMap<String, String>> {
    let mut existing = BTreeMap::new();
    for folder in ["", "classes", "enums", "wrappers"] {
        let path = output.join(folder);
        if path.is_symlink() {
            return Err(format!("refusing generated directory symlink: {}", path.display()).into());
        }
        if !path.exists() {
            continue;
        }

        for entry in fs::read_dir(&path)? {
            let entry = entry?;
            if entry.path().extension().is_none_or(|ext| ext != "rs") {
                continue;
            }
            if !entry.file_type()?.is_file() {
                return Err(format!("expected a regular file: {}", entry.path().display()).into());
            }

            let contents = fs::read_to_string(entry.path())?.replace("\r\n", "\n");
            if !contents.starts_with(emit::HEADER) {
                return Err(format!(
                    "refusing to overwrite a file not created by this generator: {}",
                    entry.path().display()
                )
                .into());
            }

            let filename = entry.file_name().into_string().map_err(|_| "generated filename is not UTF-8")?;
            let relative = if folder.is_empty() {
                filename
            } else {
                format!("{folder}/{filename}")
            };
            existing.insert(relative, contents);
        }
    }

    Ok(existing)
}
