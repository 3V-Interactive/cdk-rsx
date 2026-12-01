#!/usr/bin/env python3
"""Resolve recorded IC charge blocks against an exact canonical DWARF bundle.

Source points describe block boundaries, not an allocation of the entire prepaid
block to a source line. Flat profiles do not establish dynamic caller stacks.
"""
import argparse
import base64
from collections import defaultdict
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


def read_json(path):
    data = Path(path).read_bytes()
    return json.loads(gzip.decompress(data) if data[:2] == b"\x1f\x8b" else data)


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def trusted_executable(command, artifact_directory):
    located = shutil.which(os.fspath(command))
    require(located, f"executable not found: {command}")
    path = Path(os.path.abspath(located))
    resolved = path.resolve(strict=True)
    require(not path.is_relative_to(artifact_directory)
            and not resolved.is_relative_to(artifact_directory),
            f"select a trusted executable outside the artifact directory: {command}")
    return resolved


def default_wasm_tool():
    target, host = os.environ.get("CARGO_TARGET_DIR"), os.environ.get("ICRUSTMEM_HOST_TARGET")
    if target and host:
        tool = Path(target) / host / "release" / "cdk-rsx-wasm"
        if shutil.which(tool):
            return tool
    return shutil.which("cdk-rsx-wasm")


def load_bundle(manifest_path, wasm_tool):
    manifest_path = Path(manifest_path).resolve()
    manifest = read_json(manifest_path)
    require(manifest.get("canonicalBuild", {}).get("debug_artifacts"), "artifact has no optimized DWARF bundle")
    paths = {}
    for row in manifest["outputs"]:
        path = manifest_path.parent / Path(row["path"]).name
        require(not path.is_symlink() and path.is_file()
                and path.stat().st_size == row["bytes"] and digest(path) == row["sha256"],
                f"artifact hash mismatch: {path.name}")
        paths[path.name] = path
    stem = manifest_path.name.removesuffix(".manifest.json")
    raw, installed = paths[f"{stem}.raw.wasm"], paths[f"{stem}.wasm"]
    origin = read_json(paths[f"{stem}.origin.json"])
    require(origin.get("format") == "cdk-rsx-sdk-origin-v1", "unsupported SDK origin map")
    require(origin["raw_sha256"] == digest(raw), "raw DWARF module hash mismatch")
    require(origin["installed_sha256"] == digest(installed) == manifest["wasmSha256"],
            "installed module hash mismatch")
    tool = trusted_executable(wasm_tool, manifest_path.parent)
    origin_tool = {"path": str(tool), "sha256": digest(tool)}
    with tempfile.TemporaryDirectory(prefix="rsx-check-origins-") as temporary:
        check = Path(temporary) / "origin.json"
        subprocess.run([tool, "origin-map", raw, installed, check], check=True)
        require(read_json(check) == origin, "SDK origin map differs from exact function bodies")
    sources = {}
    if source_archive := paths.get(f"{stem}.debug-sources.json.gz"):
        archive = read_json(source_archive)
        require(archive.get("format") == "cdk-rsx-debug-sources-v1", "unsupported debug source archive")
        require(archive["installed_sha256"] == origin["installed_sha256"], "source bundle module hash mismatch")
        for row in archive["files"]:
            contents = base64.b64decode(row["contents_base64"], validate=True)
            require(len(contents) == row["bytes"] and hashlib.sha256(contents).hexdigest() == row["sha256"],
                    f"source hash mismatch: {row['path']}")
            name = os.path.normpath(row["path"])
            require(name not in sources or sources[name]["sha256"] == row["sha256"],
                    f"ambiguous source path: {name}")
            sources[name] = dict(row, contents=contents)
    return manifest, raw, origin, sources, origin_tool


def raw_pc(origin, function_index, body_offset, *, allow_end=False):
    if "_functions_by_index" not in origin:
        origin["_functions_by_index"] = {row["function_index"]: row for row in origin["functions"]}
    row = origin["_functions_by_index"].get(function_index)
    require(row is not None, f"unknown installed function index {function_index}")
    offset = int(body_offset)
    length = int(row["installed_body_end"]) - int(row["installed_body_start"])
    require(0 <= offset < length or (allow_end and offset == length),
            f"body offset outside installed function {function_index}: {offset}")
    if offset == length:
        return None  # An empty end meter has no operator; never borrow the next body.
    return int(row["raw_code_relative_start"]) + offset if row["kind"] == "rust" else None


def source_frame(frame, sources, compiler):
    name = os.path.normpath(frame.get("FileName") or "")
    # rustc's standard-library virtual root is tied to this exact compiler.
    commit = next((line.removeprefix("commit-hash: ") for line in compiler.splitlines()
                   if line.startswith("commit-hash: ")), None)
    if commit and name.startswith(f"/rustc/{commit}/"):
        name = "/rust-src/" + name.removeprefix(f"/rustc/{commit}/")
    line = int(frame.get("Line", 0))
    source = sources.get(name) if line else None
    result = {"function": frame.get("FunctionName") or None, "file": name if line else None,
              "line": line or None, "column": frame.get("Column"),
              "discriminator": frame.get("Discriminator"), "source_sha256": None}
    if source:
        result["source_sha256"] = source["sha256"]
        if "lines" not in source:
            source["lines"] = source["contents"].decode("utf-8", errors="replace").splitlines()
        lines = source["lines"]
        if line <= len(lines):
            result["source"] = lines[line - 1]
    return result


def symbolize_points(raw, pcs, symbolizer, sources, compiler):
    pcs = sorted(set(pcs))
    if not pcs:
        return {}
    process = subprocess.run([symbolizer, f"--obj={raw}", "--output-style=JSON", "--inlines",
                              "--functions=short", "--demangle", "--no-debuginfod"],
                             input="".join(f"0x{pc:x}\n" for pc in pcs),
                             text=True, capture_output=True, check=True)
    rows = [json.loads(line) for line in process.stdout.splitlines() if line.strip()]
    require(len(rows) == len(pcs), "symbolizer returned an unexpected address count")
    result = {}
    for pc, row in zip(pcs, rows):
        require("Error" not in row, f"symbolizer error: {row}")
        require(int(row["Address"], 0) == pc, "symbolizer address mismatch")
        result[pc] = [source_frame(frame, sources, compiler) for frame in row.get("Symbol", [])]
    return result


def physical_function_names(raw):
    """Use the exact Wasm index; LLVM 19's linkage-PC lookup can choose a neighbor."""
    reader, demangler = shutil.which("llvm-readobj"), shutil.which("c++filt")
    if not reader or not demangler:
        return {}, None
    reader = trusted_executable(reader, raw.parent)
    demangler = trusted_executable(demangler, raw.parent)
    output = subprocess.check_output([reader, "--symbols", raw], text=True)
    indexed = []
    for record in output.split("  Symbol {")[1:]:
        if not re.search(r"^    Type: FUNCTION\b", record, re.M):
            continue
        name = re.search(r"^    Name: (.*)$", record, re.M)
        index = re.search(r"^    ElementIndex: (0x[0-9a-fA-F]+)$", record, re.M)
        if name and index:
            indexed.append((int(index[1], 16), name[1]))
    names = subprocess.check_output([demangler, "--format=rust"],
                                    input="".join(name + "\n" for _, name in indexed), text=True).splitlines()
    require(len(names) == len(indexed), "physical function demangler count mismatch")
    tools = [{"path": str(Path(path).resolve()), "sha256": digest(path),
              "version": subprocess.check_output([path, "--version"], text=True)}
             for path in (reader, demangler)]
    return {index: name for (index, _), name in zip(indexed, names)}, tools


def analyze(manifest_path, trace_path, symbolizer, wasm_tool, top_blocks=200):
    manifest, raw, origin, sources, origin_tool = load_bundle(manifest_path, wasm_tool)
    trace = read_json(trace_path)
    blocks = {}
    dynamic_sites = {}
    functions = defaultdict(lambda: {"static_instructions": 0, "dynamic_instructions": 0})
    executions = []
    for execution in trace["executions"]:
        profile = execution.get("instruction_profile")
        if not profile:
            continue
        require(execution.get("module_hash_kind") == "installed_uncompressed_sha256",
                "trace module hash does not identify installed uncompressed bytes")
        require(execution.get("module_hash") == origin["installed_sha256"],
                f"trace module hash mismatch at execution {execution.get('sequence_number')}")
        static_total = dynamic_total = 0
        for block in profile["blocks"]:
            function = block["function_index"]
            start, end = int(block["body_offset"]), int(block["end_body_offset"])
            require(end >= start, "reversed block offsets")
            raw_pc(origin, function, start, allow_end=end == start)
            if end > start:
                raw_pc(origin, function, end - 1)
            key = function, start, end
            if key not in blocks:
                blocks[key] = {"function_index": function, "body_offset": str(start),
                               "end_body_offset": str(end), "instructions": 0, "hits": 0,
                               "weight": block["weight"], "entry_weight": block["entry_weight"]}
            amount = int(block["instructions"])
            blocks[key]["instructions"] += amount
            blocks[key]["hits"] += int(block["hits"])
            functions[function]["static_instructions"] += amount
            static_total += amount
        for charge in profile["dynamic_charges"]:
            amount = int(charge["instructions"])
            dynamic_total += amount
            if charge.get("function_index") is not None:
                function = charge["function_index"]
                if charge.get("body_offset") is not None:
                    raw_pc(origin, function, charge["body_offset"])
                    key = function, int(charge["body_offset"]), charge["category"]
                    if key not in dynamic_sites:
                        dynamic_sites[key] = {"function_index": function, "body_offset": charge["body_offset"],
                                              "category": charge["category"], "instructions": 0, "events": 0}
                    dynamic_sites[key]["instructions"] += amount
                    dynamic_sites[key]["events"] += int(charge["events"])
                functions[function]["dynamic_instructions"] += amount
        executions.append({key: execution.get(key) for key in
                           ("sequence_number", "api_type", "function", "instructions", "outcome",
                            "detail_truncated", "attempt", "disposition")})
        executions[-1].update(ledger=profile["ledger"], profile_truncated=profile["truncated"],
                              limitations=profile["limitations"],
                              recorded_static_instructions=str(static_total),
                              recorded_dynamic_instructions=str(dynamic_total))
    require(executions, "trace contains no instruction profiles")
    ranked = sorted(blocks.values(), key=lambda row: row["instructions"], reverse=True)[:top_blocks]
    ranked_dynamic = sorted(dynamic_sites.values(), key=lambda row: row["instructions"], reverse=True)[:top_blocks]
    pcs = []
    for block in ranked:
        function, start, end = block["function_index"], int(block["body_offset"]), int(block["end_body_offset"])
        block["source_points"] = []
        if start == end:
            continue
        for label, offset in dict(start=start, last_byte=max(start, end - 1)).items():
            pc = raw_pc(origin, function, offset)
            if pc is not None:
                pcs.append(pc)
                block["source_points"].append({"boundary": label, "raw_dwarf_pc": str(pc)})
    for site in ranked_dynamic:
        pc = raw_pc(origin, site["function_index"], site["body_offset"])
        site["source_points"] = []
        if pc is not None:
            pcs.append(pc)
            site["source_points"].append({"boundary": "original-operation", "raw_dwarf_pc": str(pc)})
    symbolizer = trusted_executable(symbolizer, raw.parent)
    frames = symbolize_points(raw, pcs, symbolizer, sources, manifest["compiler"])
    physical_names, name_tools = physical_function_names(raw)
    for block in [*ranked, *ranked_dynamic]:
        for point in block["source_points"]:
            point["inline_frames"] = frames[int(point["raw_dwarf_pc"])]
        block["instructions"] = str(block["instructions"])
        count = "hits" if "hits" in block else "events"
        block[count] = str(block[count])
    function_rows = []
    for index, costs in functions.items():
        points = [point for block in [*ranked, *ranked_dynamic]
                  if block["function_index"] == index for point in block["source_points"]]
        names = sorted({point["inline_frames"][-1]["function"] for point in points
                        if point["inline_frames"] and point["inline_frames"][-1]["function"]})
        function_rows.append({"function_index": index, "names": names,
                              "physical_name": physical_names.get(index),
                              **{key: str(value) for key, value in costs.items()},
                              "attributed_instructions": str(sum(costs.values()))})
    function_rows.sort(key=lambda row: int(row["attributed_instructions"]), reverse=True)
    all_points = [point for block in [*ranked, *ranked_dynamic] for point in block["source_points"]]
    return {"format": "cdk-rsx-symbolized-charge-blocks-v1", "installed_sha256": origin["installed_sha256"],
            "raw_sha256": origin["raw_sha256"], "server_generation": trace.get("server_generation"),
            "server_binary_hash": trace.get("server_binary_hash"),
            "trace_sha256": digest(trace_path), "trace_truncated": trace.get("truncated"),
            "analyzer_sha256": digest(__file__),
            "origin_tool": origin_tool,
            "physical_name_tools": name_tools,
            "dwarf_function_names": "short names; physical_name uses the exact Wasm ElementIndex",
            "symbolizer": {"path": str(symbolizer), "sha256": digest(symbolizer),
                           "version": subprocess.check_output([symbolizer, "--version"], text=True)},
            "source_attribution": "Block boundary locations only. Prepaid block charges are not assigned to individual source lines; inline frames are compiler frames, not dynamic caller stacks. API/page/unknown charges remain in the complete execution ledgers.",
            "symbolized_blocks": len(ranked), "recorded_blocks": len(blocks),
            "source_coverage": {"queried_points": len(all_points),
                                "points_with_source_line": sum(any(frame["line"] for frame in point["inline_frames"])
                                                              for point in all_points),
                                "points_with_archived_source": sum(any(frame["source_sha256"] for frame in point["inline_frames"])
                                                                  for point in all_points)},
            "executions": executions, "functions": function_rows, "blocks": ranked,
            "dynamic_sites": ranked_dynamic, "recorded_dynamic_sites": len(dynamic_sites)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifact", type=Path, required=True, help="canonical <name>.manifest.json")
    parser.add_argument("--trace", type=Path, required=True)
    parser.add_argument("--llvm-symbolizer", default=shutil.which("llvm-symbolizer"))
    parser.add_argument("--wasm-tool", help="trusted cdk-rsx-wasm executable outside the artifact directory")
    parser.add_argument("--top-blocks", type=int, default=200)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    try:
        require(args.llvm_symbolizer, "llvm-symbolizer is required; pass --llvm-symbolizer")
        require(args.top_blocks > 0, "--top-blocks must be positive")
        wasm_tool = args.wasm_tool or default_wasm_tool()
        require(wasm_tool, "build cdk-rsx-wasm from the SDK and pass its executable with --wasm-tool")
        report = analyze(args.artifact, args.trace, args.llvm_symbolizer, wasm_tool, args.top_blocks)
        args.output.write_text(json.dumps(report, indent=2) + "\n")
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"wasm-symbolize: {error}\n")


if __name__ == "__main__":
    main()
