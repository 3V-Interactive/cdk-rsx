#!/usr/bin/env python3
"""Run bounded survivor host tests without Cargo, Store, or canonical mutations."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[4]
HERE = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(prefix="bounded-host-oracle-", dir=HERE) as directory:
    work = Path(directory)
    shutil.copytree(ROOT / "bench/runner/src/api_cases", work / "api_cases")
    for name in ("main.rs", "api.rs"):
        shutil.copyfile(HERE / "host-probe" / name, work / name)
    for source in (HERE / "bounded-survivor-host-overlay/bench/runner/src/api_cases").glob("*.rs"):
        shutil.copyfile(source, work / "api_cases" / source.name)
    compiler = os.environ.get("RUSTC", "rustc")
    subprocess.run([compiler, "--edition=2024", "--test", str(work / "main.rs"), "-o", str(work / "tests")], check=True)
    subprocess.run([str(work / "tests")], check=True)
    subprocess.run([compiler, "--edition=2024", str(work / "main.rs"), "-o", str(work / "catalog")], check=True)
    actual_catalog = subprocess.check_output([str(work / "catalog")])
    assert actual_catalog == (HERE / "host-probe/catalog.tsv").read_bytes(), "case/method catalog changed"
    print("Case/method catalog unchanged.")
