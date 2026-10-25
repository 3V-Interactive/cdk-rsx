#!/usr/bin/env python3
"""Recheck the compact rejected counted IC pair; no build or execution."""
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
    assert files.keys() == receipt["members"].keys()
    for name, digest in receipt["members"].items():
        assert sha(files[name]) == digest, name
    comparison = json.loads(files["build/comparison.json"])
    docs = {label: json.loads(files["raw/" + label + ".json"])
            for label in ["control_ordinary", "control_observer", "candidate_ordinary", "candidate_observer"]}
    for mode in ["ordinary", "observer"]:
        assert docs["control_" + mode]["manifest"]["configuration"] == docs["candidate_" + mode]["manifest"]["configuration"]
    for label, doc in docs.items():
        run = doc["runs"][0]
        assert doc["manifest"]["pocketIcSha256"] == "69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792"
        assert all(run[key] == value for key, value in comparison["exact_work"].items()), label
        for row in run["perCanister"]:
            assert row["pending"] == row["eventWaits"] == row["rejected"] == "0"
            assert row["workflow"]["failedExecutions"] == row["workflow"]["failed"] == "0"
            assert row["metrics"]["callFailures"] == "0"
            assert all(row["transport"][key] == "0" for key in ["completions", "incoming", "activeCalls", "outgoing"])
            assert all(row["scheduler"][key] == "0" for key in ["permits", "callbackUnits", "ready", "immediateArmed"])
        assert sha(files["raw/" + label + ".json"]) == comparison[label]["sha256"]
        if "observer" in label:
            observed = run["messageInstructions"]
            entries = {e["label"]: int(e["count"]) for e in observed["entries"]}
            assert sum(int(e["instructions"]) for e in observed["entries"]) == int(observed["total"])
            assert sum(entries.values()) == int(observed["calls"])
            assert entries["cdk_reply_or_reject"] == entries["canister_update reactor_receive"] + entries["canister_update reactor_turn"]
            assert entries["timer_scope_reply_or_reject"] == entries["canister_update <cdk-rsx internal> timer_executor"]
            assert all(n == 0 for key, n in entries.items() if "cleanup" in key)
    for model in ["control", "candidate"]:
        a, b = (docs[model + "_" + mode]["runs"][0] for mode in ["ordinary", "observer"])
        assert all(a[key] == b[key] for key in ["rounds", "simulatedMillis", "physicalCalls", "latencyMillis"])
    build = json.loads(files["build/process-receipt.json"])
    assert build["returncode"] == 0 and build["changed_files"] == [] and build["guarded_inputs"] == 567
    frozen = json.loads(files["build/frozen-inputs.json"])["inputs"]
    texts = json.loads(gzip.decompress(files["build/source-before.json.gz"]))
    assert len(frozen) == len(texts) == 567
    assert all(sha(texts[p].encode()) == digest for p, digest in frozen.items())
    old = int(comparison["control_observer"]["instructions"])
    new = int(comparison["candidate_observer"]["instructions"])
    assert (old, new) == (100180282363, 100369338971)
    assert 100 * (new / old - 1) == comparison["instruction_change_percent"]
    for ref in receipt["artifacts_not_duplicated"]:
        assert sha(Path(ref["path"]).read_bytes()) == ref["sha256"], ref["path"]
    print(json.dumps({"passed": True, "members": len(files), "sources": 567,
                      "four_raw_runs_exact_work": True, "instruction_change_percent": comparison["instruction_change_percent"],
                      "selection": receipt["selection"]}, indent=2))


if __name__ == "__main__":
    main()
