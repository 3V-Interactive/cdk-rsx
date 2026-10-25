"""Read-only accounting of frozen application receipts and native microprobes."""
from pathlib import Path
import hashlib
import json

LANE = Path(__file__).resolve().parent
ROOT = LANE.parents[3]
MIB = 1 << 20
BAND_META = 32 * (512 + 8192)
BAND_STRIDE = BAND_META + 32 * MIB


def arena_end(n):
    if not n:
        return 512
    return 512 + (n - 1) // 32 * BAND_STRIDE + BAND_META + ((n - 1) % 32 + 1) * MIB


def geometry(counters):
    retained = counters["retained_exposed_bytes"]
    retained_arenas = next(n for n in range(2000) if arena_end(n) == retained)
    stable_arenas = counters["arenas"] - retained_arenas
    assert (arena_end(stable_arenas) + 65535) // 65536 * 65536 == counters["stable_capacity_bytes"]
    arena_data = counters["arenas"] * MIB
    return {
        "retained_arenas": retained_arenas,
        "stable_arenas": stable_arenas,
        "arena_data_bytes": arena_data,
        "band_metadata_and_backing_rounding_bytes": counters["store_exposed_bytes"] - arena_data,
        "unallocated_arena_bytes_including_group_free": arena_data - counters["allocated_block_bytes"],
    }


accounting = {}
for name in ("issue_tracker", "knowledge_base"):
    path = ROOT / "playground" / name / "bench" / "report.json"
    raw = path.read_bytes()
    data = json.loads(raw)
    if name == "issue_tracker":
        before = data["checkpoints"][-1]["memory"]["sdk_counters"]
        after = data["memory_after_upgrade"]["sdk_counters"]
    else:
        before = dict(data["keep_upgrade"]["storage_before"])
        after = dict(data["keep_upgrade"]["storage_after"])
    delta = {key: after[key] - before[key] for key in before}
    page_bytes = delta["descriptor_pages"] * 16384
    item = {
        "source": str(path.relative_to(ROOT)), "source_sha256": hashlib.sha256(raw).hexdigest(),
        "before": before, "after": after, "delta": delta,
        "geometry_before": geometry(before), "geometry_after": geometry(after),
        "new_descriptor_page_bytes": page_bytes,
        "non_descriptor_allocated_delta": delta["allocated_block_bytes"] - page_bytes,
        "capacity_growth_less_allocated_growth": delta["store_exposed_bytes"] - delta["allocated_block_bytes"],
    }
    if name == "knowledge_base":
        item["document_block_class_growth_model"] = 100009 * 1024
        item["residual_after_pages_and_document_model"] = delta["allocated_block_bytes"] - page_bytes - 100009 * 1024
    accounting[name] = item

native = json.loads((LANE / "native-results.json").read_text())
accounting["native_summary"] = [
    {
        "shape": run["shape"], "n": run["n"],
        "boundaries": [
            {key: sample[key] for key in ("name", "retained", "stable", "allocated_bytes", "descriptor_pages", "live", "retired")}
            | {"global_free_by_storage": sample["census"]["global_free_by_storage"]}
            for sample in run["samples"]
        ],
    }
    for run in native["runs"]
]
(LANE / "accounting.json").write_text(json.dumps(accounting, indent=2) + "\n")
