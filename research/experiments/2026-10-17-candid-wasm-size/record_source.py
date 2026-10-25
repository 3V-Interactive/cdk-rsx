#!/usr/bin/env python3
"""Record the selected Candid source and fixed experiment build inputs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tomllib

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("label")
    parser.add_argument("out", type=Path)
    parser.add_argument("--instrumented", action="store_true")
    parser.add_argument("--queries", action="store_true")
    parser.add_argument("--config", action="append", default=[])
    args = parser.parse_args()
    command = ["cargo", "metadata", "--locked", "--offline", "--format-version", "1",
               "--filter-platform", "wasm64-unknown-unknown", "--manifest-path", str(HERE / "Cargo.toml")]
    features = ["measure-queries"] if args.queries else (["measure-codecs"] if args.instrumented else [])
    if features:
        command += ["--features", ",".join(features)]
    for config in args.config:
        command += ["--config", config]
    metadata = json.loads(subprocess.check_output(command, cwd=REPO))
    packages = [p for p in metadata["packages"] if p["name"] == "candid"]
    assert len(packages) == 1 and packages[0]["version"] == "0.10.38"
    package = packages[0]
    candid = Path(package["manifest_path"]).parent
    derives = [p for p in metadata["packages"] if p["name"] == "candid_derive"]
    assert len(derives) == 1 and derives[0]["version"] == "0.10.38"
    derive_package = derives[0]
    derive = Path(derive_package["manifest_path"]).parent
    config = tomllib.loads((REPO / "ver1/.cargo/config.toml").read_text())
    release = tomllib.loads((HERE / "Cargo.toml").read_text())["profile"]["release"]
    source_files = [HERE / p for p in ["Cargo.toml", "Cargo.lock", "canister/Cargo.toml",
                    "canister/build.rs", "canister/src/schema.rs.in", "runner/Cargo.toml",
                    "query_metrics.rs", "measure_instructions.py", "record_source.py"]]
    source_files += list((HERE / "canister/src").rglob("*.rs"))
    source_files += list((HERE / "canister/tests").rglob("*.rs"))
    source_files += list((HERE / "runner/src").rglob("*.rs"))
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPO, text=True).strip()
    report = {
        "label": args.label,
        "git_head": revision,
        "sdk_base_revision": revision,
        "candid": {"version": package["version"], "source": package["source"] or "experiment-local path patch",
                   "source_path": str(candid), "de_rs_sha256": digest(candid / "src/de.rs"),
                   "upstream_git": json.loads((candid / ".cargo_vcs_info.json").read_text())},
        "candid_derive": {"version": derive_package["version"],
                          "source": derive_package["source"] or "experiment-local path patch",
                          "source_path": str(derive),
                          "upstream_git": json.loads((derive / ".cargo_vcs_info.json").read_text())},
        "endpoints": int(os.environ["CANDID_SIZE_ENDPOINTS"]),
        "schema": os.environ["CANDID_SIZE_SCHEMA"],
        "features": features,
        "compiler": subprocess.check_output([os.environ["RUSTC"], "-Vv"], text=True),
        "release_profile": {"opt_level": release.get("opt-level", 3), "lto": release["lto"],
                            "codegen_units": release["codegen-units"]},
        "rustflags": " ".join(config["target"]["wasm64-unknown-unknown"]["rustflags"]),
        "source_hashes": {str(p.relative_to(REPO)): digest(p) for p in sorted(set(source_files))},
        "sdk_sources_sha256": {str(p.relative_to(REPO)): digest(p) for p in sorted((REPO / "ver1/crates").rglob("*"))
                               if p.is_file() and p.suffix in (".rs", ".toml")},
        "candid_sources_sha256": {str(p.relative_to(candid)): digest(p) for p in sorted((candid / "src").rglob("*.rs"))},
        "candid_derive_sources_sha256": {str(p.relative_to(derive)): digest(p) for p in sorted((derive / "src").rglob("*.rs"))},
        "dependency_manifests_sha256": {name: digest(directory / "Cargo.toml")
                                       for name, directory in (("candid", candid), ("candid_derive", derive))},
    }
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "source-receipt.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
