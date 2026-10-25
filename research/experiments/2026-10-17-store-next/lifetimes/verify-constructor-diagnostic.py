#!/usr/bin/env python3
"""Build the new static fixture and the existing generated-constructor control."""
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SDK = ROOT / "ver1"
CONTRACTS = runpy.run_path(str(SDK / "tools/check-codec-contracts.py"))


def main():
    output = Path(sys.argv[1]).resolve()
    output.mkdir(parents=True, exist_ok=False)
    environment = os.environ.copy()
    environment.pop("RUSTFLAGS", None)
    environment.pop("CARGO_ENCODED_RUSTFLAGS", None)
    environment.update(CARGO_BUILD_JOBS="6", CARGO_INCREMENTAL="0",
                       CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_TEST_DEBUG="0")
    compiler = subprocess.check_output(
        [environment["RUSTC"], "-Vv"], text=True, env=environment)
    host = next(line.removeprefix("host: ") for line in compiler.splitlines()
                if line.startswith("host: "))
    (output / "toolchain.txt").write_text(compiler)
    inputs = [SDK / "crates/cdk-rsx-store-derive/src/memory_contract.rs",
              SDK / "tools/check-codec-contracts.py", Path(__file__).resolve()]
    hashes = {str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest()
              for path in inputs}
    rows = []
    with tempfile.TemporaryDirectory(prefix="constructor-diagnostic-", dir=SDK / "tmp") as name:
        fixture = Path(name)
        (fixture / "src").mkdir()
        manifest = fixture / "Cargo.toml"
        manifest.write_text(
            '[package]\nname="constructor-diagnostic-fixture"\nversion="0.0.0"\nedition="2024"\n'
            '[workspace]\n[dependencies]\n'
            + ''.join(f'{package}={{path="{SDK / "crates" / package}"}}\n'
                      for package in ("cdk-rsx-store", "cdk-rsx-collections", "cdk-rsx")))
        (fixture / "src/main.rs").write_text("fn main() {}\n")
        subprocess.run(["cargo", "generate-lockfile", "--offline", "--manifest-path", str(manifest)],
                       check=True, env=environment)
        invalid, diagnostic = CONTRACTS["CASES"]["object_generated_constructor_collision"]
        valid = CONTRACTS["SERVICE_SETUP"] + (
            'actor.update(&mut store, |v|v.increment()).unwrap(); '
            'assert_eq!(actor.read(&store, |v|v.count()).unwrap(),1);}')
        for label, program, command, expected in [
            ("invalid", invalid, "build", diagnostic),
            ("raw-invalid", invalid.replace("__from_bound:u64", "r#__from_bound:u64"), "build", diagnostic),
            ("valid", valid, "run", None),
        ]:
            (fixture / "src/main.rs").write_text(program)
            (output / f"{label}.rs").write_text(program + "\n")
            result = subprocess.run(
                ["cargo", command, "--offline", "--locked", "--quiet", "--target", host,
                 "--manifest-path", str(manifest)], env=environment, text=True,
                stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            (output / f"{label}.stdout").write_text(result.stdout)
            (output / f"{label}.stderr").write_text(result.stderr)
            if expected is None:
                assert result.returncode == 0, result.stderr
            else:
                assert result.returncode != 0, f"{label}: unexpectedly built"
                assert expected in result.stderr, result.stderr
                assert "E0592" not in result.stderr, result.stderr
            rows.append({"case": label, "command": f"cargo {command}", "exit_code": result.returncode,
                         "expected_diagnostic": expected, "status": "passed"})
            print(f"PASS: {label}", flush=True)
    for path in inputs:
        assert hashlib.sha256(path.read_bytes()).hexdigest() == hashes[str(path.relative_to(ROOT))]
    (output / "summary.json").write_text(json.dumps(
        {"status": "complete", "source_sha256": hashes, "host": host, "cases": rows}, indent=2) + "\n")


if __name__ == "__main__":
    main()
