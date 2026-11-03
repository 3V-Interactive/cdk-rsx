#!/usr/bin/env python3
"""Check the finite API/case ledger; unrun benchmark cells never become PASS."""
from __future__ import annotations
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
ENGINES = ("nyxus", "hylix", "minima")
ROLES = ("ashroot", "reference", "flat")


def load(path):
    return json.loads(Path(path).read_text())


def populations(spec, case):
    return spec["populations"][case.get("populations", "small")]


def applies(case, engine, role):
    if engine not in case.get("engines", ENGINES):
        return False, "operation or owning representation is not supported by this engine"
    if role not in case.get("roles", ROLES):
        return False, "prepared structural component is separate from the checked integrity API"
    return True, None


def expected_cells(spec):
    for case in spec["cases"]:
        for engine in ENGINES:
            for role in ROLES:
                for n in populations(spec, case):
                    supported, reason = applies(case, engine, role)
                    yield (case["id"], engine, role, n), supported, reason


def validate_spec(spec, api_path=None):
    assert spec["format"] == "ashroot-overhead-cases-v1"
    assert spec["engines"] == list(ENGINES) and spec["roles"] == list(ROLES)
    ids = [c["id"] for c in spec["cases"]]
    assert len(ids) == len(set(ids)), "duplicate case identity"
    seen = {method for c in spec["cases"] for method in c["covers"]}
    missing = sorted(set(spec["required_methods"]) - seen)
    assert not missing, f"public methods without a case: {missing}"
    root = HERE.parents[1]
    database_names = Counter(re.findall(r"\bpub fn (\w+)", (root / "ashroot/src/database.rs").read_text()))
    declared_names = Counter(m.split(".", 1)[1] for m in spec["required_methods"]
                             if m.startswith(("Database.", "TableRead.")))
    assert database_names == declared_names, "update the ledger for the current Database/TableRead public surface"
    index_names = Counter(re.findall(r"\bpub fn (\w+)", (root / "ashroot/src/index.rs").read_text()))
    declared_index = Counter(m.split(".", 1)[1] for m in spec["required_methods"] if m.startswith("IndexView."))
    assert index_names == declared_index, "update the ledger for the current IndexView public surface"
    for c in spec["cases"]:
        assert re.fullmatch(r"[a-z0-9][a-z0-9-]*", c["id"])
        assert c.get("category", "api") in ("api", "component", "migration")
        assert c["covers"] or c["op"] == "EMPTY"
        assert all(n >= 0 for n in populations(spec, c))
        assert set(c.get("engines", ENGINES)) <= set(ENGINES)
        assert set(c.get("roles", ROLES)) <= set(ROLES)
        if c.get("category") == "component":
            assert "ashroot" not in c["roles"], "components are not integrity-preserving public operations"
    if api_path:
        text = Path(api_path).read_text().split("pub mod table", 1)[0]
        declared = set(re.findall(r"pub const ([A-Z_]+): u16", text))
        used = {c["op"] for c in spec["cases"]} - {"MIGRATE"}
        assert declared == used, f"opcode coverage mismatch: missing={sorted(declared-used)}, extra={sorted(used-declared)}"
    return {"caseCount": len(ids), "publicMethods": len(spec["required_methods"]),
            "matrixCells": sum(1 for _ in expected_cells(spec)),
            "measuredCells": sum(s for _, s, _ in expected_cells(spec)),
            "compileOnly": spec["compile_only"]}


def result_coverage(spec, runs):
    assert len({run.get("variant", "current") for run in runs}) <= 1, "check each source variant separately"
    observed = {}
    for run in runs:
        assert run.get("format") == "ashroot-overhead-run-v1"
        for row in run.get("measurements", []):
            identity = (row["caseId"], row["engine"], row["role"], row["population"])
            previous = observed.get(identity)
            if previous:
                # Multiple real samples are legitimate; neither a failed nor an
                # incomplete sample can disappear behind a later one.
                assert previous["status"] == row["status"], f"conflicting duplicate sample {identity}"
            observed[identity] = row
    rows = []
    for identity, supported, reason in expected_cells(spec):
        result = observed.get(identity)
        status = "NOT_APPLICABLE" if not supported else result.get("status", "UNRUN") if result else "UNRUN"
        if result and not supported:
            assert result["status"] == "NOT_APPLICABLE", f"unsupported cell was measured as an API {identity}"
        rows.append(dict(zip(("caseId", "engine", "role", "population"), identity),
                         status=status, reason=reason))
    missing = [r for r in rows if r["status"] not in ("PASS", "NOT_APPLICABLE")]
    return {"status": "PASS" if not missing else "INCOMPLETE", "unrunOrFailed": len(missing), "cells": rows}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cases", type=Path, default=HERE / "cases.json")
    parser.add_argument("--result", action="append", type=Path, default=[])
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    spec = load(args.cases)
    result = {"format": "ashroot-overhead-coverage-v1",
              "casesSha256": hashlib.sha256(args.cases.read_bytes()).hexdigest(),
              "spec": validate_spec(spec, HERE / "src/api.rs")}
    if args.result:
        result.update(result_coverage(spec, [load(p) for p in args.result]))
    else:
        result["status"] = "SPEC_VALID"
        result["scope"] = "Static case coverage only; no execution/performance claim."
    if args.output:
        args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({k: v for k, v in result.items() if k != "cells"}))
    return 0 if result["status"] in ("PASS", "SPEC_VALID") else 1


if __name__ == "__main__":
    raise SystemExit(main())
