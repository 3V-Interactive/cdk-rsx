#!/usr/bin/env python3
"""Calibrate the fake-Cargo addresses with two tiny real native Cargo builds.

No SDK compilation, Wasm compilation, dependencies, or SDK source changes.
Run with: source ver1/tools/env.sh; python3 <this file>
"""

import hashlib
import json
import os
from pathlib import Path
import subprocess

LANE = Path(__file__).resolve().parent
SDK = LANE.parents[3] / "ver1"
OUTPUT = LANE / "evidence/native"
OUTPUT.mkdir(parents=True, exist_ok=True)
env = os.environ.copy()
env.update(CARGO_BUILD_JOBS="3", CARGO_INCREMENTAL="0", CARGO_ENCODED_RUSTFLAGS="", RUSTFLAGS="",
           CARGO_PROFILE_RELEASE_LTO="thin", CARGO_PROFILE_RELEASE_CODEGEN_UNITS="1",
           CARGO_PROFILE_RELEASE_OPT_LEVEL="3", CARGO_PROFILE_RELEASE_DEBUG="0",
           CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS="false", CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS="false",
           CARGO_PROFILE_RELEASE_PANIC="unwind")
rustc = Path(env["RUSTC"])
host = env["ICRUSTMEM_HOST_TARGET"]
base = [str(rustc.with_name("cargo")), "build", "--manifest-path", str(LANE / "native-probe/Cargo.toml"),
        "--lib", "--release", "--target", host, "--offline", "--message-format=json-render-diagnostics"]


def build(revision, options):
    result = subprocess.run([*base, *options], env=env, check=True, text=True, stdout=subprocess.PIPE)
    (OUTPUT / f"{revision}.cargo.jsonl").write_text(result.stdout)
    return next(json.loads(line) for line in result.stdout.splitlines()
                if line.startswith("{") and json.loads(line).get("reason") == "compiler-artifact")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


driver = OUTPUT / "driver.rs"
driver.write_text('fn main() { println!("{}", rsx_app::root::candid().unwrap()); }\n')
executable = OUTPUT / "driver"


def addresses(message):
    return {Path(name).suffix: Path(name) for name in message["filenames"]}


def link(saved, label):
    # Match production's two --extern arguments and Cargo-reported search paths.
    paths = addresses(saved)
    result = subprocess.run([str(rustc), "--edition=2024", "--target", host, str(driver),
                             "--extern", f"rsx_app={paths['.rmeta']}", "--extern", f"rsx_app={paths['.rlib']}",
                             *[arg for path in sorted({str(p.parent) for p in paths.values()})
                               for arg in ("-L", f"dependency={path}")],
                             "-o", str(executable)], env=env, text=True, stderr=subprocess.PIPE)
    (OUTPUT / f"{label}.link.stderr").write_text(result.stderr)
    did = subprocess.check_output([str(executable)], env=env, text=True) if result.returncode == 0 else None
    if did:
        (OUTPUT / f"{label}.did").write_text(did)
    return {"exit_code": result.returncode, "did": did, "stderr": result.stderr}


first = build("v1", [])
before = {kind: digest(path) for kind, path in addresses(first).items()}
second = build("v2", ["--features", "revision-two"])
after = {kind: digest(path) for kind, path in addresses(first).items()}
mixed = link(first, "v1-addresses-after-feature-v2")
assert addresses(first)[".rmeta"] != addresses(second)[".rmeta"]
assert addresses(first)[".rlib"] == addresses(second)[".rlib"]
assert before[".rmeta"] == after[".rmeta"] and before[".rlib"] != after[".rlib"]
assert mixed["exit_code"] != 0 and "E0464" in mixed["stderr"]
matched = link(second, "v2-addresses-after-feature-v2")
assert matched["exit_code"] == 0 and "set_summary" in matched["did"]

# Hash-qualified Cargo paths encode build settings, not source content. Rebuild
# this lane's tiny package with the same features after a source edit; restore
# its authored source even if a command fails. This is a separate scenario from
# the fixed-source feature-revision trial above.
source = LANE / "native-probe/src/lib.rs"
original = source.read_text()
same_before = build("same-settings-source-v1", [])
same_before_hashes = {kind: digest(path) for kind, path in addresses(same_before).items()}
try:
    source.write_text(original.replace("service : { value : () -> (nat64) query }",
                                       "service : { value : () -> (nat64) query; set_summary : (text) -> () }"))
    same_after = build("same-settings-source-v2", [])
    same_after_hashes = {kind: digest(path) for kind, path in addresses(same_before).items()}
    replaced = link(same_before, "v1-addresses-after-same-settings-source-v2")
    assert same_before["filenames"] == same_after["filenames"]
    assert same_before_hashes[".rmeta"] != same_after_hashes[".rmeta"]
    assert replaced["exit_code"] == 0 and "set_summary" in replaced["did"]
finally:
    source.write_text(original)

# Check the pinned Cargo's artifact-dir behavior as a candidate snapshot primitive.
artifact_dir = OUTPUT / "artifact-dir"
snapshot = build("artifact-dir", ["--artifact-dir", str(artifact_dir), "-Zunstable-options"])
copied = sorted(p.name for p in artifact_dir.iterdir())
assert any(p.endswith(".rlib") for p in copied)
report = {
    "feature_revision": {
        "v1_features": first["features"], "v2_features": second["features"],
        "v1_addresses": first["filenames"], "v2_addresses": second["filenames"],
        "v1_sha256": before, "v1_address_sha256_after_v2": after,
        "v1_saved_address_link": mixed, "v2_address_link": matched,
    },
    "source_revision_same_features": {
        "v1_addresses": same_before["filenames"], "v2_addresses": same_after["filenames"],
        "v1_sha256": same_before_hashes, "v1_address_sha256_after_v2": same_after_hashes,
        "v1_saved_address_link": replaced,
    },
    "cargo_artifact_dir": {
        "files": copied, "reported_filenames": snapshot["filenames"],
        "rlib_shares_reported_output_inode": os.path.samefile(
            artifact_dir / addresses(snapshot)[".rlib"].name, addresses(snapshot)[".rlib"]),
    },
}
(OUTPUT / "result.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps(report, indent=2))
