use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{TaskResult, plugin_crate};

const FORMATTERS: [&str; 7] = [
    "clang-format",
    "clang-format-19",
    "clang-format-18",
    "clang-format-17",
    "clang-format-16",
    "clang-format-15",
    "clang-format-14",
];

pub(super) fn run(root: &Path, check: bool) -> TaskResult<()> {
    let mut files = Vec::new();
    collect_cpp_files(&plugin_crate(root).join("cpp"), &mut files)?;
    collect_cpp_files(&root.join("extensions/sdk-cs2/native"), &mut files)?;

    let flags: &[&str] = if check { &["--dry-run", "--Werror"] } else { &["-i"] };
    for formatter in FORMATTERS {
        match Command::new(formatter).arg("--style=file").args(flags).args(&files).status() {
            Ok(status) if status.success() => return Ok(()),
            Ok(status) => return Err(format!("{formatter} failed with status {status}").into()),
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
        }
    }

    Err("clang-format was not found".into())
}

fn collect_cpp_files(directory: &Path, files: &mut Vec<PathBuf>) -> TaskResult<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();

        if path.is_dir() {
            collect_cpp_files(&path, files)?;
        } else if matches!(
            path.extension().and_then(|extension| extension.to_str()),
            Some("cpp" | "hpp" | "h" | "inl")
        ) {
            files.push(path);
        }
    }

    Ok(())
}
