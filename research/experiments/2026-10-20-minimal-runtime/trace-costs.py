"""Summarize the already audited frozen Heavy16 traces; no canister execution."""
import collections
import gzip
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CASES = {
    "minimal": (
        "research/experiments/2026-10-19-page-locality/runs/"
        "rrt-minimal-runtime-500m-complete/memory-trace/1000load-1024batch/completed",
        121_860_888_188,
    ),
    "motoko": (
        "research/experiments/2026-10-20-motoko-current/motoko/trace-complete",
        144_741_895_464,
    ),
}


def summarize(path, expected):
    functions = collections.defaultdict(lambda: collections.Counter())
    files = sorted(path.glob("*.json.gz"))
    assert len(files) == 16
    for file in files:
        trace = json.loads(gzip.decompress(file.read_bytes()))
        assert trace["wasm_page_size"] == 65_536
        for row in trace["executions"]:
            if (not row["dirty_pages_tracked"] or "query" in row["api_type"]
                    or "inspect" in row["api_type"]):
                continue
            accessed = sum(end - start for start, end in row["accessed_pages"])
            dirty = sum(end - start for start, end in row["dirty_pages"])
            assert row["page_access_instructions"] == 80_000 * (accessed + dirty)
            functions[row["function"]].update({
                "calls": 1,
                "instructions": row["instructions"],
                "included_page_instructions": row["page_access_instructions"],
                "accessed_pages": accessed,
                "dirty_pages": dirty,
            })
    assert sum(f["instructions"] for f in functions.values()) == expected
    return dict(sorted(functions.items(), key=lambda item: -item[1]["instructions"]))


if __name__ == "__main__":
    print(json.dumps({name: summarize(ROOT / path, total)
                      for name, (path, total) in CASES.items()}, indent=2))
