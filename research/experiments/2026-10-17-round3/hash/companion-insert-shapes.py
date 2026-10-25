"""Classify the measurement lane's finite 32-key probe set without running Store."""
import hashlib
import json
import runpy
from collections import Counter
from pathlib import Path

directory = Path(__file__).parent
model = runpy.run_path(str(directory / "insert-trace.py"))
assert len({h for _, h in model["hashes"]}) == 100_000
offsets = [0, 1, 2, 3, 7, 15, 31, 63, 64, 65, 95, 123, 127, 128, 129, 191,
           255, 256, 257, 383, 511, 512, 513, 767, 1023, 1024, 1535, 2047,
           4095, 8191, 16383, 65535]
cases, counts = [], Counter()
for offset in offsets:
    for capacity in (16, 64):
        case = model["insertion"](100_000, 100_000 + offset, capacity)
        if case["new_capacity"] is None:
            outcome = "splits_leaf"
        elif case["old_capacity"] == 0:
            outcome = "creates_leaf"
        elif case["new_capacity"] > case["old_capacity"]:
            outcome = "grows_capacity"
        else:
            outcome = "fits_capacity"
        case["adaptive_layout_action"] = outcome
        counts[f"capacity{capacity}_{outcome}"] += 1
        cases.append(case)

print(json.dumps({
    "kind": "analytical classification of a fixed finite insertion probe set; not timings or percentiles",
    "base_commit": "1f0076f4e40a2863da31446490a54646f12af445",
    "population": "u64 keys0..100000, no deletion; restored before each insertion",
    "hash_contract": "XXH64 seed0 of little-endian u64; verified100123 upstream vector",
    "model_sha256": hashlib.sha256((directory / "insert-trace.py").read_bytes()).hexdigest(),
    "hash_model_sha256": hashlib.sha256((directory / "geometry64/shape-model.py").read_bytes()).hexdigest(),
    "geometry64_patch_sha256": "b5521eccec9482bf450fd57248cb2d98e0334e80c01e771a8f720f8f315f804c",
    "offsets": offsets,
    "summary": dict(sorted(counts.items())),
    "cases": cases,
}, indent=2))
