#!/usr/bin/env python3
"""Compile the new associated-buffer proof with an ordinary feature-free consumer."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import time


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    source = Path(__file__).resolve().parent
    rustc = shutil.which("rustc")
    assert rustc, "source ver1/tools/env.sh first"
    compiler = subprocess.check_output([rustc, "-vV"], text=True)
    assert "7df81381d027710708209f36b98d11b1c88f8d2e" in compiler, compiler
    sources = {name: digest(source / name) for name in ["library.rs", "consumer.rs", "replay.py"]}
    receipt = {"scope": "standalone compiler/layout proof; no SDK, Store, persistence or ownership implementation",
               "compiler": compiler, "rustc": rustc, "source_sha256": sources,
               "consumer_feature_attributes": [], "library_features": ["associated_type_defaults"],
               "not_enabled": ["generic_const_exprs", "specialization", "consumer solver override"],
               "environment": {key: os.environ.get(key) for key in
                               ["CARGO_UNSTABLE_CHECKSUM_FRESHNESS", "CARGO_BUILD_FINGERPRINT", "RUSTFLAGS"]},
               "steps": []}
    commands = [
        ("library", [rustc, "--edition=2024", "--crate-name=selected_buffer_probe", "--crate-type=rlib",
                     str(source / "library.rs"), "-o", str(out / "libselected_buffer_probe.rlib")]),
        ("consumer", [rustc, "--edition=2024", str(source / "consumer.rs"), "--extern",
                      f"selected_buffer_probe={out / 'libselected_buffer_probe.rlib'}", "-o", str(out / "consumer")]),
        ("execute", [str(out / "consumer")]),
    ]
    for name, command in commands:
        start = time.monotonic()
        result = subprocess.run(command, capture_output=True)
        elapsed = time.monotonic() - start
        (out / f"{name}.stdout").write_bytes(result.stdout)
        (out / f"{name}.stderr").write_bytes(result.stderr)
        receipt["steps"].append({"name": name, "argv": command, "returncode": result.returncode,
                                 "wall_seconds": elapsed,
                                 "stdout_sha256": digest(out / f"{name}.stdout"),
                                 "stderr_sha256": digest(out / f"{name}.stderr")})
        if result.returncode:
            break
    receipt["source_unchanged"] = all(digest(source / p) == h for p, h in sources.items())
    receipt["artifacts"] = {name: {"bytes": (out / name).stat().st_size, "sha256": digest(out / name)}
                             for name in ["libselected_buffer_probe.rlib", "consumer"] if (out / name).exists()}
    receipt["pass"] = len(receipt["steps"]) == 3 and all(s["returncode"] == 0 for s in receipt["steps"]) and receipt["source_unchanged"]
    (out / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps({"pass": receipt["pass"], "steps": [
        {k: step[k] for k in ["name", "returncode", "wall_seconds"]} for step in receipt["steps"]]}))
    if not receipt["pass"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
