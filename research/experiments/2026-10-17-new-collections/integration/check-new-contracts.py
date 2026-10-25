#!/usr/bin/env python3
"""Focused concrete builds for the isolated new-collection qualification.

Use the granted shared Cargo target after sourcing ver1/tools/env.sh. Sources
come from the production static checker, but this small workspace depends only
on Store and Collections instead of the unrelated SDK package.
"""
from pathlib import Path
import hashlib
import json
import os
import runpy
import subprocess

HERE = Path(__file__).resolve().parent
WORKSPACE = HERE / "native"
checker = runpy.run_path(str(WORKSPACE / "tools/check-codec-contracts.py"))
fixture = HERE / "contract-fixture"
(fixture / "src").mkdir(parents=True, exist_ok=True)
(fixture / "Cargo.toml").write_text(
    '[package]\nname="new-collection-contract-fixture"\nversion="0.0.0"\nedition="2024"\n'
    '[workspace]\n[dependencies]\n'
    f'cdk-rsx-store={{path="{WORKSPACE}/crates/cdk-rsx-store"}}\n'
    f'cdk-rsx-collections={{path="{WORKSPACE}/crates/cdk-rsx-collections"}}\n'
)
cases = {
    name: checker["CASES"][name]
    for name in [
        "collection_conversion_frame_allocation_bound",
        "collection_conversion_frame_multiply_overflow",
        "collection_conversion_frame_add_overflow",
        "radix_key_bound_fixed_encode",
        "radix_value_bound_object_encode",
    ]
}
for bound in [0, 1024, 4096]:
    cases[f"valid_cursor_{bound}"] = (
        checker["collection_conversion_program"](
            cursor=f"cdk_rsx_store::codec::BoundedBytes<{bound}>"
        ),
        None,
    )
rows = []
for name, (program, expected) in cases.items():
    (fixture / "src/main.rs").write_text(program)
    result = subprocess.run(
        ["cargo", "build", "--offline", "--quiet", "--manifest-path", str(fixture / "Cargo.toml")],
        env=dict(os.environ), text=True, capture_output=True,
    )
    (HERE / f"static-{name}.log").write_text(result.stdout + result.stderr)
    if expected is None:
        assert result.returncode == 0, f"{name}: valid contract failed\n{result.stderr}"
    else:
        assert result.returncode != 0, f"{name}: invalid contract compiled"
        assert expected in result.stderr, f"{name}: wrong diagnostic\n{result.stderr}"
        assert "E0080" in result.stderr, f"{name}: failure was not constant evaluation"
    rows.append({
        "name": name,
        "source_sha256": hashlib.sha256(program.encode()).hexdigest(),
        "expected": expected,
        "exit_code": result.returncode,
        "log_sha256": hashlib.sha256((result.stdout + result.stderr).encode()).hexdigest(),
    })
    print(f"PASS {name}", flush=True)
(HERE / "static-receipt.json").write_text(json.dumps(rows, indent=2) + "\n")
