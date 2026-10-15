use std::path::{Path, PathBuf};
use std::process::Command;

use crate::Result;

const REPOSITORY: &str = "https://github.com/SteamTracking/GameTracking-CS2.git";

pub fn fetch(workspace: &Path, offline: bool) -> Result<[PathBuf; 3]> {
    let cache = workspace.join("build/GameTracking-events");
    if !cache.exists() {
        if offline {
            return Err("no cached event definitions; run cargo events first".into());
        }
        std::fs::create_dir_all(cache.parent().unwrap())?;
        let status = Command::new("git")
            .args(["clone", "--depth", "1", "--filter=blob:none", "--sparse", REPOSITORY])
            .arg(&cache)
            .status()?;
        if !status.success() {
            return Err("could not clone GameTracking-CS2".into());
        }
        git(
            &cache,
            &[
                "sparse-checkout",
                "set",
                "game/core/pak01_dir/resource",
                "game/csgo/pak01_dir/resource",
            ],
        )?;
    } else {
        if git(&cache, &["remote", "get-url", "origin"])? != REPOSITORY {
            return Err("unexpected event cache repository".into());
        }
        if !git(&cache, &["status", "--porcelain"])?.is_empty() {
            return Err("event cache contains local changes".into());
        }
        if !offline {
            git(&cache, &["fetch", "--depth", "1", "origin", "master"])?;
            git(&cache, &["checkout", "--detach", "FETCH_HEAD"])?;
        }
    }
    println!("GameTracking-CS2 {}", git(&cache, &["rev-parse", "HEAD"])?);
    Ok([
        cache.join("game/core/pak01_dir/resource/core.gameevents"),
        cache.join("game/csgo/pak01_dir/resource/game.gameevents"),
        cache.join("game/csgo/pak01_dir/resource/mod.gameevents"),
    ])
}

fn git(path: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git").arg("-C").arg(path).args(args).output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
