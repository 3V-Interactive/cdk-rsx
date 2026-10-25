#!/usr/bin/env python3
"""Check compact evidence hashes, native medians and canonical receipt records."""
from pathlib import Path
import hashlib
import json
import math
import statistics
import tarfile

here = Path(__file__).resolve().parent / "evidence"
index = json.loads((here / "native-index.json").read_text())
with tarfile.open(here / "native-raw.tar.gz") as archive:
    assert {item.name for item in archive} == set(index)
    raw = {item.name: archive.extractfile(item).read() for item in archive}
for name, value in raw.items():
    assert len(value) == index[name]["bytes"]
    assert hashlib.sha256(value).hexdigest() == index[name]["sha256"]
load = lambda name: json.loads(raw[name])
for engine in [False, True]:
    prefix = "engine-" if engine else ""
    samples = load(prefix + "samples.json")
    assert len(samples) == 20
    assert sum(item["arm"] == "candidate" for item in samples) == 10
    for row in load(prefix + "comparison.json"):
        def matches(value):
            return (value["case"] == row["family"]
                    and value["vector_length"] == row["length"]
                    and value["mode"] == row["mode"]) if engine else value["case"] == row["case"]
        medians = {}
        for arm in ["control", "candidate"]:
            values = [value for item in samples if item["arm"] == arm
                      for value in item["rows"] if matches(value)]
            assert len(values) == 10
            medians[arm] = statistics.median(value["work_ns"] + value["cleanup_ns"] for value in values)
            assert medians[arm] == row[arm + "_ns"]
            if engine:
                assert all(value["executions"] == value["due"] == 32 for value in values)
                assert all(value["steps"] == 8 and value["commands"] == 352 for value in values)
            else:
                assert all(value["steps"] == 512 and value["final_retired"] == 0 for value in values)
                assert all(value["final_value"] == values[0]["final_value"] for value in values)
        change = 100 * (medians["candidate"] / medians["control"] - 1)
        assert math.isclose(change, row["change_percent"], abs_tol=1e-10)
counts = load("engine-counts.json")
assert counts["candidate"] == counts["control"]
assert len(counts["candidate"]) == 24
assert all(sum(value) == 80 for value in counts["candidate"].values())
print("PASS: all native hashes, 20+20 processes, 6+24 matched medians and24 counter histograms")
index = json.loads((here / "ic-index.json").read_text())
with tarfile.open(here / "ic-raw-and-provenance.tar.gz") as archive:
    assert {item.name for item in archive} == set(index)
    raw = {item.name: archive.extractfile(item).read() for item in archive}
for name, value in raw.items():
    assert len(value) == index[name]["bytes"]
    assert hashlib.sha256(value).hexdigest() == index[name]["sha256"]
for name, data in raw.items():
    if name.endswith(".SHA256SUMS"):
        folder = str(Path(name).parent)
        for line in data.decode().splitlines():
            digest, filename = line.split("  ")
            # The packet intentionally avoids duplicating frozen Wasm images.
            if not filename.endswith(".wasm"):
                assert hashlib.sha256(raw[folder + "/" + filename]).hexdigest() == digest
    if name.endswith(".build.json"):
        receipt = json.loads(data)
        assert receipt["candid_source"] == "root::candid() from the application's native rlib"
        assert receipt["cargo_fingerprint"] == "content"
for name in ["fourcans", "chat"]:
    receipt = load(f"tiny-vectors-{name}-canonical/process-receipt.json")
    assert receipt["returncode"] == 0 and receipt["changed_files"] == []
    observer = load(f"tiny-vectors-{name}-outer/observer-receipt.json")
    assert observer["original_function_bodies_unchanged"]
    assert observer["data_memory_table_definitions_imports_unchanged"]
life = load("tiny-vectors-lifecycle/result.json")
assert life["passed"] and len(life["checks"]) == 9
assert len({item["wasm_sha256"] for item in life["build"]["artifacts"]}) == 3
assert len({item["did_sha256"] for item in life["build"]["artifacts"]}) == 1
maps = [load(f"tiny-vectors-lifecycle/{label}-source.json")
        for label in ["abi1", "abi2", "replacement"]]
assert maps[0].keys() == maps[1].keys() and maps[1] == maps[2]
assert [name for name in maps[0] if maps[0][name] != maps[1][name]] == [
    "ver1/crates/cdk-rsx-store/src/retained/dynamic.rs"]
print("PASS:185 IC packet hashes, canonical receipt records, observer proofs and actual ABI gate")
