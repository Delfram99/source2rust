"""Select the server build and integration tests for a push or pull request."""

import json
import os
from pathlib import Path
import subprocess
import tomllib


INDEPENDENT_CRATES = {"source2rust-cs2", "cargo-source2rust", "source2rust-keyvalues-serde"}
SERVER_INPUTS = (
    "crates/source2rust-mm/", "crates/source2rust-core/", "crates/source2rust-abi/",
    "crates/source2rust-host/", "crates/source2rust-runtime/", "extensions/", "addons/", "xtask/",
    # The native extension reads these directly from the sys crate.
    "crates/source2rust-sys/bindings.json", "crates/source2rust-sys/coverage/",
    "external/metamod-source", "external/s2sdk", "external/nlohmann/", ".gitmodules",
    "Cargo.toml", "Cargo.lock", ".cargo/", "rust-toolchain.toml", "LICENSE", "THIRD_PARTY_NOTICES.md",
    ".github/workflows/ci.yml", ".github/scripts/ci-scope.py",
)


def build_lock(revision):
    result = subprocess.run(["git", "show", f"{revision}:Cargo.lock"], capture_output=True)
    if result.returncode:
        return None

    # Ignore independent workspace version bumps, but keep all dependency changes.
    lock = tomllib.loads(result.stdout.decode())
    for package in lock["package"]:
        if "source" not in package and package["name"] in INDEPENDENT_CRATES:
            del package["version"]
    return lock


def changed_files():
    event = os.environ["GITHUB_EVENT_NAME"]
    if event == "workflow_dispatch":
        return None  # Release needs both artifacts for this exact commit.

    base = "HEAD^1"  # Compare the proposed PR merge with its base branch.
    if event == "push":
        base = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))["before"]

    diff = subprocess.run(["git", "diff", "--no-renames", "--name-only", "-z", base, "HEAD"], capture_output=True)
    if diff.returncode:
        print("Cannot compare against the previous revision. Running full CI.")
        return None

    paths = {os.fsdecode(p) for p in diff.stdout.split(b"\0") if p}
    if "Cargo.lock" in paths and any(p.endswith("/Cargo.toml") for p in paths):
        previous = build_lock(base)
        if previous is not None and previous == build_lock("HEAD"):
            paths.remove("Cargo.lock")
    return paths


paths = changed_files()
checks = "code"
if paths is not None:
    docs = {p for p in paths if p.endswith(".md") and p not in SERVER_INPUTS}
    paths -= docs
    if not paths:
        # Library READMEs are included in rustdoc and can contain runnable examples.
        rustdoc = "external/keyvalues-serde/README.md" in docs or any(
            Path(p).match("crates/source2rust-*/README.md") for p in docs
        )
        checks = "doctests" if rustdoc else "none"

build = paths is None or any(
    p.startswith(SERVER_INPUTS) and not (p.startswith(("crates/", "xtask/")) and "/tests/" in p)
    for p in paths
)

# The generator tests build a native provider. Core fixtures use the plugin SDK.
native_tests = build or any(p.startswith(("tools/generate-sdk/", "crates/source2rust-sys/")) for p in paths)
core_tests = build or any(p.startswith((
    "crates/source2rust-core/", "crates/source2rust-sdk/", "crates/source2rust-macros/", "external/keyvalues-serde/",
)) for p in paths)

with open(os.environ["GITHUB_OUTPUT"], "a") as output:
    print(f"checks={checks}", file=output)
    print(f"build={str(build).lower()}", file=output)
    print(f"native_tests={str(native_tests).lower()}", file=output)
    print(f"core_tests={str(core_tests).lower()}", file=output)
