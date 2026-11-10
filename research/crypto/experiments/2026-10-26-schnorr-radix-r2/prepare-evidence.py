#!/usr/bin/env python3
"""Compact R2 evidence publisher. Do not run until final run paths are approved.

Example (paths may be absolute or relative to --campaign):
  python3 prepare-evidence.py --output /repo/crypto/research/experiments/2026-10-26-schnorr-radix-r2 \
    --selected-prefix final
  # Or choose --selected-prefix unfused after the ablation, or explicit repeated
  # --final NAME=PATH arguments. screen2-* summaries are discovered automatically.

Only selected --final runs retain compressed complete results and selected raw
traces. Historical and --screen runs retain summaries/identity/oracle/closure
receipts. Original files are never changed. No build or server is invoked.
"""
from pathlib import Path
import argparse
import collections
import datetime
import gzip
import hashlib
import json
import re
import subprocess
import sys


def digest(data):
    return hashlib.sha256(data).hexdigest()


def named(value, campaign):
    label, separator, location = value.partition("=")
    if not separator or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]*", label):
        raise ValueError("Expected SAFE_LABEL=PATH: " + value)
    path = Path(location)
    return label, (path if path.is_absolute() else campaign / path).resolve()


class Packet:
    def __init__(self, output):
        self.root = output.resolve()
        self.root.mkdir(parents=True, exist_ok=False)
        self.files = []

    def write(self, name, data, encoding="generated", origin=None):
        path = self.root / name
        if not path.resolve().is_relative_to(self.root):
            raise ValueError("Unsafe packet path: " + name)
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("xb") as stream:
            stream.write(data)
        row = {"path": name, "bytes": len(data), "sha256": digest(data), "encoding": encoding}
        if origin is not None:
            row["origin"] = origin
        self.files.append(row)

    def copy(self, source, name, compress=False):
        data = source.read_bytes()
        origin = {"path": str(source), "bytes": len(data), "sha256": digest(data)}
        self.write(name, gzip.compress(data, compresslevel=9, mtime=0) if compress else data,
                   "gzip" if compress else "copy", origin)

    def json(self, name, value):
        self.write(name, (json.dumps(value, indent=2, sort_keys=True) + "\n").encode())


def read_json(path):
    return json.loads(path.read_bytes())


def selected_labels(result, run):
    """Select representative authoritative calls, never large profile captures."""
    rows, labels = result.get("rows", []), []
    if any("kind" in row for row in rows):
        for kind in ["base", "checkpoints"]:
            choices = [row for row in rows if row.get("kind") == kind]
            if choices:
                labels.extend(choices[-1][part]["label"] for part in ["query", "update"])
    else:
        for stage in ["current-control", "filter-only", "selected-best"]:
            choices = [row for row in rows if row.get("stage") == stage]
            if choices:
                row = choices[-1]
                if "queries" in row:
                    labels.append(row["queries"][0]["label"])
                labels.extend(row[part]["label"] for part in ["query", "update"] if part in row)
    offchain = run / "offchain-direct-update.json"
    if offchain.exists():
        labels.append(read_json(offchain)["update"]["label"])
    labels = list(dict.fromkeys(labels))
    if not labels or any("captured" in label for label in labels):
        raise ValueError("No safe representative raw call selection: " + str(run))
    return labels


def retain_run(packet, label, source, tier):
    summary = read_json(source / "summary.json")
    artifact = read_json(source / "artifact.json")
    assert summary["status"] == "PASS", source
    assert read_json(source / "session/shutdown.json")["exitCode"] == 0, source
    prefix = tier + "/" + label
    retained = ["summary.json", "artifact.json", "proof-oracle.json", "oracle.json"] if tier == "screens" else [
        "summary.json", "artifact.json", "host-receipt.json", "installation.json", "plan.json",
        "primer.json", "proof-oracle.json", "oracle.json", "offchain-direct-update.json"]
    for name in retained:
        if (source / name).exists():
            packet.copy(source / name, prefix + "/" + name)
    for name in ["receipt.json", "shutdown.json", "closed-binary-removal.json"]:
        packet.copy(source / "session" / name, prefix + "/session/" + name)
    assert (source / "proof-oracle.json").exists() or (source / "oracle.json").exists(), source
    corpus = source / "generated-corpus.json"
    record = {"name": label, "tier": tier, "source": str(source), "summary": prefix + "/summary.json",
              "population": summary["population"]["id"], "sourceCommit": artifact["factoryCommit"],
              "wasmSha256": artifact["wasmSha256"], "debugArtifacts": artifact["debugArtifacts"],
              "corpusSha256": digest(corpus.read_bytes()), "rawCalls": [], "profiles": []}
    if "corpusSha256" in summary:
        assert summary["corpusSha256"] == record["corpusSha256"], source
    if tier != "final":
        return record
    result = read_json(source / "results.json")
    assert result["status"] == "PASS", source
    packet.copy(source / "results.json", prefix + "/results.json.gz", True)
    packet.copy(corpus, prefix + "/generated-corpus.json.gz", True)
    for name in ["query-population.json", "profiles.json", "source-query.json", "source-update.json"]:
        if (source / name).exists():
            packet.copy(source / name, prefix + "/" + name + ".gz", True)
    if (source / "profiles.json").exists():
        record["profiles"] = [{"kind": row["kind"], "reconciled": row["profile"]["ledger"]["reconciled"],
                               "stackDetailsTruncated": row["profile"]["stackDetailsTruncated"],
                               "pageDetailsTruncated": row["profile"]["pageDetailsTruncated"],
                               "source": row.get("source", {"status": "unavailable"})}
                              for row in read_json(source / "profiles.json")]
    for path in sorted((source / "inspection").glob("*.json")):
        packet.copy(path, prefix + "/inspection/" + path.name)
    for call in selected_labels(result, source):
        record["rawCalls"].append(call)
        for name in ["trace.json.gz", "receipt.json", "cycles-before.json", "cycles-after.json"]:
            packet.copy(source / "traces" / call / name, prefix + "/traces/" + call + "/" + name)
        for direction in ["request", "response"]:
            name = call + "." + direction + ".wire"
            packet.copy(source / "wire" / name, prefix + "/wire/" + name)
    manifest_path = Path(artifact["manifestPath"])
    manifest_bytes = manifest_path.read_bytes()
    assert digest(manifest_bytes) == artifact["manifestSha256"]
    manifest = json.loads(manifest_bytes)
    packet.json(prefix + "/artifact-output-index.json", {
        "format": "canonical-manifest-excerpt-v1", "manifestSha256": digest(manifest_bytes),
        "sourceCommit": manifest["commit"], "wasmSha256": manifest["wasmSha256"],
        "sourceUnchangedDuringBuild": manifest["sourceUnchangedDuringBuild"], "outputs": manifest["outputs"],
        "scope": "Derived output hashes only; complete binaries, source/debug archives and catalog are excluded."})
    return record


VERIFY = r'''#!/usr/bin/env python3
from pathlib import Path
import gzip,hashlib,json
R=Path(__file__).resolve().parent
def sha(b):return hashlib.sha256(b).hexdigest()
def read(n):
 b=(R/n).read_bytes()
 return gzip.decompress(b) if n.endswith('.gz') else b
def load(n):return json.loads(read(n))
i=load('index.json')
for row in i['files']:
 p=(R/row['path']).resolve();assert p.is_relative_to(R)
 b=p.read_bytes();assert len(b)==row['bytes'] and sha(b)==row['sha256'],row['path']
 if row['encoding'] in ['copy','gzip']:
  original=gzip.decompress(b) if row['encoding']=='gzip' else b
  assert len(original)==row['origin']['bytes'] and sha(original)==row['origin']['sha256'],row['path']
for line in (R/'SHA256SUMS').read_text().splitlines():
 h,n=line.split('  ',1);assert sha((R/n).read_bytes())==h,n
for run in load('run-index.json'):
 s=load(run['summary']);assert s['status']=='PASS'
 root=str(Path(run['summary']).parent)
 assert load(root+'/session/shutdown.json')['exitCode']==0
 if run['tier']=='final':
  assert sha(read(root+'/generated-corpus.json.gz'))==run['corpusSha256']
  p=R/(root+'/profiles.json.gz')
  for row in load(root+'/profiles.json.gz') if p.exists() else []:
   l=row['profile']['ledger'];assert l['reconciled'] and int(l['unexplained_instructions'])==0
   assert not row['profile']['truncated'] and not row['profile']['pageDetailsTruncated']
   assert sum(int(l[k]) for k in ['static_instructions','dynamic_instructions','api_instructions','stable_api_instructions','heap_page_instructions','stable_page_instructions','other_known_instructions'])==int(l['raw_instructions'])
   assert int(l['raw_instructions'])+int(l['adjustment'])==int(l['reported_instructions'])
  p=R/(root+'/offchain-direct-update.json')
  if p.exists():
   o=load(root+'/offchain-direct-update.json');assert o['noPriorQuery'] and o['queryCalls']==o['queryExecutions']==0
   assert len(o['callHistory'])==2 and all(x['mode']=='update' for x in o['callHistory'])
   ref=o['packetEquivalence']['referenceLabel'];direct=o['update']['label']
   a=read(root+'/wire/'+direct+'.request.wire');b=read(root+'/wire/'+ref+'.request.wire')
   assert a==b and sha(a)==o['packetEquivalence']['requestSha256']
print('PASS:',len(i['files']),'indexed files; stored/original hashes, closures, retained charge ledgers and offchain packet identity verified. Stack completeness remains as recorded.')
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--campaign", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("--output", type=Path, required=True)
    selection = parser.add_mutually_exclusive_group(required=True)
    selection.add_argument("--final", action="append", metavar="NAME=PATH")
    selection.add_argument("--selected-prefix", choices=["final", "unfused"])
    parser.add_argument("--screen", action="append", default=[], metavar="NAME=PATH")
    parser.add_argument("--max-mib", type=float, default=6)
    options = parser.parse_args()
    campaign = options.campaign.resolve()
    histories = [(name, campaign / name) for population in ["distinct", "ten-shared", "ten-groups"]
                 for name in ["before-" + population, "first-" + population, "checkpoints-first-" + population]]
    finals = [(population, (campaign / (options.selected_prefix + "-" + population)).resolve())
              for population in ["distinct", "ten-shared", "ten-groups"]] if options.selected_prefix else [
                  named(value, campaign) for value in options.final]
    screens = [named(value, campaign) for value in options.screen]
    order_sources = [("order-before", (campaign / "before-ten-shared-scattered").resolve()),
                     ("order-final", (campaign / "final-ten-shared-scattered").resolve())]
    ordering_ready = all((path / "summary.json").exists() and (path / "session/shutdown.json").exists()
                         for _, path in order_sources)
    if ordering_ready:
        for name, path in order_sources:
            if all(existing != path for _, existing in screens):
                screens.append((name, path))
    selected_paths = {path for _, path in finals}
    # Preserve intermediate checkpoint comparisons and the unselected ablation
    # as compact summaries, without promoting their results to the final tier.
    for prefix in ["checkpoints-second", "final", "unfused"]:
        for population in ["distinct", "ten-shared", "ten-groups"]:
            path = (campaign / (prefix + "-" + population)).resolve()
            if path not in selected_paths and (path / "summary.json").exists():
                histories.append((prefix + "-" + population, path))
    seen_screens = {path for _, path in screens}
    for path in sorted(campaign.glob("screen2-*")):
        if path.is_dir() and (path / "summary.json").exists() and path.resolve() not in seen_screens:
            screens.append((path.name, path.resolve())); seen_screens.add(path.resolve())
    assert len({name for name, _ in finals}) == len(finals), "Duplicate final labels"
    for _, source in [*histories, *finals, *screens]:
        assert not options.output.resolve().is_relative_to(source), "Output must not mutate a run directory"
        assert (source / "summary.json").is_file(), source
    packet = Packet(options.output)
    runs = [retain_run(packet, name, source, "history") for name, source in histories]
    runs += [retain_run(packet, name, source, "screens") for name, source in screens]
    runs += [retain_run(packet, name, source, "final") for name, source in finals]
    for population in ["distinct", "ten-shared", "ten-groups"]:
        source = campaign / "host-corpora" / population / "generated-corpus.json"
        ordering_paths = {str(path) for _, path in order_sources} if ordering_ready else set()
        cohort_runs = [run for run in runs if run["population"] == population and run["source"] not in ordering_paths]
        assert all(run["corpusSha256"] == digest(source.read_bytes()) for run in cohort_runs), population
        packet.copy(source, "corpora/" + population + ".json.gz", True)
    if ordering_ready:
        source = campaign / "host-corpora/ten-shared-scattered/generated-corpus.json"
        scattered = read_json(source)["populations"][0]["records"]
        contiguous = read_json(campaign / "host-corpora/ten-shared/generated-corpus.json")["populations"][0]["records"]
        canonical = lambda row: json.dumps(row, sort_keys=True, separators=(",", ":"))
        assert collections.Counter(map(canonical, scattered[:100])) == collections.Counter(map(canonical, contiguous[:100]))
        assert scattered[100:] == contiguous[100:]
        counts = collections.Counter(row["publicX"] for row in scattered[:100])
        key = next(key for key, count in counts.items() if count == 10)
        positions = [i for i, row in enumerate(scattered[:100]) if row["publicX"] == key]
        assert positions == list(range(0, 100, 10))
        ordered_runs = [run for run in runs if run["source"] in {str(path) for _, path in order_sources}]
        assert len(ordered_runs) == 2 and all(run["corpusSha256"] == digest(source.read_bytes()) for run in ordered_runs)
        packet.copy(source, "corpora/ten-shared-scattered.json.gz", True)
        packet.json("ordering-qualification.json", {"status": "PASS", "sameAcceptedRecordMultiset": True,
                    "sameFiveExtraRecords": True, "repeatedKeyIndices": positions,
                    "corpusSha256": digest(source.read_bytes()), "runs": [run["summary"] for run in ordered_runs]})
    for source in sorted((campaign / "reviews").glob("*")):
        if source.is_file():
            packet.copy(source, "reviews/" + source.name)
    logdir = campaign / "integration/crypto/tmp/radix-r2"
    for source in sorted(logdir.glob("*.log")):
        packet.copy(source, "validation/" + source.name + ".gz", True)
    for name in ["host-final.log", "vendor-selected-lazy.log", "vendor-selected-intern.log", "native-vendor-selected.Cargo.lock"]:
        source = campaign / name
        if source.exists():
            packet.copy(source, "validation/" + name + ".gz", True)
    for source in sorted(campaign.glob("simd-candidate-*.commit.txt")):
        packet.copy(source, "notes/" + source.name)
    packet.copy(Path(__file__).resolve(), "prepare-evidence.py")
    packet.json("run-index.json", runs)
    lines = ["# Schnorr radix R2 evidence", "", "Compact frozen evidence for the repeated-key and checkpoint campaign. "
             "No original run file is changed. This packet is a selected evidence archive, not a complete build-artifact archive.", "",
             "Before/first/checkpoint-first summaries preserve all three exact signer contracts. Final selected runs retain "
             "compressed complete results, corpus/oracle/parameter/session receipts and representative complete raw calls. "
             "Explicit --screen runs retain summaries and pins, without copying all screen results or traces.", "",
             "| Run | Population | Source | Wasm SHA256 |", "| --- | --- | --- | --- |"]
    for run in runs:
        lines.append(f"| [{run['tier']}/{run['name']}]({run['summary']}) | {run['population']} | "
                     f"`{run['sourceCommit']}` | `{run['wasmSha256']}` |")
    lines += ["", "All records and coordinate hints arrive fresh in each measured call. Before/after corpus hashes must match "
              "exactly. The independent oracle retains all 201 original weighted terms. Original absolute paths inside "
              "JSON remain provenance; local retained paths are listed in [run-index.json](run-index.json).", "",
              "Whole/body/page/filter/proof views overlap and are never subtracted. Host timings are local diagnostics. "
              "Retained profile charge ledgers and page completeness are checked separately from bounded physical stack "
              "capture: partial stacks remain partial. Nondebug artifacts do not gain source attribution through packaging. "
              "Reviews apply to their own recorded source identities and scope; this is not a formal cryptographic audit.", "",
              "Large raw profile traces, binaries, computation catalogs and source/debug archives are intentionally excluded. "
              "Artifact output hash excerpts identify omitted outputs. This does not recreate a full artifact bundle.", "",
              "Verify from this directory, without the original RAM workspace:", "", "```sh", "python3 verify.py",
              "sha256sum -c SHA256SUMS", "```", "",
              "[index.json](index.json) lists exact stored bytes/hashes and original-source hashes for every copied/gzipped "
              "file. SHA256SUMS also covers the index. These checksum lists are not signatures."]
    packet.write("README.md", ("\n".join(lines) + "\n").encode())
    packet.write("verify.py", VERIFY.encode())
    index = {"format": "schnorr-radix-r2-evidence-v1", "created": datetime.datetime.now(datetime.timezone.utc).isoformat(),
             "campaign": str(campaign), "scope": "Complete selected results and compact historical/screen summaries; no binaries/catalog/raw profile captures.",
             "files": sorted(packet.files, key=lambda row: row["path"])}
    data = (json.dumps(index, indent=2, sort_keys=True) + "\n").encode()
    (packet.root / "index.json").write_bytes(data)
    hashes = [*packet.files, {"path": "index.json", "sha256": digest(data)}]
    (packet.root / "SHA256SUMS").write_text("".join(row["sha256"] + "  " + row["path"] + "\n"
                                                  for row in sorted(hashes, key=lambda row: row["path"])))
    size = sum(path.stat().st_size for path in packet.root.rglob("*") if path.is_file())
    assert size <= options.max_mib * 1048576, f"Packet exceeds {options.max_mib}MiB: {size}B; inspect before publishing"
    subprocess.run([sys.executable, str(packet.root / "verify.py")], check=True)
    subprocess.run(["sha256sum", "--check", "--quiet", "SHA256SUMS"], cwd=packet.root, check=True)
    print(json.dumps({"packet": str(packet.root), "files": len(packet.files) + 2, "bytes": size, "MiB": size / 1048576}))


if __name__ == "__main__":
    main()
