use std::path::{Path, PathBuf};
use std::process::Command;

use crate::Result;

const REPOSITORY: &str = "https://github.com/SteamTracking/GameTracking-CS2.git";

pub fn fetch(workspace: &Path, offline: bool) -> Result<(PathBuf, String)> {
    let cache = workspace.join("build/GameTracking-CS2");
    if !cache.exists() {
        if offline {
            return Err("no cached GameTracking-CS2 dump; run cargo schema once with network access".into());
        }

        std::fs::create_dir_all(cache.parent().unwrap())?;
        let status = Command::new("git")
            .args(["clone", "--depth", "1", "--filter=blob:none", "--sparse", REPOSITORY])
            .arg(&cache)
            .status()?;
        if !status.success() {
            return Err("could not clone GameTracking-CS2".into());
        }

        git(&cache, &["sparse-checkout", "set", "DumpSource2/schemas"])?;
    } else {
        if git(&cache, &["remote", "get-url", "origin"])? != REPOSITORY {
            return Err("the cached checkout is not the expected GameTracking-CS2 repository".into());
        }
        if !git(&cache, &["status", "--porcelain"])?.is_empty() {
            return Err("the cached GameTracking-CS2 checkout has local changes; use --input or restore the cache manually".into());
        }

        if !offline {
            git(&cache, &["fetch", "--depth", "1", "origin", "master"])?;
            git(&cache, &["checkout", "--detach", "FETCH_HEAD"])?;
        }
    }

    let revision = git(&cache, &["rev-parse", "HEAD"])?;
    let source = format!("https://github.com/SteamTracking/GameTracking-CS2/tree/{revision}/DumpSource2/schemas");

    Ok((cache.join("DumpSource2/schemas"), source))
}

fn git(directory: &Path, arguments: &[&str]) -> Result<String> {
    let output = Command::new("git").arg("-C").arg(directory).args(arguments).output()?;
    if !output.status.success() {
        return Err(format!("git {}: {}", arguments.join(" "), String::from_utf8_lossy(&output.stderr).trim()).into());
    }

    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
