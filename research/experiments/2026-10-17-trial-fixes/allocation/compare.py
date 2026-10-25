"""Compare matched, actual native runs; write bytes are not IC instructions."""
from pathlib import Path
import json

LANE = Path(__file__).resolve().parent
baseline = json.loads((LANE / "native-baseline.json").read_text())
fixed = json.loads((LANE / "native-fixed.json").read_text())
graph = []
for before, after in zip(baseline["runs"], fixed["runs"], strict=True):
    assert (before["shape"], before["n"]) == (after["shape"], after["n"])
    boundaries = []
    for old, new in zip(before["samples"], after["samples"], strict=True):
        assert old["name"] == new["name"]
        if old["name"].endswith(":drained"):
            assert old["live"] == new["live"]
            assert old["retired"] == new["retired"] == 0
        boundaries.append({"name": old["name"]} | {
            key: {"baseline": old[key], "fixed": new[key], "delta": new[key] - old[key]}
            for key in ("retained", "stable", "allocated_bytes", "descriptor_pages")
        })
    if "blob_identities_and_content_verified_per_conversion" in before:
        assert before["blob_identities_and_content_verified_per_conversion"] == after["blob_identities_and_content_verified_per_conversion"] == [after["n"]] * 3
        assert before["v2_alias_pairs_verified"] == after["v2_alias_pairs_verified"] == after["n"]
    else:
        assert before["v2_priorities_verified"] == after["v2_priorities_verified"] == after["n"]
        assert before["later_population_verified"] == after["later_population_verified"] == 2 * after["n"]
    graph.append({"shape": after["shape"], "n": after["n"], "boundaries": boundaries})

old_writes = json.loads((LANE / "writes-baseline.json").read_text())
new_writes = json.loads((LANE / "writes-fixed.json").read_text())
writes = []
for before, after in zip(old_writes["runs"], new_writes["runs"], strict=True):
    assert (before["tier"], before["object_max"]) == (after["tier"], after["object_max"])
    for old, new in zip(before["samples"], after["samples"], strict=True):
        assert old["actual_len"] == new["actual_len"]
        assert new["physical_class"] <= old["physical_class"]
    totals = {
        key: {"baseline": sum(s[key] for s in before["samples"]), "fixed": sum(s[key] for s in after["samples"])}
        for key in ("object_payload_written_bytes", "all_store_written_bytes", "root_changed")
    }
    writes.append({"tier": after["tier"], "object_max": after["object_max"], "totals": totals,
                   "baseline": before["samples"], "fixed": after["samples"]})

(LANE / "comparison.json").write_text(json.dumps({"graph": graph, "writes": writes}, indent=2) + "\n")
print("PASS: matched shapes/checks, drained resource counts and physical-class comparisons")
