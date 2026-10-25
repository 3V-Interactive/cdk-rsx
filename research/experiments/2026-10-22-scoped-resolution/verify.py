"""Verify the frozen experiment without its SDK checkout, Wasm or PocketIC."""

from fractions import Fraction
from pathlib import Path
import gzip
import hashlib
import json


root = Path(__file__).resolve().parent
for line in (root / "SHA256SUMS").read_text().splitlines():
    digest, name = line.split(maxsplit=1)
    path = (root / name.lstrip("*")).resolve()
    assert path.is_relative_to(root), name
    assert hashlib.sha256(path.read_bytes()).hexdigest() == digest, name

traces = {}
for record in json.loads((root / "trace-index.json").read_text()):
    path = (root / record["path"]).resolve()
    assert path.is_relative_to(root)
    raw = path.read_bytes()
    assert hashlib.sha256(raw).hexdigest() == record["sha256"]
    trace = json.loads(gzip.decompress(raw))
    assert not trace["truncated"] and int(trace["dropped_executions"]) == 0
    executions = trace["executions"]
    assert len(executions) == 64
    assert all(
        entry["attempt"]["status"] == "completed"
        and entry["disposition"]["state"] == "committed"
        and entry["api_type"] == "update"
        for entry in executions
    )
    assert record["row"] not in traces
    traces[record["row"]] = executions

comparison = json.loads((root / "comparison.json").read_text())
assert len(traces) == 16 and len(comparison["rows"]) == 8
for row in comparison["rows"]:
    control = traces["control-" + row["row"]]
    candidate = traces["candidate-" + row["row"]]
    for executions, field in (
        (control, "controlInstructions"),
        (candidate, "candidateInstructions"),
    ):
        total = sum(int(entry["instructions"]) for entry in executions)
        assert total == int(row[field]["total"])
        assert Fraction(total, 64) == Fraction(row[field]["mean"])
    assert all(
        before["accessed_pages"] == after["accessed_pages"]
        and before["dirty_pages"] == after["dirty_pages"]
        and before["page_access_instructions"] == after["page_access_instructions"]
        for before, after in zip(control, candidate)
    )

print("PASS: 1,024 complete updates; 512 matching heap-set/fee pairs; exact instruction totals")
