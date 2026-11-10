#!/usr/bin/env python3
"""Report explicit Ashroot scale receipts in uncompressed bytes.

Python standard library only. WABT wasm-objdump, already required by build.py,
checks the actual section sizes and function count; no private Wasm parser.
"""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess


def require(ok, message):
    if not ok:
        raise ValueError(message)


def record(path, expected=None, size=None):
    path = Path(path).resolve(strict=True)
    content = path.read_bytes()
    digest = hashlib.sha256(content).hexdigest()
    require(expected is None or digest == expected, f"hash mismatch: {path}")
    require(size is None or len(content) == size, f"length mismatch: {path}")
    return {"path": str(path), "bytes": len(content), "sha256": digest}


def document(path):
    return json.loads(Path(path).read_text())


def resolve(value, base):
    path = Path(value)
    return path if path.is_absolute() else base / path


def sections(text):
    result = []
    for line in text.splitlines():
        match = re.fullmatch(
            r'\s*(\w+) start=0x([0-9a-f]+) end=0x([0-9a-f]+) '
            r'\(size=0x([0-9a-f]+)\)(.*)', line)
        if not match:
            continue
        kind, start, end, size, extra = match.groups()
        size = int(size, 16)
        require(int(end, 16) - int(start, 16) == size, "invalid WABT range")
        name = re.search(r'"(.*)"', extra)
        count = re.search(r'count: (\d+)', extra)
        result.append({"kind": kind, "name": name[1] if name else None,
                       "bytes": size, "count": int(count[1]) if count else None})
    require(sum(s["kind"] == "Code" for s in result) == 1,
            "WABT output must contain exactly one Code section")
    return result


def measure(wasm, objdump):
    parsed = sections(subprocess.check_output([objdump, "-h", str(wasm)], text=True))
    return {
        "codeBytes": sum(s["bytes"] for s in parsed if s["kind"] == "Code"),
        "dataBytes": sum(s["bytes"] for s in parsed if s["kind"] == "Data"),
        "nameBytes": sum(s["bytes"] for s in parsed if s["name"] == "name"),
        "otherCustomBytes": sum(s["bytes"] for s in parsed
                                if s["kind"] == "Custom" and s["name"] != "name"),
        "definedFunctions": next(s["count"] for s in parsed if s["kind"] == "Function"),
    }


def interface(path, provenance, declared_rust_dtos=None, declared_basis=None):
    if path is None:
        return {"methods": None, "declaredRustDtos": None, "publishedWireDefinitions": None,
                "declaredRustDtosBasis": "unrecorded", "protocolSha256": None,
                "provenance": "unpublished: build failed before canonical publication"}
    wire = document(path)
    require(wire.get("format") == "cdk-rsx-wire-v1", f"not a Wire descriptor: {path}")
    names = [m["name"] for m in wire["methods"]]
    require(len(names) == len(set(names)), f"duplicate Wire method: {path}")
    require(declared_rust_dtos is None or type(declared_rust_dtos) is int and declared_rust_dtos >= 0,
            "declared Rust DTO count must be recorded explicitly or unknown")
    return {"methods": len(names), "declaredRustDtos": declared_rust_dtos,
            "declaredRustDtosBasis": declared_basis or "unrecorded; not inferred from metadata definitions",
            "publishedWireDefinitions": len(wire["types"]),
            "methodNames": names,
            "protocolSha256": hashlib.sha256(json.dumps(
                wire, sort_keys=True, separators=(",", ":")).encode()).hexdigest(),
            "descriptor": record(path), "provenance": provenance}


def canonical(stem):
    manifest_path = Path(str(stem) + ".manifest.json")
    manifest = document(manifest_path)
    build = manifest["canonicalBuild"]
    require(manifest.get("format") == "cdk-rsx-typed-root-artifacts-v1"
            and manifest.get("sourceUnchangedDuringBuild") is True
            and build.get("source_unchanged_during_build") is True
            and build.get("runtime") == "typed-root", "not a completed canonical build")
    expected = {}
    for entry in manifest["outputs"]:
        # Canonical artifacts may have been archived by exact hash. Never read
        # an old Cargo output path in preference to this explicit artifact set.
        name = Path(entry["path"]).name
        require(name not in expected, "duplicate canonical output")
        expected[name] = record(manifest_path.parent / name, entry["sha256"], entry["bytes"])["sha256"]
    expected[manifest_path.name] = record(manifest_path)["sha256"]
    actual = {}
    for line in Path(str(stem) + ".SHA256SUMS").read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  ([^/\\]+)", line)
        require(match is not None and match[2] not in actual, "invalid completion marker")
        actual[match[2]] = match[1]
    require(actual == expected, "canonical completion marker differs from output set")
    require(manifest["wasmSha256"] == expected[Path(str(stem) + ".wasm").name],
            "canonical Wasm hash differs")
    return manifest, record(manifest_path)


def load_matrix(path):
    matrix = document(path)
    require(matrix.get("format") == "ashroot-schema-scale-artifacts-v1", "unknown matrix format")
    capacity = matrix["capacity"]
    require(capacity.get("gzipUsed") is False and capacity["unit"] == "uncompressed bytes",
            "matrix capacity must use uncompressed bytes")
    require(matrix["source"]["newstackHead"] and matrix["source"]["sdkHead"],
            "matrix lacks source identities")
    return matrix


def cell(matrix_path, matrix, version, size_path, wasm, prepared, objdump, wire=None):
    sizes = document(size_path)
    size_record = record(size_path)
    total = sizes.get("uncompressedBytes", sizes.get("preparedBytes", sizes.get("bytes")))
    digest = sizes.get("sha256", sizes.get("preparedSha256"))
    require(total is not None and digest is not None, "size receipt lacks total/hash")
    require(sizes.get("prepared", prepared) is prepared, "prepared status differs from size receipt")
    wasm_record = record(wasm, digest, total)
    measured = measure(wasm, objdump)
    for old, new in (("codeSectionBytes", "codeBytes"), ("dataSectionBytes", "dataBytes"),
                     ("nameSectionBytes", "nameBytes"), ("otherCustomSectionBytes", "otherCustomBytes"),
                     ("definedFunctions", "definedFunctions")):
        require(old not in sizes or sizes[old] == measured[new], f"size receipt disagrees with Wasm: {old}")
    # Legacy failed-100 receipt has only numeric section IDs, without function counts.
    for section in sizes.get("sections", []):
        if section.get("id") in (10, 11):
            require(section["bytes"] == measured[{10: "codeBytes", 11: "dataBytes"}[section["id"]]],
                    "legacy linked section receipt differs")
    manifest = None
    evidence = {"matrix": record(matrix_path), "sizes": size_record, "wasm": wasm_record}
    if prepared:
        stem = str(wasm).removesuffix(".wasm")
        manifest, evidence["manifest"] = canonical(stem)
        wire = Path(stem + ".wire.json")
    recorded_api = sizes.get("publicInterface", {})
    api = interface(wire, "canonical publication" if prepared else "explicit companion descriptor; not published for this raw image",
                    recorded_api.get("declaredRustDtos"), recorded_api.get("declaredRustDtosBasis"))
    recorded_definitions = recorded_api.get("publishedWireDefinitions", recorded_api.get("namedWireTypes"))
    require(recorded_definitions is None or recorded_definitions == api["publishedWireDefinitions"],
            "published Wire definition count differs from descriptor")
    selected = next(b for b in matrix["builds"] if b["version"] == version)
    if wire is not None and not prepared:
        companion, evidence["wireCompanionManifest"] = canonical(str(wire).removesuffix(".wire.json"))
        require(companion["commit"] == matrix["source"]["newstackHead"],
                "raw Wire companion must come from the same source generation")
        relevant = lambda features: {f for f in features if f != "default" and not re.fullmatch(r"tables\d+", f)}
        require(relevant(companion["features"]) == relevant(selected["features"]),
                "raw Wire companion changes non-table features")
        snapshot = document(str(wire).removesuffix(".wire.json") + ".source-before.json")
        api["sourceFiles"] = [s for s in snapshot if any(s["path"].endswith(
            "/benches/ashroot-scale/src/" + name) for name in ("api.rs", "lib.rs"))]
        require(len(api["sourceFiles"]) == 2, "raw Wire companion lacks protocol source attestation")
    c = matrix["configuration"]
    tables = c["tables"]
    # The maintained fixture's four-table components omit a lone partial-group
    # backlink. V2 changes a rule, while retaining the same relation count.
    foreign = (tables - int(tables % 4 == 1)) if c["relationships"] == "on" else 0
    build = manifest["canonicalBuild"] if manifest else {}
    configuration = {k: build.get(k) for k in ("target", "toolchain", "profile", "rustflags", "debug_artifacts", "names")}
    configuration["featuresExceptTableCount"] = sorted(f for f in selected["features"] if not re.fullmatch(r"tables\d+", f))
    if not prepared:
        configuration["debug_artifacts"] = "--debug-artifacts" in selected["command"]
        configuration["names"] = "linked names retained" if measured["nameBytes"] else "no linked names"
    budget = matrix["capacity"]["planningBudgetBytes"]
    return {"id": f"{Path(matrix_path).parent.name}:{version}", "version": version,
            "status": "canonical-prepared" if prepared else "linked-unprepared",
            "engine": c["engine"], "rowShapes": c["rowShapes"], "tables": tables,
            "ordinaryIndexesPerTable": c["ordinaryIndexesPerTable"],
            "ordinaryIndexes": tables * c["ordinaryIndexesPerTable"],
            "foreignKeys": foreign, "foreignReverseIndexes": foreign,
            "totalIndexes": tables * c["ordinaryIndexesPerTable"] + foreign,
            "relationships": c["relationships"],
            "schemaCountsBasis": "maintained scale fixture four-table relation pattern",
            "totalBytes": total, **measured, "planningBudgetBytes": budget,
            "totalBudgetRemainingBytes": budget - total, "codeBudgetRemainingBytes": budget - measured["codeBytes"],
            "publicApi": api, "source": matrix["source"],
            "builderSha256": matrix["builderSha256"],
            "buildConfiguration": configuration,
            "evidence": evidence}


def comparison_key(row):
    if row["publicApi"]["protocolSha256"] is None:
        return None
    return json.dumps([row[k] for k in ("status", "engine", "rowShapes", "version",
                      "ordinaryIndexesPerTable", "relationships", "builderSha256", "buildConfiguration")]
                      + [row["source"], row["publicApi"]["protocolSha256"], row["publicApi"]["provenance"]], sort_keys=True)


def marginals(rows):
    groups = {}
    for row in rows:
        key = comparison_key(row)
        if key is not None:
            groups.setdefault(key, []).append(row)
    result = []
    for group in groups.values():
        group.sort(key=lambda r: r["tables"])
        require(len({r["tables"] for r in group}) == len(group),
                "duplicate comparable table counts; select one explicit run per cell")
        for before, after in zip(group, group[1:]):
            count = after["tables"] - before["tables"]
            result.append({"from": before["id"], "to": after["id"], "addedTables": count,
                           "addedOrdinaryIndexes": after["ordinaryIndexes"] - before["ordinaryIndexes"],
                           "addedForeignKeys": after["foreignKeys"] - before["foreignKeys"],
                           "totalBytesPerAddedTable": (after["totalBytes"] - before["totalBytes"]) / count,
                           "codeBytesPerAddedTable": (after["codeBytes"] - before["codeBytes"]) / count})
    return result


def markdown(report):
    budgets = ", ".join(f"{b:,} B ({b / 1024**2:g} MiB)" for b in sorted(
        {r["planningBudgetBytes"] for r in report["cells"]}))
    lines = ["# Ashroot uncompressed Wasm scale", "",
             "Bytes are uncompressed. Section columns are payload bytes; total includes all section framing. "
             f"Conservative planning budget(s): {budgets}; this is not a mainnet limit assertion.", "",
             "| Cell | State | Tables | Ordinary indexes | FKs | Methods / Rust DTOs / Wire defs | Total MiB | Code B | Data B | Names B | Other custom B | Functions |",
             "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
    for r in report["cells"]:
        api = r["publicApi"]
        declared = api["declaredRustDtos"] if api["declaredRustDtos"] is not None else "?"
        count = f'{api["methods"]} / {declared} / {api["publishedWireDefinitions"]}' if api["methods"] is not None else "unpublished"
        lines.append(f'| {r["id"]} | {r["status"]} | {r["tables"]} | {r["ordinaryIndexes"]} | {r["foreignKeys"]} | {count} | '
                     f'{r["totalBytes"] / 1024**2:.3f} | {r["codeBytes"]:,} | {r["dataBytes"]:,} | {r["nameBytes"]:,} | {r["otherCustomBytes"]:,} | {r["definedFunctions"]:,} |')
    lines += ["", "Linked-unprepared rows failed canonical publication and establish no deployable capacity. "
              "Wire definitions are counted from each actual descriptor. Rust DTO counts require an explicit source/runtime record; ? means unrecorded. "
              "Metadata deduplication can reduce Wire definitions while preserving declared Rust DTOs. Each declared FK adds one reverse index; "
              "declared indexes/FKs may be empty at install.", "",
              "## Matched marginal bytes per added table", "",
              "Intervals hold source, SDK, build configuration, engine, row mode, indexes/table, relation setting, "
              "version, complete public Wire contract and prepared status fixed. These include the added indexes/FKs and fixture dispatch.", "",
              "| From → to | Added tables | Added ordinary indexes / FKs | Total B/table | Code B/table |",
              "| --- | ---: | ---: | ---: | ---: |"]
    for m in report["marginals"]:
        lines.append(f'| {m["from"]} → {m["to"]} | {m["addedTables"]} | {m["addedOrdinaryIndexes"]} / {m["addedForeignKeys"]} | '
                     f'{m["totalBytesPerAddedTable"]:,.1f} | {m["codeBytesPerAddedTable"]:,.1f} |')
    lines += ["", "## Exact sources and axes", ""]
    for r in report["cells"]:
        s = r["source"]
        lines.append(f'- `{r["id"]}`: {r["engine"]}, {r["rowShapes"]}, {r["version"]}, '
                     f'{r["ordinaryIndexesPerTable"]} indexes/table, relations {r["relationships"]}; '
                     f'factory `{s["newstackHead"]}`, SDK `{s["sdkHead"]}`. '
                     f'Total budget remaining: {r["totalBudgetRemainingBytes"]:,} B. '
                     f'Wire: {r["publicApi"]["provenance"]}.')
    lines += ["", "JSON retains hashes, exact paths, source status, complete build axes, protocol fingerprints and both total/Code budget arithmetic."]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--matrix", action="append", type=Path, default=[], help="explicit completed/failed matrix; repeat")
    parser.add_argument("--raw", action="append", nargs=3, default=[], metavar=("MATRIX", "SIZES", "WASM"),
                        help="explicit archived raw failure whose old matrix lacks linkedFailure")
    parser.add_argument("--raw-wire", action="append", nargs=2, default=[], metavar=("MATRIX", "WIRE"),
                        help="optional companion descriptor for a raw failure; provenance remains explicit")
    parser.add_argument("--objdump", default="wasm-objdump")
    parser.add_argument("--output", required=True, type=Path, help="fresh output filename stem for .json/.md/.csv")
    args = parser.parse_args()
    objdump = shutil.which(args.objdump)
    require(objdump is not None, "WABT wasm-objdump is required, as for the fixture builder")
    args.objdump = objdump
    raw_wire = {str(Path(m).resolve()): Path(w) for m, w in args.raw_wire}
    rows = []
    for path in args.matrix:
        matrix = load_matrix(path)
        for version, entry in matrix["versions"].items():
            size_path = resolve(entry["sizes"], path.parent)
            record(size_path, entry["sizesSha256"])
            rows.append(cell(path, matrix, version, size_path,
                             resolve(entry["stem"] + ".wasm", path.parent), True, args.objdump))
        for build in matrix["builds"]:
            if build.get("linkedFailure"):
                require(build.get("exitCode") not in (None, 0), "linkedFailure requires failed build")
                entry = build["linkedFailure"]
                size_path = resolve(entry["sizes"], path.parent)
                record(size_path, entry["sizesSha256"])
                rows.append(cell(path, matrix, build["version"], size_path,
                                 resolve(entry["wasm"], path.parent), False, args.objdump,
                                 raw_wire.get(str(path.resolve()))))
        require(matrix["versions"] or any(b.get("linkedFailure") for b in matrix["builds"]),
                f"matrix has no measurable artifact; supply archived --raw: {path}")
    for matrix_path, sizes, wasm in args.raw:
        path = Path(matrix_path)
        matrix = load_matrix(path)
        failed = [b for b in matrix["builds"] if b.get("exitCode") not in (None, 0)]
        require(len(failed) == 1, "archived --raw needs exactly one failed version")
        rows.append(cell(path, matrix, failed[0]["version"], Path(sizes), Path(wasm), False,
                         args.objdump, raw_wire.get(str(path.resolve()))))
    require(rows, "supply at least one --matrix or --raw")
    require(len({r["evidence"]["wasm"]["path"] for r in rows}) == len(rows), "same artifact supplied twice")
    rows.sort(key=lambda r: (r["source"]["sdkHead"], r["engine"], r["rowShapes"], r["version"], r["tables"], r["id"]))
    report = {"format": "ashroot-schema-scale-report-v1", "unit": "uncompressed bytes", "gzipCapacity": False,
              "budgetScope": "conservative fixture planning budget; not a mainnet limit assertion",
              "cells": rows, "marginals": marginals(rows), "reportTool": record(__file__),
              "objdump": {**record(objdump), "version": subprocess.check_output([objdump, "--version"], text=True).strip()}}
    outputs = [Path(str(args.output) + suffix) for suffix in (".json", ".md", ".csv")]
    require(not any(p.exists() for p in outputs), "report outputs must be fresh")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    outputs[0].write_text(json.dumps(report, indent=2) + "\n")
    outputs[1].write_text(markdown(report))
    columns = ["id", "status", "engine", "rowShapes", "version", "tables", "ordinaryIndexesPerTable",
               "ordinaryIndexes", "foreignKeys", "foreignReverseIndexes", "totalIndexes", "methods", "declaredRustDtos", "publishedWireDefinitions", "totalBytes", "codeBytes", "dataBytes",
               "nameBytes", "otherCustomBytes", "definedFunctions", "planningBudgetBytes", "totalBudgetRemainingBytes",
               "codeBudgetRemainingBytes", "newstackHead", "sdkHead", "wasmSha256"]
    with outputs[2].open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=columns)
        writer.writeheader()
        for row in rows:
            flat = {**row, **row["publicApi"], **row["source"], "wasmSha256": row["evidence"]["wasm"]["sha256"]}
            writer.writerow({k: flat.get(k) for k in columns})
    print(f"Verified {len(rows)} cells; wrote {', '.join(map(str, outputs))}")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, subprocess.CalledProcessError) as error:
        raise SystemExit(f"scale report rejected: {error}") from error
