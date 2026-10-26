#!/usr/bin/env python3
"""Regenerate checked-in Takt fixtures using their compiled owner CLI.

Build the selected generator with the pinned compiler, then pass its executable
as --generator rrt=/absolute/takt-gen and --generator rrts=/absolute/takt-gen.
No Cargo invocation, JSON edit or generated-code patch occurs in this tool.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
OWNERS = {
    "rrt": "rrt/crates/cdk-rsx-takt-generator",
    "rrts": "rrts/crates/cdk-rsx-rrts-takt-generator",
    "hrrt": "hrrt/crates/hrrt-takt-generator",
}
BINDINGS = {
    "contract": "prebuilt-bindings.json",
    "controls": "bindings.json",
    "coordination": "coordination-bindings.json",
    "handler": "bindings.json",
    "inspection": "bindings.json",
    "policy": "remote-bindings.json",
    "recipes": "recipes-bindings.json",
    "remote": "remote-bindings.json",
    "state-names": "bindings.json",
}
HEADER = b"// Generated from Takt format 1."
SIGNATURE = re.compile(rb"^const SIGNATURE:[^\n]+$", re.MULTILINE)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def record(path):
    data = path.read_bytes()
    return {"path": str(path), "bytes": len(data), "sha256": digest(data)}


def binding_for(output, fixture_root):
    if output.parent.name == "fuzz":
        return output.with_name(output.stem + "-bindings.json")
    return fixture_root / BINDINGS[output.stem]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--generator", action="append", default=[], metavar="FAMILY=EXECUTABLE")
    parser.add_argument("--receipt", required=True, type=Path)
    parser.add_argument("--check", action="store_true", help="Compare freshly generated files without writing fixtures")
    parser.add_argument("--signature-only", action="store_true", help="Require unchanged source maps and code outside SIGNATURE")
    args = parser.parse_args()
    generators = {}
    for argument in args.generator:
        family, executable = argument.split("=", 1)
        assert family in OWNERS and family not in generators, argument
        generators[family] = Path(executable).resolve(strict=True)
    generator_records = {family: record(path) for family, path in generators.items()}
    rows, owners = [], {}
    for family, owner in OWNERS.items():
        fixture_root = ROOT / owner / "tests/fixtures"
        outputs = sorted(path for path in fixture_root.rglob("*.rs") if path.read_bytes().startswith(HEADER))
        owners[family] = {"generated_outputs": len(outputs)}
        if not outputs:
            continue
        generator = generators[family]
        for output in outputs:
            document = output.with_suffix(".takt.json")
            bindings = binding_for(output, fixture_root)
            source_before = [record(document), record(bindings)]
            previous = output.read_bytes()
            previous_map = output.with_suffix(".rs.map.json").read_bytes()
            with tempfile.TemporaryDirectory(prefix="takt-fixture-") as temporary:
                fresh = Path(temporary) / output.name
                subprocess.run([str(generator), "generate", str(document), str(bindings), str(fresh)],
                               check=True, stdout=subprocess.PIPE, text=True)
                generated = fresh.read_bytes()
                generated_map = fresh.with_suffix(".rs.map.json").read_bytes()
                old_signatures, new_signatures = SIGNATURE.findall(previous), SIGNATURE.findall(generated)
                assert len(old_signatures) == len(new_signatures) == 1, output
                signature_only = (SIGNATURE.sub(b"SIGNATURE", previous) == SIGNATURE.sub(b"SIGNATURE", generated)
                                  and previous_map == generated_map)
                if args.signature_only:
                    assert signature_only, f"unexpected generated code or source map change: {output}"
                if args.check:
                    assert previous == generated and previous_map == generated_map, f"stale generated fixture: {output}"
                else:
                    # The owner CLI writes the complete generated files and map.
                    subprocess.run([str(generator), "generate", str(document), str(bindings), str(output)],
                                   check=True, stdout=subprocess.PIPE, text=True)
                    assert output.read_bytes() == generated
                    assert output.with_suffix(".rs.map.json").read_bytes() == generated_map
                assert source_before == [record(document), record(bindings)], "authoring inputs changed"
                rows.append({"family": family, "output": str(output.relative_to(ROOT)),
                             "document": str(document.relative_to(ROOT)), "bindings": str(bindings.relative_to(ROOT)),
                             "inputs": source_before, "before_sha256": digest(previous), "after_sha256": digest(generated),
                             "source_map_sha256": digest(generated_map), "signature_only": signature_only,
                             "old_signature": old_signatures[0].decode(), "new_signature": new_signatures[0].decode(),
                             "command": [str(generator), "generate", str(document), str(bindings), str(output)]})
    assert generator_records == {family: record(path) for family, path in generators.items()}, "generator changed"
    report = {"mode": "check" if args.check else "regenerate", "generators": generator_records,
              "owners": owners, "fixtures": rows, "signature_only_required": args.signature_only,
              "scope": "Native owner CLI generation only; no compilation or IC execution"}
    args.receipt.parent.mkdir(parents=True, exist_ok=True)
    args.receipt.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"fixtures": len(rows), "owners": owners, "receipt": str(args.receipt)}))


if __name__ == "__main__":
    main()
