#!/usr/bin/env python3
"""Offline publisher for already-frozen evidence; never build or measure.

Run from the original checkout after the named authors have frozen their files.
The verifier does not need the original checkout or this publisher.
"""
import argparse
import gzip
import hashlib
import importlib.util
import io
import json
import lzma
import re
import tarfile
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
RESULTS = ROOT / "playground/rust-page-control-20261021/results"
SPEC = importlib.util.spec_from_file_location("page_evidence_verify", HERE.parent / "verify.py")
VERIFY = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(VERIFY)
LIMITS = [
    "Only retained packet members are portable evidence; hash-only objects are not retained bytes.",
    "Trace JSON is retained as exact decoded bytes. Original trace gzip wrappers are hash-only; their hashes/sizes were checked against receipts at publication.",
    "Compiler/server binaries, target directories, caches, full SDK trees and full debug/stdlib archives are excluded. Exact identities remain in receipts/manifests.",
    "Successful selected endpoint series, diagnostic profiles, expected invalid-input rejections, superseded support runs and rejected cache/trap exposures have distinct statuses.",
    "Offline checks establish internal integrity and recorded provenance, not an independent rebuild or a rerun, nor complete source equivalence of the PocketIC binary.",
]


def digest(data):
    return hashlib.sha256(data).hexdigest()


def jread(path):
    return json.loads(path.read_bytes())


def presentation_note(source, target, area, member):
    original = source.read_bytes()
    remaps = []
    def remap(match):
        label, destination = match.groups()
        destination = destination.strip()
        if re.match(r"(?:https?://|mailto:|#|data:)", destination):
            return match.group(0)
        remaps.append({"original": destination, "presentation": area + ".manifest.json"})
        return f"[{label}]({area}.manifest.json)"
    rendered = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", remap, original.decode("utf-8"))
    intro = (f"Publication navigation: [file manifest]({area}.manifest.json), "
             f"[evidence packet]({area}.tar.xz), [offline verifier](../verify.py). "
             f"The exact original note is packet member `{member}`. This presentation copy remaps "
             "local Markdown links to the manifest; its commands and paths retain original provenance. "
             "See [publication errata](publication-errata.md) for qualifications.\n\n")
    target.write_text(intro + rendered)
    return {"file": target.name, "sha256": digest(target.read_bytes()), "bytes": target.stat().st_size,
            "originalSha256": digest(original), "originalBytes": len(original),
            "originalMember": member, "editorialLinkRemaps": remaps}


def trace_name(path):
    return str(Path(path).relative_to(RESULTS)).removesuffix(".gz")


def json_pieces(data):
    """Split exact JSON bytes at top-level values; deduplicate shared catalogs.

    The standard JSON decoder finds boundaries. No re-serialization occurs, so
    concatenating chunks restores the author's original decoded bytes exactly.
    """
    text = data.decode("utf-8")
    decoder = json.JSONDecoder()
    cursor = text.index("{") + 1
    last = 0
    result = []
    while cursor < len(text):
        while text[cursor] in " \t\r\n,":
            cursor += 1
        if text[cursor] == "}":
            break
        _, cursor = decoder.raw_decode(text, cursor)
        while text[cursor] in " \t\r\n:":
            cursor += 1
        start = cursor
        _, cursor = decoder.raw_decode(text, cursor)
        if cursor - start >= 1024:
            result.extend((text[last:start].encode("utf-8"), text[start:cursor].encode("utf-8")))
            last = cursor
    result.append(text[last:].encode("utf-8"))
    assert b"".join(result) == data
    return [p for p in result if p]


def selected_map(area):
    selected = defaultdict(list)

    def add(path, status, reference, n, modules, apis=None, functions=None):
        raw = gzip.decompress(Path(path).read_bytes())
        t = json.loads(raw)
        rows = t["executions"]
        selected[str(Path(path))].append({"status": status, "reference": reference,
            "expectedExecutions": int(n), "modules": sorted(set(modules)),
            "apis": sorted(set(apis if apis is not None else (r["api_type"] for r in rows))),
            "functions": sorted(set(functions if functions is not None else (r["function"] for r in rows)))})

    if area == "raw":
        file = "raw/results.json"
        d = jread(RESULTS / file)
        for i, scenario in enumerate(d["scenarios"]):
            for series in ("first", "warmed"):
                x = scenario[series]
                add(x["tracePath"], "selected-success", {"file": file,
                    "pointer": f"/scenarios/{i}/{series}", "style": "raw-series",
                    "traceBytes": trace_name(x["tracePath"])}, x["samples"], [scenario["artifactSha256"]],
                    ["non replicated query" if scenario.get("kind") == "query" else "update"],
                    [("canister_query " if scenario.get("kind") == "query" else "canister_update ") + scenario.get("method", scenario["label"])])
        for key, status in (("negativeCases", "expected-rejection"), ("profiles", "diagnostic-profile")):
            for i, x in enumerate(d[key]):
                add(x["tracePath"], status, {"file": file, "pointer": f"/{key}/{i}", "style": "raw-single"},
                    x["samples"], [d["artifacts"]["minimal64k"]["artifactSha256"]], ["update"], ["canister_update " + x["method"]])
    elif area == "collections":
        file = "collections/full/results.json"
        d = jread(RESULTS / file)
        for i, case in enumerate(d["cases"]):
            for k, x in enumerate(case["sequences"]):
                status = "diagnostic-profile" if "profile" in x["name"] else "selected-success"
                add(x["trace"], status, {"file": file, "pointer": f"/cases/{i}/sequences/{k}/summary", "style": "summary"},
                    x["calls"], [d["moduleSha256"]], ["update"], ["canister_update run"])
        add(d["capabilitiesTrace"], "native-contract-proof", {"file": file, "pointer": "/capabilities", "style": "snapshot"},
            1, [d["moduleSha256"]], ["update"], ["canister_update capabilities"])
        d = jread(RESULTS / "collections/results.json")
        path = RESULTS / "collections/capacity/traces/near-capacity/trace.json.gz"
        add(path, "native-contract-proof", {"file": "collections/results.json", "pointer": "/nearCapacity/summary", "style": "summary"},
            1, [d["nearCapacity"]["moduleSha256"]], ["update"], ["canister_update capacity"])
        file = "collections/crossover/results.json"
        d = jread(RESULTS / file)
        for i, case in enumerate(d["cases"]):
            for k, x in enumerate(case["points"]):
                path = (RESULTS / "collections/crossover" / x["traceRelative"]).resolve()
                add(path, "selected-success", {"file": file, "pointer": f"/cases/{i}/points/{k}/summary", "style": "summary",
                    "origin": x["origin"]}, x["calls"], [d["moduleSha256"]], ["update"], ["canister_update run"])
    elif area in ("allocator", "allocator-v2"):
        run = "run3" if area == "allocator" else "run1"
        file = f"{area}/{run}/results.json"
        d = jread(RESULTS / file)
        for i, case in enumerate(d["cases"]):
            for k, seq in enumerate(case["sequences"]):
                for series in ("first", "repeated", "profile"):
                    if series not in seq:
                        continue
                    x = seq[series]
                    add(x["tracePath"], "diagnostic-profile" if series == "profile" else "selected-success",
                        {"file": file, "pointer": f"/cases/{i}/sequences/{k}/{series}", "style": "allocator-series"},
                        x["count"], [case["artifact"]["sha256"]])
    elif area == "rsx":
        for run in ("baseline", "lazy-context", "lazy-stack", "lazy-stack-inline", "async-selected", "forum-noop"):
            file = f"rsx/runs/{run}/results.json"
            d = jread(RESULTS / file)
            module = d.get("wasmSha256", d.get("sha256", d.get("artifact", {}).get("wasmSha256")))

            def walk(obj, path=""):
                if isinstance(obj, dict):
                    if "tracePath" in obj:
                        n = obj["summary"]["observedExecutions"] if "summary" in obj else 1
                        status = "diagnostic-profile" if "profile" in path.lower() else "lifecycle-contract-proof" if run == "async-selected" else "selected-success"
                        add(obj["tracePath"], status, {"file": file, "pointer": path + "/summary" if "summary" in obj else path,
                            "style": "summary" if "summary" in obj else "snapshot"}, n, [module])
                        return
                    for k, v in obj.items():
                        walk(v, path + "/" + k)
                elif isinstance(obj, list):
                    for i, v in enumerate(obj):
                        walk(v, path + "/" + str(i))
            walk(d)
            if run == "forum-noop":
                for series, dirname in (("repeated", "noop"), ("profile", "profile-noop")):
                    add(RESULTS / f"rsx/runs/{run}/traces/{dirname}/trace.json.gz",
                        "diagnostic-profile" if series == "profile" else "selected-success",
                        {"file": file, "pointer": "/" + series, "style": "summary"},
                        d[series]["observedExecutions"], [module])
            if run == "async-selected":
                for p in (RESULTS / f"rsx/runs/{run}/traces").glob("*/trace.json.gz"):
                    if str(p) in selected:
                        continue
                    receipt = jread(p.with_name("receipt.json"))
                    add(p, "lifecycle-contract-proof", {"file": f"rsx/runs/{run}/traces/{p.parent.name}/receipt.json", "pointer": "/summary", "style": "summary"},
                        receipt["summary"]["observedExecutions"], [module])
    elif area == "gaps":
        file = "gaps/rollback/run2/results.json"
        d = jread(RESULTS / file)
        for i, seq in enumerate(d["sequences"]):
            for series in ("first", "repeated"):
                if series in seq:
                    x = seq[series]
                    add(x["tracePath"], "rollback-proof", {"file": file, "pointer": f"/sequences/{i}/{series}/summary", "style": "summary"},
                        x["observedExecutions"], [d["moduleSha256"]])
        x = d["profile"]
        add(x["tracePath"], "diagnostic-profile", {"file": file, "pointer": "/profile/summary", "style": "summary"},
            x["observedExecutions"], [d["moduleSha256"]])
    elif area == "copy-review":
        file = "copy-review/results.json"
        d = jread(RESULTS / file)
        for i, case in enumerate(d["cases"]):
            for series in ("first", "repeated"):
                x = case[series]
                add(x["tracePath"], "selected-success", {"file": file, "pointer": f"/cases/{i}/{series}", "style": "copy-series"},
                    x["count"], [d["artifact"]["wasmSha256"]], ["update"], ["canister_update " + case["method"]])
        for i, x in enumerate(d["profiles"]):
            add(x["tracePath"], "diagnostic-profile", {"file": file, "pointer": f"/profiles/{i}", "style": "copy-series"},
                x["count"], [d["artifact"]["wasmSha256"]], ["update"], ["canister_update " + x["method"]])
    return selected


def excluded(path, area):
    rel = path.relative_to(RESULTS / area)
    parts = rel.parts
    if path.name == "pocket-ic" or "target" in parts or "node_modules" in parts:
        return "server binary or build/dependency cache"
    if path.name in ("stdlib-source.tgz", "stdlib-source.tar.gz"):
        return "full standard-library source bundle; manifest retained"
    if area == "collections" and len(parts) == 2 and parts[0] == "api-probes" and not path.suffix:
        return "native executable; source, commands and compiler outcome retained"
    if path.name.endswith(".partial.json"):
        return "intermediate result checkpoint; final result retained"
    if area in ("allocator", "allocator-v2") and path.suffix == ".wasm":
        return "debug-bearing standalone artifact; exact installed gzip bytes retained"
    if area == "rsx" and (any(s in path.name for s in ("canonical-debug", "debug-sources", "source-archive", "source-bundle")) or path.name.endswith(".raw.wasm")):
        return "full debug/source bundle or intermediate debug artifact; exact manifest identity retained"
    if path.name.endswith(".wasm-tool") or ".cdk-rsx-build-locks" in parts:
        return "compiler helper binary or build lock"
    return None


def emit_area(area):
    base = RESULTS / area
    selected = selected_map(area)
    files = {}
    hash_only = []
    trace_meta = []

    def add_bytes(name, data, source, original=None, encoding="exact"):
        VERIFY.safe_name(name)
        record = {"name": name, "sha256": digest(data), "bytes": len(data),
                  "source": str(source), "encoding": encoding}
        if original is not None:
            record.update(sourceSha256=digest(original), sourceBytes=len(original))
        else:
            record.update(sourceSha256=record["sha256"], sourceBytes=len(data))
        if name in files:
            assert files[name][0] == data
        files[name] = (data, record)

    for p in sorted(base.rglob("*")):
        if not p.is_file():
            continue
        # Never descend through directory symlinks or snapshot external trees.
        if p.is_symlink():
            continue
        reason = excluded(p, area)
        if reason:
            # Hash large binaries only when their identity is not already an
            # enormous cache inventory. Do not read targets/caches at all.
            if p.name != "pocket-ic" and "target" not in p.parts and "node_modules" not in p.parts:
                raw = p.read_bytes()
                hash_only.append({"source": str(p), "bytes": len(raw), "sha256": digest(raw), "reason": reason})
            continue
        original = p.read_bytes()
        name = str(p.relative_to(RESULTS))
        if p.name in ("trace.json.gz", "prior-trace.json.gz"):
            raw = gzip.decompress(original)
            name = name.removesuffix(".gz")
            add_bytes(name, raw, p, original, "gunzip-exact-decoded-bytes")
            receipt = p.with_name("receipt.json")
            # Prior traces are support for cache exposures and have no matching
            # original receipt; preserve bytes without presenting them as calls.
            if not receipt.exists() or p.name == "prior-trace.json.gz":
                continue
            r = jread(receipt)
            assert r["rawSha256"] == digest(raw) and int(r["rawBytes"]) == len(raw), p
            assert r["gzipSha256"] == digest(original) and int(r["gzipBytes"]) == len(original), p
            claims = selected.get(str(p), [])
            s = r["summary"]
            missing = bool(s.get("cacheOrNoWasmExecution")) or int(s.get("missingExecutionRows", 0)) > 0
            status = claims[0]["status"] if claims else "rejected-exposure" if missing else "superseded-support"
            audit, rows = VERIFY.trace_audit(json.loads(raw), strict=status != "rejected-exposure")
            trace_meta.append({"name": name, "receipt": str(receipt.relative_to(RESULTS)),
                               "status": status, "claims": claims, "audit": audit})
        else:
            add_bytes(name, original, p)
    missing = set(selected) - {str(RESULTS / m["name"]) + ".gz" for m in trace_meta}
    assert not missing, (area, missing)
    # Small source snapshots prove the cited IC/Rust contracts without vendoring
    # a checkout, compiler, SDK or standard library.
    if area == "ic-review":
        d = jread(base / "source-receipt.json")
        sources = d["ic"]["reviewed_files"] + d["catalog"]["source_files"]
        for source in sources:
            p = Path(source["path"])
            data = p.read_bytes()
            assert digest(data) == source["sha256"] and len(data) == source["bytes"], p
            add_bytes("ic-review/pinned-source/" + str(p.relative_to("/srv/shared/ic")), data, p)
        for source in d["rust"]["reviewed_library_sources"]:
            p = Path(source["path"])
            data = p.read_bytes()
            assert digest(data) == source["sha256"], p
            add_bytes("ic-review/rust-source/" + source["path"].split("/library/", 1)[1], data, p)
        for name, path in (("SPEC.md", ROOT / "playground/rust-page-control-20261021/SPEC.md"),
                           ("measurement-client.mjs", ROOT / "playground/forum-comparison-20261021/measurement/client.mjs")):
            add_bytes("ic-review/reproduction/" + name, path.read_bytes(), path)
    if area == "rsx":
        d = jread(base / "final-source-hashes.json")
        worktree = ROOT / "playground/rust-page-control-20261021/worktrees/rsx"
        for name, expected in d["files"].items():
            path = worktree / name
            raw = path.read_bytes()
            assert digest(raw) == expected, path
            add_bytes("rsx/final-source/" + name, raw, path)
    manifest = {"area": area, "format": "rust-page-control-area-v1", "files": [r for _, r in files.values()],
                "hashOnly": hash_only, "traces": trace_meta,
                "limitations": LIMITS, "counts": dict(Counter(m["status"] for m in trace_meta))}
    blobs = {}
    for name, (raw, record) in sorted(files.items()):
        pieces = json_pieces(raw) if name.endswith("trace.json") else [raw]
        record["chunks"] = [digest(piece) for piece in pieces]
        for piece in pieces:
            blobs.setdefault(digest(piece), piece)
    manifest["chunks"] = {key: len(value) for key, value in sorted(blobs.items())}
    packet_path = HERE / f"{area}.tar.xz"
    with packet_path.open("wb") as out:
        with lzma.LZMAFile(out, mode="wb", preset=6, format=lzma.FORMAT_XZ) as gz:
            with tarfile.open(fileobj=gz, mode="w", format=tarfile.PAX_FORMAT) as tf:
                for name, raw in sorted(blobs.items()):
                    info = tarfile.TarInfo("chunks/" + name)
                    info.size = len(raw)
                    info.mtime = 0
                    info.mode = 0o644
                    tf.addfile(info, io.BytesIO(raw))
    manifest_path = HERE / f"{area}.manifest.json"
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
    packet = {"area": area, "file": packet_path.name, "sha256": digest(packet_path.read_bytes()),
              "bytes": packet_path.stat().st_size, "manifest": manifest_path.name,
              "manifestSha256": digest(manifest_path.read_bytes()), "files": len(files),
              "traceCount": len(trace_meta), "traceExecutions": sum(m["audit"]["executions"] for m in trace_meta)}
    notes = base / ("research.md" if area == "ic-review" else "review.md" if area in ("gaps", "paper-review") else "notes.md")
    if notes.exists():
        target = HERE / f"{area}-notes.md"
        packet["notes"] = presentation_note(notes, target, area, str(notes.relative_to(RESULTS)))
    if area == "collections":
        source = base / "crossover/notes.md"
        target = HERE / "collections-crossover-notes.md"
        packet["additionalNotes"] = [presentation_note(source, target, area, str(source.relative_to(RESULTS)))]
    old_packet = HERE / f"{area}.tar.gz"
    if old_packet.exists():
        old_packet.unlink()
    print(json.dumps(packet))
    return packet


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("areas", nargs="+", choices=("raw", "collections", "ic-review", "allocator", "allocator-v2", "rsx", "gaps", "copy-review", "paper-review"))
    args = parser.parse_args()
    index_path = HERE / "manifest.json"
    index = jread(index_path) if index_path.exists() else {"format": "rust-page-control-evidence-v1",
        "serverSha256": VERIFY.PIN, "baseCommit": "95dc786efb730dc840a4419c5ee408dbe7b82cee", "limitations": LIMITS, "packets": []}
    for area in args.areas:
        packet = emit_area(area)
        index["packets"] = [p for p in index["packets"] if p["area"] != area] + [packet]
        index["packets"].sort(key=lambda p: p["area"])
        index_path.write_text(json.dumps(index, indent=2) + "\n")


if __name__ == "__main__":
    main()
