"""Compile examples only; never run an application or mutate SDK source."""
import json
import os
from pathlib import Path
import re
import subprocess

lane = Path(__file__).resolve().parent
repo = lane.parents[3]
cases = [
    ("baseline", "", None),
    ("principal-missing", "principal-field", "E0277"),
    ("principal-enabled", "principal-field,principal", None),
    ("value-is-method", "bad-value-field", "E0615"),
    ("temporary-service", "bad-temporary", "E0716"),
    ("exact-child-version", "bad-child-version", "E0308"),
    ("opaque-child", "bad-child-private", "E0616"),
    ("lifecycle-placement", "bad-lifecycle", "E0603"),
]
results = []
for name, features, expected_error in cases:
    command = [
        "cargo", "check", "--manifest-path", str(lane / "probe/Cargo.toml"),
        "--target", os.environ["ICRUSTMEM_HOST_TARGET"], "--tests", "--offline", "--locked",
    ]
    if features:
        command += ["--features", features]
    run = subprocess.run(command, cwd=repo, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (lane / f"{name}.log").write_text(run.stdout)
    errors = sorted(set(re.findall(r"error\[(E\d+)\]", run.stdout)))
    matched = (run.returncode == 0) if expected_error is None else (run.returncode != 0 and expected_error in errors)
    results.append({
        "name": name, "features": features, "exit_code": run.returncode,
        "expected_error": expected_error, "errors": errors, "matched": matched,
        "log": f"{name}.log", "command": command,
    })
    print(f"{name}: {'PASS' if matched else 'UNEXPECTED'} ({', '.join(errors) or 'compiled'})", flush=True)

report = {
    "kind": "compile-only; no executable or PocketIC run",
    "sdk_revision": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip(),
    "compiler": subprocess.check_output([os.environ["RUSTC"], "-Vv"], text=True),
    "host_target": os.environ["ICRUSTMEM_HOST_TARGET"],
    "results": results,
}
(lane / "compile-results.json").write_text(json.dumps(report, indent=2) + "\n")
raise SystemExit(0 if all(item["matched"] for item in results) else 1)
