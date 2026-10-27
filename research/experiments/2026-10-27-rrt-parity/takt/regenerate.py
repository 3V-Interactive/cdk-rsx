#!/usr/bin/env python3
"""Regenerate only this lane's RRT/RRts fixtures through compiled owner CLIs."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[4]
spec = importlib.util.spec_from_file_location("fixture_owner", ROOT / "rrt/tools/regenerate-takt-fixtures.py")
owner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(owner)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rrt-generator", required=True, type=Path)
    parser.add_argument("--rrts-generator", required=True, type=Path)
    parser.add_argument("--receipt", required=True, type=Path)
    args = parser.parse_args()
    rows = []
    for family, executable in [("rrt", args.rrt_generator), ("rrts", args.rrts_generator)]:
        executable = executable.resolve(strict=True)
        generator_hash = digest(executable)
        fixtures = ROOT / owner.OWNERS[family] / "tests/fixtures"
        for output in sorted(fixtures.rglob("*.rs")):
            if not output.read_bytes().startswith(owner.HEADER):
                continue
            document = output.with_suffix(".takt.json")
            bindings = owner.binding_for(output, fixtures)
            inputs = [digest(document), digest(bindings)]
            before = digest(output)
            subprocess.run([str(executable), "generate", str(document), str(bindings), str(output)], check=True)
            assert inputs == [digest(document), digest(bindings)], "generation changed source inputs"
            rows.append({"family": family, "output": str(output.relative_to(ROOT)),
                         "before_sha256": before, "after_sha256": digest(output),
                         "source_map_sha256": digest(output.with_suffix(".rs.map.json")),
                         "generator": str(executable), "generator_sha256": generator_hash})
        assert generator_hash == digest(executable), "generator changed during regeneration"
    args.receipt.parent.mkdir(parents=True, exist_ok=True)
    args.receipt.write_text(json.dumps({"scope": "Owner CLI generation only; no build or IC execution", "fixtures": rows}, indent=2) + "\n")


if __name__ == "__main__":
    main()
