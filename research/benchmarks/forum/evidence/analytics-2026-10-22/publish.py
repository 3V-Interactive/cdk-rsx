"""Publish the two completed forum runs without PocketIC binaries or local caches.

Usage: python3 publish.py --input /path/to/forum-analytics-20261022
The input is measured data, never an imported implementation dependency.
"""
import argparse
import base64
import csv
import gzip
import hashlib
import io
import json
import tarfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPORT = HERE.parent.parent / "analytics-2026-10-22.md"
sha = lambda data: hashlib.sha256(data).hexdigest()


def put(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def json_put(path, value):
    put(path, (json.dumps(value, indent=2) + "\n").encode())


def gz_put(path, data):
    put(path, gzip.compress(data, mtime=0))


def archive_run(source, destination):
    paths = list((source / "traces").rglob("*.json")) + list((source / "traces").rglob("*.json.gz"))
    paths += list((source / "inspection").glob("*.json"))
    paths += [source / name for name in ["population.json", "accuracy.json", "receipt.json", "session/receipt.json", "session/shutdown.json"]]
    stream = io.BytesIO()
    with tarfile.open(fileobj=stream, mode="w") as archive:
        for path in sorted(paths):
            data = path.read_bytes()
            info = tarfile.TarInfo(path.relative_to(source).as_posix())
            info.size, info.mtime, info.mode = len(data), 0, 0o644
            archive.addfile(info, io.BytesIO(data))
    gz_put(destination, stream.getvalue())


def seal():
    records = []
    for path in sorted(HERE.rglob("*")):
        if path.is_file() and path not in {HERE / "FILES.json", HERE / "verification.json"} and "__pycache__" not in path.parts:
            data = path.read_bytes()
            records.append({"path": path.relative_to(HERE).as_posix(), "bytes": len(data), "sha256": sha(data)})
    data = REPORT.read_bytes()
    json_put(HERE / "FILES.json", {"format": "forum-analytics-portable-v1", "files": records,
        "report": {"path": "../../analytics-2026-10-22.md", "bytes": len(data), "sha256": sha(data)}})


def publish(source):
    artifacts = source / "artifacts-06"
    manifest = json.loads((artifacts / "forum-analytics-bench.manifest.json").read_bytes())
    assert manifest["sourceUnchangedDuringBuild"]
    for original, name in [("manifest.json", "manifest.json.gz"), ("wasm", "prepared.wasm.gz")]:
        gz_put(HERE / "artifacts" / name, (artifacts / f"forum-analytics-bench.{original}").read_bytes())
    for original, name in [("source-archive.json.gz", "source-archive.json.gz"), ("wire.json", "wire.json"),
        ("memory.json", "memory.json"), ("build.json", "build.json"), ("toolchain.txt", "toolchain.txt")]:
        put(HERE / "artifacts" / name, (artifacts / f"forum-analytics-bench.{original}").read_bytes())
    runs = {}
    for fixture, directory in [("small", "results-small-06"), ("large", "results-large-02")]:
        run = source / directory
        result = json.loads((run / "results.json").read_bytes())
        assert result["status"] == "PASS" and result["artifact"]["wasmSha256"] == manifest["wasmSha256"]
        runs[fixture] = result
        gz_put(HERE / fixture / "results.json.gz", (run / "results.json").read_bytes())
        put(HERE / fixture / "accuracy.json", (run / "accuracy.json").read_bytes())
        archive_run(run, HERE / fixture / "raw-traces.tar.gz")
    host_sources = []
    for logical, record in runs["large"]["host"].items():
        path = Path(record["path"])
        assert path.name != "game_of_compute_and_memory.md"
        data = path.read_bytes()
        assert sha(data) == record["sha256"] and len(data) == record["bytes"]
        host_sources.append({"logical": logical, **record, "contents_base64": base64.b64encode(data).decode()})
    package = runs["large"]["session"]["picPackage"]
    data = Path(package["path"]).read_bytes()
    assert sha(data) == package["sha256"]
    host_sources.append({"logical": "@dfinity/pic/package.json", "path": package["path"], "bytes": len(data), "sha256": sha(data), "contents_base64": base64.b64encode(data).decode()})
    gz_put(HERE / "host-sources.json.gz", (json.dumps(host_sources) + "\n").encode())
    catalog = source / "results-large-02/session/computation-catalog.json"
    gz_put(HERE / "server-catalog.json.gz", catalog.read_bytes())
    native = (source / "native-04.log").read_bytes()
    assert b"36 passed; 0 failed" in native
    gz_put(HERE / "native/output.log.gz", native)
    json_put(HERE / "native/receipt.json", {"status": "PASS", "tests": 36, "docTests": 0,
        "logSha256": sha(native), "compiler": manifest["compiler"], "sourceArchiveSha256": sha((HERE / "artifacts/source-archive.json.gz").read_bytes()),
        "scope": "Pinned rustfmt of the three admission-fix files, then locked offline native tests. Includes 16,384-ID Wire round trip and oversized selection rejection; actual IC qualification is separate."})
    columns = ["fixture", "scenario", "samples", "calls", "calls_per_sample", "instructions_mean", "instructions_min", "instructions_max", "page_fees_mean", "heap_access_regions_mean", "heap_dirty_regions_mean", "replicated_instructions", "query_instructions", "profile"]
    with (HERE / "measurements.csv").open("w", newline="") as handle:
        writer = csv.writer(handle); writer.writerow(columns)
        for fixture, result in runs.items():
            for row in result["rows"]:
                writer.writerow([fixture, row["label"], row["samples"], row["calls"], ";".join(map(str, row["callsPerSample"])),
                    row["instructions"]["mean"], row["instructions"]["min"], row["instructions"]["max"], row["heapPageFees"]["mean"], row["heapAccessRegions"]["mean"],
                    row["heapDirtyRegions"]["mean"] if row["heapDirtyRegions"] else "", row["groups"]["replicated"]["instructions"], row["groups"]["query"]["instructions"], bool(row.get("profiles"))])
    large = runs["large"]
    json_put(HERE / "summary.json", {"status": "PASS", "artifact": large["artifact"], "serverSha256": large["session"]["binarySha256"],
        "nativeTests": 36, "fixtures": {key: {"config": r["config"], "rows": len(r["rows"]), "calls": sum(row["calls"] for row in r["rows"]), "lifecycle": r["lifecycle"]} for key, r in runs.items()},
        "scope": "27 ordinary rows with 16 samples each, plus three separate one-call bounded profiles per fixture. No matched comparison to archival four-way controls."})
    write_report(large, runs["small"], manifest)
    seal()


def write_report(r, small, manifest):
    a = r["accuracy"]
    lines = ["# Forum analytics baseline — 2026-10-22", "",
        "The tracked [forum application](../../../bench/forum-analytics/README.md) passed native checks and actual wasm64 measurements with 10,000 users, 64 categories, 10,000 topics, 100,000 posts and 300,000 exact likes. The smaller fixture also passed. This is a new workload with added analytics; the archived four-way forum controls do not implement the same features.", "",
        "The application preserves exact accounts, discussion, like/unlike membership, read positions, watches, moderation, pagination and three exact maintenance operations. Owner-private telemetry and discovery share one physical Minima Arena. Root composition and KEEP reopen that saved Arena; there is no SDK change or historical schema adapter.", "",
        "Thirteen Minima families run here: HLL, ExaLogLog, Count-Min, DDSketch, SetSketch, QSketch, OmniSketch, Blocked Bloom, Frozen Binary Fuse, Frozen Ribbon, Memento, Frozen Prefix Sums and Rateless reconciliation. The PIC workload observes 11 accepted event kinds; the source contract defines 18, with additional behavior exercised by the 36 native tests. This does not qualify the unused Minima families or every endpoint on IC.", "",
        "Every ordinary row below has one preceding warmup and 16 fresh complete physical samples. Instructions include Wire handling, replies, cleanup and page fees. Fees are already included in totals. Query, replicated and inspection groups remain separate in the [results](evidence/analytics-2026-10-22/large/results.json.gz) and [CSV](evidence/analytics-2026-10-22/measurements.csv). Public analytics/category queries use fresh callers to avoid query-cache hits; authenticated dashboard users and exact audit windows are distinct. Missing query dirty-page coverage and separate stable-fee exports remain null.", "",
        "| Scenario | Samples | Calls / sample | Complete instructions / sample, mean | Heap page fees, mean |",
        "| --- | ---: | ---: | ---: | ---: |"]
    for row in r["rows"]:
        if row.get("profiles"): continue
        calls = sorted(set(row["callsPerSample"]))
        lines.append(f'| {row["label"]} | {row["samples"]} | {"/".join(map(str, calls))} | {row["instructions"]["mean"]} | {row["heapPageFees"]["mean"]} |')
    lines += ["", "The discussion interaction contains a topic read, an explicit view, a like change and a reply. Exact audit slices cover 4,096 posts; topic reconciliation covers 128 topics and author rollup covers 256 users. These are bounded slices rather than a scan of all 100,000 posts. The small fixture uses 2,000-post audit slices.", "",
        "The analytics dashboard combines both distinct-user estimates, popular candidates, five revision quantiles and weighted revision bytes, cohort overlap and four dimension queries. `refresh-analytics-report` also publishes its event snapshot/digest. Sparse source and target archives each contain 4,096 posts, overlap in 4,080 IDs and have exactly 32 signed differences. Reconciliation includes session construction, bounded steps, exact difference verification/read and retirement. Archive refresh includes drop, seal, Fuse/Ribbon/prefix builds and a 256-row Memento import across six calls; that final range index remains partial until the KEEP continuation.", "",
        "The accuracy checkpoint contains 421,010 immutable accepted events and 100,051 revisions, totaling 52,322,661 revision bytes. Exact host checks independently cover seeded records and likes, content/summary checksums, accepted-event counts/checksum, selected Count-Min frequencies, cohorts, dimensions, archive membership/ranges/fingerprints and decoded differences. A separate Python replay and raw trace audit are retained under [independent reviews](evidence/analytics-2026-10-22/independent-reviews/). Statistical errors below describe this fixed dataset; nominal formulas and fixture guards are not guarantees for arbitrary data.", "",
        "| Estimate | Exact | Estimated | Observed relative error |", "| --- | ---: | ---: | ---: |"]
    for label, row in [("HLL readers", a["overview"]["readers"]), ("ExaLogLog interacting users", a["overview"]["interactors"]), ("QSketch revision bytes", a["revisions"]["weightedBytes"]),
        ("SetSketch left audience", a["cohorts"]["left"]), ("SetSketch right audience", a["cohorts"]["right"]), ("SetSketch union", a["cohorts"]["union"]), ("SetSketch intersection", a["cohorts"]["intersection"])]:
        lines.append(f'| {label} | {row["exact"]} | {row["estimate"]:.6f} | {row["relativeError"] * 100:+.6f}% |')
    lines += ["", "DDSketch uses 1% relative accuracy over positive revision lengths 1–4,096 bytes. The exact/estimated byte pairs for probabilities 0, 0.5, 0.9, 0.99 and 1 are 519/518.094855, 523/518.094855, 523/518.094855, 523/518.094855 and 725/727.904368. The largest observed absolute relative error is 0.937886%. QSketch weights are immutable unique revision identities, not current post lengths.", "",
        "Count-Min uses four rows of width 2,048 and only 128 nomination candidates. It never underestimated the checked keys, but its frequency estimates are coarse for 100,000 posts: 16 sampled posts with exact frequency four estimate 152–196. Among nominated posts, post 11 estimates 238 versus exact 70, while post 1 estimates 224 versus exact 72. The order can be wrong and candidates are nonexhaustive; this is not an exact global ranking. The complete configuration, seeds, evictions and observed excesses are in [accuracy.json](evidence/analytics-2026-10-22/large/accuracy.json).", "",
        "OmniSketch uses three attributes, three rows, width 32 and 128 samples. The unconstrained count is exact at 421,010. A rare category-1/view conjunction estimates **0 for an exact 69** (−100%); the post-creation/author-bucket-0 conjunction estimates 5,157.84375 for exact 6,252 (−17.500900%). Rare sampled conjunctions can disappear. No narrow relative-error assertion hides that result. Archive checks report zero false-positive candidates in 38 exact membership probes; this small observed count is not a false-positive-rate guarantee. Every filter positive is verified against exact state.", "",
        "| Capacity checkpoint | Wasm heap bytes | Stable bytes |", "| --- | ---: | ---: |"]
    for name, key in [("Installed", "installed"), ("Populated", "populated"), ("Before lifecycle", "beforeLifecycle"), ("After lifecycle", "afterLifecycle")]:
        metrics = r[key]["status"]["memory_metrics"]
        lines.append(f'| {name} | {metrics["wasm_memory_size"]} | {metrics["stable_memory_size"]} |')
    lines += ["", "These are IC capacity/accounting bytes, not live allocation or host RSS. Populated heap is 100.375 MiB; stable capacity rises from 1.6875 MiB after population to 3.3125 MiB with archives and reconciliation. Prepared Wasm is 1,209,460 bytes; its IC binary accounting is 265,104 bytes. Population used 841 bounded committed seed calls; the five sampled seed-call costs are retained without extrapolating a setup instruction total. Host wall latency includes oracle verification and sorting, so it is not a guest-only or network-only latency measure.", "",
        "Both fixtures pass actual reply and like traps that first change the ordinary forum and derived analytics, then roll the whole IC execution back. Populated same-code KEEP preserves exact records, sketch summaries, completed archives and the target Memento index with 256/4,096 rows imported; 15 bounded calls complete that index after KEEP. A fresh post/analytics event succeeds afterward. An in-progress Rateless session is **not** part of the KEEP fixture; reconciliation sessions finish before upgrade. Native physical reopen, admission/rejection and other source-level checks establish separate properties.", "",
        "Three separate diagnostic captures read one post, audit 32 posts and probe one post hint. All cost/page ledgers reconcile with zero unexplained instructions. Their bounded physical origin dictionaries are partial, so they do not establish complete stack/source attribution. They are not substituted for the 16-sample rows.", "",
        f'Final prepared Wasm SHA-256: `{manifest["wasmSha256"]}`. Qualified PocketIC SHA-256: `{r["session"]["binarySha256"]}`. The build records parent commit `{manifest["commit"]}` plus exact dirty/new application and SDK input bytes; commit identity alone does not describe this new app. The canonical manifest and 473-file exact source archive are portable [artifact evidence](evidence/analytics-2026-10-22/artifacts/). Node `{r["session"]["node"]}` and pic-js `0.16.1` are pinned in the host/server receipts. No server executable or build cache is included.', "",
        "Run `python3 research/benchmarks/forum/evidence/analytics-2026-10-22/verify.py` from any directory to verify portable checksums, source contents, prepared artifact/module pins, all complete row totals/fees/cycles and profile ledgers. The [publisher](evidence/analytics-2026-10-22/publish.py) copies explicit completed input runs; it is not needed by the application harness. [Small evidence](evidence/analytics-2026-10-22/small/results.json.gz), [large evidence](evidence/analytics-2026-10-22/large/results.json.gz), [native receipt](evidence/analytics-2026-10-22/native/receipt.json), and [packet manifest](evidence/analytics-2026-10-22/FILES.json) retain the checks and limits.", "",
        "Earlier failed host assertions, partial traces and the insufficient selected-inventory request allowance remain in the ignored experiment area; their causes and final correction are recorded in the [experiment notes](../../experiments/2026-10-22-forum-analytics/README.md). Their old-artifact numbers are not relabeled as this final baseline. No SDK or RRT optimization is claimed.", ""]
    put(REPORT, "\n".join(lines).encode())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input", type=Path)
    parser.add_argument("--seal", action="store_true", help="refresh packet hashes after final independent review files land")
    args = parser.parse_args()
    if args.seal:
        seal()
    else:
        parser.error("--input is required") if args.input is None else publish(args.input.resolve())
