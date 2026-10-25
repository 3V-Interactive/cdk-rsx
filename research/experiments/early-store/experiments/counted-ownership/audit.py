#!/usr/bin/env python3
"""Recheck archived native evidence without rebuilding or reexecuting workloads."""
import collections, gzip, hashlib, io, json, re, statistics, tarfile
from pathlib import Path

HERE = Path(__file__).resolve().parent


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    receipt = json.loads((HERE / "receipt.json").read_text())
    blob = (HERE / "evidence.tar.gz").read_bytes()
    assert sha(blob) == receipt["archive_sha256"]
    with tarfile.open(fileobj=io.BytesIO(blob), mode="r:gz") as archive:
        files = {member.name: archive.extractfile(member).read()
                 for member in archive.getmembers() if member.isfile()}
    assert set(files) == set(receipt["members"])
    for name, digest in receipt["members"].items():
        assert sha(files[name]) == digest, name
    for scope in ["native-pilot", "native-long"]:
        screen = json.loads(files[f"{scope}/receipt.json"])
        assert screen["passed"] and screen["source_unchanged_after_runs"]
        assert len(screen["runs"]) == 90
        assert screen["trials"] == 5
        for label, build in screen["builds"].items():
            assert sha(files[f"{scope}/{label}-probe"]) == build["binary_sha256"]
            assert sha(files[f"{scope}/{label}-source.json.gz"]) == build["source_sha256"]
            assert build["sources_unchanged"] and build["cache_wait_messages"] == 0
        for comparison in screen["comparisons"]:
            rows = [row for row in screen["runs"]
                    if (row["case"], row["multiplicity"]) == (comparison["case"], comparison["multiplicity"])]
            ratios, totals = [], []
            for trial in range(5):
                pair = {row["label"]: row for row in rows if row["trial"] == trial}
                for field in ["case", "multiplicity", "anchors", "updates", "head_bytes", "reclaim_units", "final_resources"]:
                    assert pair["baseline"][field] == pair["candidate"][field]
                assert pair["baseline"]["final_resources"] == 2
                expected_units = 8 if comparison["case"] == "existing" else 7
                assert pair["baseline"]["reclaim_units"] == expected_units
                for row in pair.values():
                    assert row["total_nanos"] == sum(phase["nanos"] for phase in row["phases"].values())
                ratios.append(pair["candidate"]["phases"]["updates"]["nanos"] / pair["baseline"]["phases"]["updates"]["nanos"])
                totals.append(pair["candidate"]["total_nanos"] / pair["baseline"]["total_nanos"])
            assert statistics.median(ratios) == comparison["update_median_paired_ratio"]
            assert statistics.median(totals) == comparison["complete_sequence_median_paired_ratio"]
    pilot, long = [json.loads(files[f"{scope}/receipt.json"]) for scope in ["native-pilot", "native-long"]]
    assert pilot["updates"] == 512 and long["updates"] == 8192
    for label in ["baseline", "candidate"]:
        assert pilot["builds"][label]["binary_sha256"] == long["builds"][label]["binary_sha256"]
    log = files["native-tests/count-store-collections.log"].decode()
    tests = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored", log)
    assert len(tests) == 125 and sum(int(row[0]) for row in tests) == 888
    assert all(int(row[1]) == 0 and int(row[2]) == 0 for row in tests)
    diagnostic = json.loads(files["rrt-deltas/receipt.json"])
    assert diagnostic["passed"] and diagnostic["baseline_sources_restored"] and diagnostic["instrumented_sources_unchanged"]
    original = json.loads(gzip.decompress(files["rrt-deltas/source-before.json.gz"]))
    instrumented = json.loads(gzip.decompress(files["rrt-deltas/source-instrumented.json.gz"]))
    assert {p for p in original if original[p] != instrumented[p]} == {
        "ver1/crates/cdk-rsx-store/src/retained.rs",
        *[f"rrt/research/experiments/owning-degree-probe/src/bin/{name}.rs"
          for name in ["workflows", "parallel", "reactor"]],
    }
    for run in diagnostic["runs"]:
        assert sha(files[f"rrt-deltas/{run['fixture']}"]) == run["binary_sha256"]
        hist = collections.Counter()
        for line in files[f"rrt-deltas/{run['fixture']}.tsv"].decode().splitlines():
            values = line.split("\t")
            if values[0] == "OWNERSHIP_DELTA":
                hist[int(values[1])] += 1
        assert {str(k): v for k, v in hist.items()} == run["signed_net_delta_histogram"]
        assert sum(n for k, n in hist.items() if abs(k) > 1) == run["entries_abs_gt_one"]
    print(json.dumps({"passed": True, "indexed_members": len(files), "native_processes": 180,
                      "native_test_results": 888, "RRT_diagnostic_processes": len(diagnostic["runs"])}, indent=2))


if __name__ == "__main__":
    main()
