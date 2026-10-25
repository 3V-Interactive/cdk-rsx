#!/usr/bin/env python3
"""Replay a compiler-only exact-sized native-payload layout investigation."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--out-dir", type=Path, default=ROOT / "rrt/tmp/compact-value-replay")
out = parser.parse_args().out_dir.resolve()
out.mkdir(parents=True, exist_ok=True)
compiler = subprocess.check_output(["rustc", "-vV"], text=True)
if "7df81381d027710708209f36b98d11b1c88f8d2e" not in compiler:
    raise SystemExit("Source ver1/tools/env.sh: this probe qualifies only the pinned compiler")
for key, value in {"CARGO_UNSTABLE_CHECKSUM_FRESHNESS": "true", "CARGO_BUILD_FINGERPRINT": "content"}.items():
    if os.environ.get(key) != value:
        raise SystemExit(f"Expected {key}={value}")
(out / "compiler.txt").write_text(compiler)
rows = []

def command(name, arguments, expected=0, diagnostic=None):
    result = subprocess.run(arguments, cwd=out, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    (out / f"{name}.stdout").write_text(result.stdout)
    (out / f"{name}.stderr").write_text(result.stderr)
    row = {"name": name, "argv": [str(a) for a in arguments], "exit_code": result.returncode}
    rows.append(row)
    if expected == "failure":
        assert result.returncode != 0, row
    else:
        assert result.returncode == expected, row
    if diagnostic:
        assert diagnostic in result.stderr, row
    return result

common = ["rustc", "--edition=2024", "-C", "opt-level=1"]
command("single-build", common + [str(HERE / "helper.rs"), "-o", str(out / "single")])
command("single-layout", [str(out / "single")])
rlib = out / "libcompact_probe.rlib"
command("library-build", common + ["--crate-name", "compact_probe", "--crate-type", "rlib", str(HERE / "library.rs"), "-o", str(rlib)])
consumer = [str(HERE / "consumer.rs"), "--extern", f"compact_probe={rlib}"]
command("consumer-default", common + consumer + ["-o", str(out / "default")], "failure", "the compiler unexpectedly panicked")
command("consumer-legacy", common + ["-Znext-solver=coherence"] + consumer + ["-o", str(out / "legacy")], "failure", "error[E0275]")
command("consumer-feature-build", common + ["-Zcrate-attr=feature(generic_const_exprs)", "-Aincomplete_features"] + consumer + ["-o", str(out / "feature")])
command("consumer-feature-layout", [str(out / "feature")])

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

receipt = {
    "kind": "compiler-only feasibility, not SDK correctness or performance",
    "compiler": compiler,
    "env": {key: os.environ[key] for key in ["CARGO_UNSTABLE_CHECKSUM_FRESHNESS", "CARGO_BUILD_FINGERPRINT"]},
    "source": {str(path.relative_to(ROOT)): digest(path) for path in sorted(HERE.glob("*")) if path.is_file()},
    "commands": rows,
    "output": {path.name: digest(path) for path in sorted(out.iterdir()) if path.suffix in [".stdout", ".stderr", ".txt"]},
}
(out / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
print("Expected compiler successes/failures reproduced; exact source and output hashes saved.")
