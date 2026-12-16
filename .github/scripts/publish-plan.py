"""Select workspace versions missing from the crates.io sparse index."""

import json
import os
from pathlib import Path
import subprocess
import tomllib
from urllib.error import HTTPError
from urllib.request import urlopen

KEYVALUES = "source2rust-keyvalues-serde"
CS2 = "source2rust-cs2"
INDEPENDENT_CRATES = ("cargo-source2rust", KEYVALUES, CS2)


def published(name, version):
    # All Source2Rust crate names use the index layout for names of 4+ characters.
    url = f"https://index.crates.io/{name[:2]}/{name[2:4]}/{name}"
    try:
        with urlopen(url, timeout=30) as response:
            for line in response:
                entry = json.loads(line)
                if entry["vers"] == version:
                    if entry["yanked"]:
                        raise SystemExit(f"{name}@{version} was yanked. Choose a new version.")
                    return True
    except HTTPError as error:
        if error.code != 404:
            raise
    return False


def main():
    scope = os.environ.get("PUBLISH_SCOPE", "sdk")
    if scope not in ("sdk", "all", *INDEPENDENT_CRATES):
        raise SystemExit(f"Unknown publication scope: {scope!r}")

    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]
    ))
    root = Path(metadata["workspace_root"])
    workspace = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    sdk_version = workspace["package"]["version"]
    versions = {
        package["name"]: package["version"]
        for package in metadata["packages"]
        if "crates-io" in (package["publish"] or [])
    }

    packages = []
    for name, version in versions.items():
        group = name if name in INDEPENDENT_CRATES else "sdk"
        if scope not in ("all", group):
            continue

        if group == "sdk" and version != sdk_version:
            raise SystemExit(f"{name}@{version} must use workspace version {sdk_version}.")

        spec = f"{name}@{version}"
        if published(name, version):
            print(f"Already published: {spec}")
        else:
            print(f"Pending: {spec}")
            packages.extend(["-p", spec])

    prerequisite = {"sdk": KEYVALUES, CS2: "source2rust-sdk"}.get(scope)
    if packages and prerequisite and not published(prerequisite, versions[prerequisite]):
        raise SystemExit(f"Publish {prerequisite}@{versions[prerequisite]} first or select 'all'.")

    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
        print("packages=" + " ".join(packages), file=output)


if __name__ == "__main__":
    main()
