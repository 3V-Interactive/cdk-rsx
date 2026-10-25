"""Pin the unchanged native harness and join its accepted production output.

Run `before`, execute the release diagnostic, then run `after`. This script
does not build, alter production, or infer IC costs from native counters.
"""
from pathlib import Path
import csv
import hashlib
import json
import shutil
import sys

HERE = Path(__file__).resolve().parent
DIAGNOSTICS = HERE.parent
ROOT = HERE.parents[4]
INPUTS = json.loads((DIAGNOSTICS / "final-source-before.json").read_text())


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def sources():
    return {name: digest(ROOT / name) for name in INPUTS}


def read_rows(path):
    with path.open() as source:
        rows = list(csv.DictReader(source))
    assert len(rows) == 40
    result = {(r["storage"], r["case"]): r for r in rows}
    assert len(result) == 40
    return result


if sys.argv[1] == "before":
    observed = sources()
    write_json(HERE / "source-before.json", observed)
    for name in observed:
        target = HERE / "compiled-source" / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / name, target)
    print(f"Pinned {len(observed)} native compilation inputs")
elif sys.argv[1] == "after":
    observed = sources()
    write_json(HERE / "source-after.json", observed)
    assert observed == json.loads((HERE / "source-before.json").read_text())
    for name, sha in observed.items():
        assert digest(HERE / "compiled-source" / name) == sha
    for name, sha in json.loads((DIAGNOSTICS / "harness-source.json").read_text())["sha256"].items():
        assert observed[name] == sha, f"Changed matched harness: {name}"

    cohorts = {
        "baseline": read_rows(DIAGNOSTICS / "access-baseline.csv"),
        "post_active": read_rows(DIAGNOSTICS / "access-final.csv"),
        "accepted": read_rows(HERE / "access.csv"),
    }
    keys = list(cohorts["baseline"])
    assert all(set(rows) == set(keys) for rows in cohorts.values())
    aggregate = ["reads", "read_bytes", "writes", "write_bytes", "growths", "grown_bytes"]
    scalar = ["allocations", "allocated_bytes", "deallocations", "reallocations",
              "reallocated_bytes", "allocated_blocks_delta", "allocated_bytes_delta",
              "allocated_bytes_before", "allocated_bytes_after"]
    joined = []
    for key in keys:
        first = cohorts["baseline"][key]
        result = {name: first[name] for name in ["storage", "case", "operations", "checksum"]}
        for label, rows in cohorts.items():
            row = rows[key]
            assert row["operations"] == first["operations"]
            assert row["checksum"] == first["checksum"]
            for metric in aggregate:
                result[label + "_" + metric] = int(row["retained_" + metric]) + int(row["stable_" + metric])
            for metric in scalar:
                result[label + "_" + metric] = int(row[metric])
        joined.append(result)
    with (HERE / "comparison.csv").open("w") as target:
        writer = csv.DictWriter(target, fieldnames=list(joined[0]))
        writer.writeheader()
        writer.writerows(joined)

    experiment = ROOT / "research/experiments/sequence-affinity-bounded/source"
    bridge = {}
    for name, sha in observed.items():
        if ("/cdk-rsx-store/src/" in name or "/cdk-rsx-store-derive/src/" in name):
            expected = digest(experiment / name)
            assert expected == sha, f"Accepted source differs from bounded experiment: {name}"
            bridge[name] = sha
    write_json(HERE / "bounded-source-equivalence.json", {
        "note": "All Store and derive Rust source files compiled by the native diagnostic are byte-identical to the bounded experiment.",
        "sha256": bridge,
    })
    artifacts = ["access.csv", "access-trace", "comparison.csv", "source-before.json",
                 "source-after.json", "bounded-source-equivalence.json", "rustc-version.txt", "capture.py"]
    write_json(HERE / "manifest.json", {
        "kind": "Accepted bounded-affinity native diagnostic; no IC costs or observed mappings",
        "verified_rows": 40,
        "compiled_source_files_unchanged": len(observed),
        "matched_harness_and_release_profile": True,
        "sha256": {name: digest(HERE / name) for name in artifacts},
        "prior_cohorts": {
            "../access-baseline.csv": digest(DIAGNOSTICS / "access-baseline.csv"),
            "../access-final.csv": digest(DIAGNOSTICS / "access-final.csv"),
        },
    })
    print(f"PASS: {len(joined)} matching native rows; {len(observed)} inputs unchanged; {len(bridge)} experiment source files identical")
else:
    raise SystemExit("usage: capture.py before|after")
