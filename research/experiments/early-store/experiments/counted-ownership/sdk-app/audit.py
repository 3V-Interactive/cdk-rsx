#!/usr/bin/env python3
"""Verify counted SDK archived hashes and exact outcomes/counters without execution."""
import gzip, hashlib, io, json, tarfile
from pathlib import Path

HERE = Path(__file__).resolve().parent


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    receipt = json.loads((HERE / "receipt.json").read_text())
    blob = (HERE / "evidence.tar.gz").read_bytes()
    assert sha(blob) == receipt["archive_sha256"]
    with tarfile.open(fileobj=io.BytesIO(blob), mode="r:gz") as archive:
        files = {m.name: archive.extractfile(m).read() for m in archive.getmembers() if m.isfile()}
    assert set(files) == set(receipt["members"])
    for name, digest in receipt["members"].items():
        assert sha(files[name]) == digest, name
    source = json.loads(files["candidate/source-before.json"])
    assert source == json.loads(files["candidate/source-after-build.json"]) == json.loads(files["candidate/source-after-run.json"])
    texts = json.loads(gzip.decompress(files["candidate/source.json.gz"]))
    assert set(source) == set(texts)
    assert all(sha(text.encode()) == source[path] for path, text in texts.items())
    original = json.loads(files["control/results.json"])
    candidate = json.loads(files["candidate/results.json"])
    comparison = json.loads(files["candidate/comparison.json"])
    assert original["status"] == candidate["status"] == "passed"
    assert original["sizes"] == candidate["sizes"] == [100, 100000]
    assert original["trials"] == candidate["trials"] == 3
    cohorts = lambda raw: {(c["control"], c["size"]): c for c in raw["cohorts"]}
    before, after = cohorts(original), cohorts(candidate)
    assert before.keys() == after.keys() and len(before) == 8
    intervals = calls = 0
    for key, next_cohort in after.items():
        previous = before[key]
        for field in ["target", "memory64", "persistent", "population_counts", "distributed_trace_seed", "memory", "empty_memory"]:
            assert previous[field] == next_cohort[field], (key, field)
        samples = lambda cohort: {(s["case"], s["trial"]): s for s in cohort["samples"]}
        old, new = samples(previous), samples(next_cohort)
        assert old.keys() == new.keys()
        for sample_key, next_sample in new.items():
            prior = old[sample_key]
            for field in ["actions", "outcomes", "inspection_before", "inspection_after", "setup_actions", "operations", "memory_before", "memory_after", "whole_instructions"]:
                assert prior[field] == next_sample[field], (key, sample_key, field)
            a, b = next_sample["observer_before"], next_sample["observer_after"]
            assert b[0] - a[0] == next_sample["whole_instructions"] > 0
            assert b[1] - a[1] == next_sample["operations"]
            assert b[4] - a[4] == 1
            assert b[3] - a[3] == b[5] == next_sample["noop_instructions"] > 0
            intervals += 1
            calls += next_sample["operations"]
    assert (intervals, calls) == (288, 2568)
    assert comparison["rows"] == 96 and comparison["reported_memory_identical"]
    assert all(row["delta_instructions"] == 0 for row in comparison["rows_data"])
    for backend in ["retained", "stable", "heap"]:
        label = "rsx-" + backend
        prefix = "candidate/canonical/" + label + "/"
        markers = files[prefix + label + ".SHA256SUMS"].decode().splitlines()
        assert len(markers) == 6
        for marker in markers:
            digest, name = marker.split("  ")
            assert sha(files[prefix + name]) == digest
        assert files[prefix + label + ".did"] == files["candidate/stages/" + label + "/native-success.did"]
        observed = json.loads(files["candidate/inputs/" + label + ".instructions.json"])
        assert observed["original_function_bodies_unchanged"] and observed["import_data_memory_table_custom_sections_unchanged"]
        assert observed["input_sha256"] == sha(files["candidate/inputs/" + label + ".original.wasm"])
        assert observed["output_sha256"] == sha(files["candidate/inputs/" + label + ".wasm"])
    print(json.dumps({"passed": True, "members": len(files), "sources": len(source), "rows": 96,
                      "intervals": intervals, "calls": calls, "instruction_deltas": "all exact zero"}, indent=2))


if __name__ == "__main__":
    main()
