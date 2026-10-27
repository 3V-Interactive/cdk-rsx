#!/usr/bin/env python3
"""Verify the exact 0363af02 -> new Takt authoring rewrite, using only host Python.

Baseline layout: index.json plus {rrt,rrts}/{name}/{name}.takt.json and v1.rs,
and {rrt,rrts}/build.rs. Candidate is a complete factory source root.
This verifies source transformations, not compilation, Wasm or IC performance.
"""

import argparse
import copy
import hashlib
import json
import math
from pathlib import Path
import re
import sys


SOURCE_COMMIT = "0363af02fc721e1b8fa19994e9f7add22d0a50cc"
NAMES = ("local", "parallel", "sequence", "scheduled", "child", "fanout", "relay")
FAMILIES = ("rrt", "rrts")
JSON_HASHES = {
    "local": "6ba2e06af62299b789fa4ccd399bdfac0ab478b3ea22b189d7e61db27f0098c4",
    "parallel": "336ff09605e43e0c5fd5645dcec0ee1b2a34666c6cf25487a421d5ab406f3ce0",
    "sequence": "7718ee4b7ca53c189e54f1c37fda8902d97bebe6d2194e9fb1443fa20d8f0fa7",
    "scheduled": "4024a0f66a563f02cdb71427b3127c587c7463d38de49cc37727836c0fc76f28",
    "child": "8d50868ed563f791e1f1624ff5b050b4add831295ec0fdfbb0f9f83ad6bcb55f",
    "fanout": "f06ff100a31273bc79a6d3d123e5f57c92d7827235f03382e8efcb22efa57218",
    "relay": "d8761d27c0e7bf41e67a2cc293f14e71df19ef91a32c9041c3c93948e19808db",
}
MEMORY_HASHES = {
    "rrt": {
        "local": "51e5825354cdd0fd5b06e2bbe6f8cff3384adf3e657fc8a0fce19cf4467d6fa9",
        "parallel": "97de283d1d6fe2df767f9f90524dade1e72a712199836bfd0e647e6a5592fcd0",
        "sequence": "6ddf3aa3e3377b09d0e458a9f99112b1c0b9166f3bd158ece7c39e1fa8bc0f9d",
        "scheduled": "b5037fb61d0b82329b855e00d3fb6e4849dae51feba00c3bc70c91b8846822a6",
        "child": "5fb82a7a0f01260447933983c9a0459b9885eae20cc4006164dee8fbf5c3e894",
        "fanout": "079d25079780f7bc6197121ef7928feb4cc8734e2e33fdb3c244d3282a9d410f",
        "relay": "be7a6611c9f70c1c5fa3e253b838f02e2534ee38a1e3d36e6b69f0aa189808c1",
    },
    "rrts": {
        "local": "731459e54c04ae123c40f06c76aa7aa0108a10e927f81bfd85d094081d0e059d",
        "parallel": "e95abdd561ab3262622e80406f314b4f60e328432d649087a8c6c3e6d60f8d4f",
        "sequence": "e9d6a6ebd722c97a6fb200c8d62c8ce182e250b5b1a2f8a009987c38b79c9488",
        "scheduled": "d6b9dc71ad1fdc316baf67ddb3ec00d16e750677672e158600f474caddca313a",
        "child": "115ec7c0a3aa3d53c072ccf0c30e0a6d6d781bb78857e464fc5b6fd02b81768c",
        "fanout": "1dcff0bf1e2209a8ae5208a24a87e4170749596e14198a02810f27f2d410d2f7",
        "relay": "90c7202a163f54eb2d2ae7d0a5c8b675ee979aff4c6377d25b29b4af02fbdd6e",
    },
}
BUILD_HASH = "0473e18b3f1f245857839a770413bf209d111e066d556c09116a1286793670ce"
# These are the exact resolved OperationPorts in the frozen build.rs files.
# Every other original operation uses the generator's single-stage inference.
OPERATION_PORTS = {
    "parallel": {"ops.branch": ("Branch", "Reply")},
    "fanout": {"ops.branch": ("Branch", "Reply")},
    "relay": {"ops.branch": ("Branch", "Request")},
}


class VerificationError(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise VerificationError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def encoded(value):
    # Insertion order is intentional: do not sort States, branches or routes.
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()


def strict_json(data, label):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, f"{label}: duplicate decoded JSON key {key!r}")
            result[key] = value
        return result

    def number(value):
        result = float(value)
        require(math.isfinite(result), f"{label}: non-finite JSON number")
        return result

    def constant(value):
        raise VerificationError(f"{label}: invalid JSON number {value}")

    try:
        return json.loads(data, object_pairs_hook=pairs, parse_float=number,
                          parse_constant=constant)
    except (UnicodeError, json.JSONDecodeError) as error:
        raise VerificationError(f"{label}: {error}") from error


def pointer(key):
    return str(key).replace("~", "~0").replace("/", "~1")


def same(expected, actual, path):
    require(type(expected) is type(actual), f"{path}: JSON value type changed")
    if isinstance(expected, dict):
        require(list(expected) == list(actual), f"{path}: properties/order changed")
        for key in expected:
            same(expected[key], actual[key], f"{path}/{pointer(key)}")
    elif isinstance(expected, list):
        require(len(expected) == len(actual), f"{path}: array length changed")
        for index, (left, right) in enumerate(zip(expected, actual)):
            same(left, right, f"{path}/{index}")
    else:
        require(expected == actual, f"{path}: expected {expected!r}, got {actual!r}")


def baseline_files():
    result = {}
    for family in FAMILIES:
        prefix = f"{family}/bench/fourcans/src/workflows"
        result[f"{family}/build.rs"] = (f"{prefix}/build.rs", BUILD_HASH)
        for name in NAMES:
            result[f"{family}/{name}/{name}.takt.json"] = (
                f"{prefix}/{name}/{name}.takt.json", JSON_HASHES[name])
            result[f"{family}/{name}/v1.rs"] = (
                f"{prefix}/{name}/memory/v1.rs", MEMORY_HASHES[family][name])
    return result


def index_rows(index):
    require(isinstance(index, dict) and index.get("source_commit") == SOURCE_COMMIT,
            "baseline index must identify the exact frozen source commit")
    require(isinstance(index.get("files"), list), "baseline index files must be an array")
    expected = baseline_files()
    rows = {}
    for row in index["files"]:
        require(isinstance(row, dict), "baseline index row must be an object")
        path = row.get("path")
        require(isinstance(path, str) and path in expected, f"unexpected snapshot path {path!r}")
        require(path not in rows, f"duplicate snapshot index path {path}")
        source_path, digest = expected[path]
        require(row.get("source_path") == source_path, f"{path}: original source path differs")
        require(row.get("sha256") == digest, f"{path}: index differs from independently pinned source")
        require(type(row.get("bytes")) is int and row["bytes"] > 0, f"{path}: invalid byte count")
        rows[path] = row
    require(set(rows) == set(expected), "baseline index must contain all 30 exact source files")
    return rows


def read_with_guard(root, relative, guard):
    path = (root / relative).resolve(strict=True)
    require(path.is_relative_to(root), f"source path leaves its root: {relative}")
    data = path.read_bytes()
    guard[path] = sha(data)
    return data


def load_baseline(root, guard):
    raw = read_with_guard(root, "index.json", guard)
    index = strict_json(raw, "baseline/index.json")
    rows = index_rows(index)  # Check the complete trusted index before candidates.
    sources = {}
    for path, row in rows.items():
        data = read_with_guard(root, path, guard)
        require(len(data) == row["bytes"] and sha(data) == row["sha256"],
                f"{path}: snapshot bytes do not match their pinned index")
        sources[path] = data
    return sources, index, sha(raw)


def expected_document(old, family, name):
    label = f"{family}/{name}"
    expected = copy.deepcopy(old)
    require(old["$schema"] == "../../../../../generator/schema/workflow-v1.schema.json",
            f"{label}: unexpected original schema reference")
    crate = "cdk-rsx-takt-generator" if family == "rrt" else "cdk-rsx-rrts-takt-generator"
    expected["$schema"] = f"../../../../../crates/{crate}/schema/workflow-v1.schema.json"
    require(old["Modules"]["M"] in ("./memory/v1", "./memory/lib"),
            f"{label}: unexpected original memory binding")
    expected["Modules"]["M"] = "./memory/v1"
    for field, leaf in (("Memory", "Memory"), ("Data", "Progress"), ("Error", "Error")):
        require(old["Types"][field] in (f"M.{leaf}", f"M.Mem.{leaf}"),
                f"{label}: unexpected original {field} binding")
        expected["Types"][field] = f"M.{leaf}"
    progress = old["Progress"]
    require(isinstance(progress, dict) and progress, f"{label}: missing original stage map")
    for tag, payload in progress.items():
        require(payload in (f"M.{tag}", f"M.Mem.{tag}"),
                f"{label}: original stage {tag} has a different payload")
    expected["Progress"] = list(progress)
    operations = []
    for state_name, state in old["States"].items():
        if "Operation" not in state:
            continue
        require("Input" not in state and "Output" not in state,
                f"{label}/{state_name}: original operation already has explicit ports")
        operation = state["Operation"]
        if name in OPERATION_PORTS:
            require(operation in OPERATION_PORTS[name], f"{label}: unexpected original operation")
            input_tag, output_tag = OPERATION_PORTS[name][operation]
            origin = "frozen RustBindings.operation_ports"
        else:
            require(len(progress) == 1, f"{label}: operation has no frozen concrete stage mapping")
            input_tag = output_tag = next(iter(progress))
            origin = "frozen single-stage inference"
        expected["States"][state_name]["Input"] = input_tag
        expected["States"][state_name]["Output"] = output_tag
        operations.append({"state": state_name, "operation": operation,
                           "input": input_tag, "output": output_tag, "origin": origin})
    return expected, operations


def check_document(old, new, family, name, candidate):
    expected, operations = expected_document(old, family, name)
    same(expected, new, f"{family}/{name}")
    crate = "cdk-rsx-takt-generator" if family == "rrt" else "cdk-rsx-rrts-takt-generator"
    source = candidate / f"{family}/bench/fourcans/src/workflows/{name}/{name}.takt.json"
    resolved = (source.parent / new["$schema"]).resolve(strict=True)
    target = (candidate / family / "crates" / crate / "schema/workflow-v1.schema.json").resolve(strict=True)
    require(resolved == target and resolved.is_relative_to(candidate) and resolved.is_file(),
            f"{family}/{name}: schema reference does not resolve to the actual generator schema")
    return operations, sha(encoded(expected)), resolved


# A small lexer, not a Rust parser. Ignore whitespace only outside tokens;
# preserve comments, literal contents, identifiers and punctuation boundaries.
LITERAL = re.compile(r"(?:b|c)?\"(?:\\.|[^\"\\])*\"", re.DOTALL)
CHARACTER = re.compile(r"b?'(?:\\(?:u\{[0-9A-Fa-f_]+\}|x[0-9A-Fa-f]{2}|.)|[^'\\\n])'")
LIFETIME = re.compile(r"'[A-Za-z_][A-Za-z0-9_]*")
RAW = re.compile(r'(?:br|cr|r)(#*)"')
IDENT = re.compile(r"(?:r#)?[A-Za-z_][A-Za-z0-9_]*")
NUMBER = re.compile(r"[0-9][A-Za-z0-9_]*(?:\.[0-9][A-Za-z0-9_]*)?")
PUNCTUATION = ("<<=", ">>=", "..=", "...", "::", "->", "=>", "==", "!=", "<=", ">=",
               "&&", "||", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<", ">>", "..")


def rust_tokens(source):
    result, at = [], 0
    while at < len(source):
        if source[at].isspace():
            at += 1
            continue
        start = at
        if source.startswith("//", at):
            end = source.find("\n", at)
            at = len(source) if end < 0 else end
        elif source.startswith("/*", at):
            at, depth = at + 2, 1
            while depth and at < len(source):
                if source.startswith("/*", at):
                    at, depth = at + 2, depth + 1
                elif source.startswith("*/", at):
                    at, depth = at + 2, depth - 1
                else:
                    at += 1
            require(depth == 0, "unterminated Rust block comment")
        elif match := RAW.match(source, at):
            end = source.find('"' + match[1], match.end())
            require(end >= 0, "unterminated raw Rust string")
            at = end + 1 + len(match[1])
        elif match := LITERAL.match(source, at) or CHARACTER.match(source, at):
            at = match.end()
        elif match := LIFETIME.match(source, at) or IDENT.match(source, at) or NUMBER.match(source, at):
            at = match.end()
        else:
            token = next((token for token in PUNCTUATION if source.startswith(token, at)), source[at])
            at += len(token)
        result.append(source[start:at])
    return result


DERIVE_PATH = rust_tokens("cdk_rsx_takt::Progress")


def occurrences(tokens, pattern):
    return [index for index in range(len(tokens) - len(pattern) + 1)
            if tokens[index:index + len(pattern)] == pattern]


def derive_tokens(tokens, label, remove_progress=False):
    """Normalize derive-list trailing commas; remove exactly the added path.

    The path may be a standalone attribute or appended to the original derive.
    Rebuilding each attribute preserves every other path, order and attachment.
    """
    output, at, removed = [], 0, 0
    while at < len(tokens):
        if tokens[at:at + 4] != ["#", "[", "derive", "("]:
            output.append(tokens[at])
            at += 1
            continue
        try:
            end = tokens.index(")", at + 4)
        except ValueError as error:
            raise VerificationError(f"{label}: unterminated derive attribute") from error
        require(tokens[end + 1:end + 2] == ["]"], f"{label}: malformed derive attribute")
        entries = [[]]
        for token in tokens[at + 4:end]:
            if token == ",":
                entries.append([])
            else:
                entries[-1].append(token)
        if not entries[-1]:
            entries.pop()  # A derive-list trailing comma is formatting only.
        require(entries and all(entry for entry in entries), f"{label}: empty derive path")
        for entry in entries:
            require(all(IDENT.fullmatch(token) if index % 2 == 0 else token == "::"
                        for index, token in enumerate(entry)) and len(entry) % 2 == 1,
                    f"{label}: unexpected derive path syntax")
        if remove_progress and DERIVE_PATH in entries:
            require(tokens[end + 2:end + 5] == ["pub", "enum", "Progress"],
                    f"{label}: new derive must remain attached to Progress")
            require(entries[-1] == DERIVE_PATH, f"{label}: new derive must be appended")
            entries.pop()
            removed += 1
        if entries:
            body = []
            for entry in entries:
                if body:
                    body.append(",")
                body.extend(entry)
            output.extend(["#", "[", "derive", "(", *body, ")", "]"])
        at = end + 2
    require(not remove_progress or removed == 1, f"{label}: expected exactly one added derive path")
    return output


def formatted_imports(tokens):
    # rustfmt sorts this exact RRts header. No arbitrary use-item sorting.
    original = rust_tokens("use cdk_rsx::Principal; use std::vec::Vec; use cdk_rsx_common::PayloadSize;")
    replacement = rust_tokens("use cdk_rsx::Principal; use cdk_rsx_common::PayloadSize; use std::vec::Vec;")
    positions = occurrences(tokens, original)
    if positions:
        require(positions == [1] and tokens[0].startswith("//!"), "unexpected reordered import location")
        tokens = [tokens[0], *replacement, *tokens[1 + len(original):]]
    return tokens


def check_memory(old, new, name, label):
    before, after = rust_tokens(old), rust_tokens(new)
    require(not occurrences(before, DERIVE_PATH), f"{label}: frozen source already contains the new derive")
    require(len(occurrences(after, DERIVE_PATH)) == 1, f"{label}: expected exactly one new derive path")
    before = formatted_imports(derive_tokens(before, label))
    after = formatted_imports(derive_tokens(after, label, remove_progress=True))
    if name in ("fanout", "relay"):
        exports = "Branch, Error, Progress, Reply, Request, Memory" if name == "fanout" else "Branch, Error, Progress, Request, Memory"
        obsolete = rust_tokens("#[allow(non_snake_case)] pub mod Mem { pub use super::{" + exports + "}; }")
        found = occurrences(before, obsolete)
        require(len(found) == 1, f"{label}: expected the exact obsolete Mem reexport block")
        del before[found[0]:found[0] + len(obsolete)]
    require(before == after, f"{label}: memory tokens changed beyond the exact derive/Mem/formatting transform")
    return sha(encoded(before))


def verify(baseline, candidate):
    guard = {}
    sources, index, index_hash = load_baseline(baseline, guard)
    rows, inputs, schemas = [], {}, {}
    for family in FAMILIES:
        for name in NAMES:
            prefix = f"{family}/bench/fourcans/src/workflows/{name}"
            old_json = sources[f"{family}/{name}/{name}.takt.json"]
            new_json = read_with_guard(candidate, f"{prefix}/{name}.takt.json", guard)
            old, new = strict_json(old_json, f"baseline/{family}/{name}"), strict_json(new_json, f"candidate/{family}/{name}")
            operations, document_hash, schema = check_document(old, new, family, name, candidate)
            schema_bytes = read_with_guard(candidate, schema.relative_to(candidate), guard)
            strict_json(schema_bytes, str(schema))
            schemas[family] = {"path": str(schema.relative_to(candidate)), "sha256": sha(schema_bytes)}
            old_memory = sources[f"{family}/{name}/v1.rs"]
            new_memory = read_with_guard(candidate, f"{prefix}/memory/v1.rs", guard)
            token_hash = check_memory(old_memory.decode(), new_memory.decode(), name, f"{family}/{name}/v1.rs")
            inputs[family, name] = (old, new, old_memory.decode(), new_memory.decode())
            rows.append({"family": family, "workflow": name, "state_order": list(old["States"]),
                         "original_json_sha256": sha(old_json), "candidate_json_sha256": sha(new_json),
                         "raw_json_byte_identical": old_json == new_json, "ordered_document_sha256": document_hash,
                         "original_memory_sha256": sha(old_memory), "candidate_memory_sha256": sha(new_memory),
                         "unchanged_memory_token_sha256": token_hash, "explicit_operation_ports": operations})
    report = {"status": "PASS", "scope": "Host-only source transformation; no compile, Wasm or IC/runtime qualification",
              "source_commit": SOURCE_COMMIT, "baseline": str(baseline), "candidate_root": str(candidate),
              "verifier_sha256": sha(Path(__file__).read_bytes()), "baseline_index_sha256": index_hash,
              "verified_baseline_files": len(sources), "verified_ordered_documents": len(rows),
              "verified_memory_token_transforms": len(rows),
              "raw_byte_identical_workflow_graphs": sum(row["raw_json_byte_identical"] for row in rows),
              "explicit_operation_nodes": sum(len(row["explicit_operation_ports"]) for row in rows),
              "schemas": schemas, "workflows": rows}
    return report, inputs, index, guard


def self_test(inputs, index, candidate):
    rejected = []

    def reject(label, action):
        try:
            action()
        except VerificationError:
            rejected.append(label)
        else:
            raise VerificationError(f"self-test accepted forbidden mutation: {label}")

    def document_mutation(label, name, change):
        old, new, _, _ = inputs["rrt", name]
        mutated = copy.deepcopy(new)
        change(mutated)
        reject(label, lambda: check_document(old, mutated, "rrt", name, candidate))

    document_mutation("state order", "local", lambda doc: doc.update(States=dict(reversed(list(doc["States"].items())))))
    document_mutation("business edge", "local", lambda doc: doc["States"]["Open"].update(Next="Done"))
    document_mutation("unknown state property", "local", lambda doc: doc["States"]["Open"].update(Hidden=True))
    document_mutation("timeout", "local", lambda doc: doc["Defaults"].update(TimeoutMillis=30_001))
    document_mutation("boolean for integer", "local", lambda doc: doc["Workflow"].update(Version=True))
    document_mutation("stage order", "parallel", lambda doc: doc["Progress"].reverse())
    document_mutation("operation input", "parallel", lambda doc: doc["States"]["Reserve"].update(Input="Request"))
    document_mutation("memory binding", "local", lambda doc: doc["Modules"].update(M="./memory/v2"))
    document_mutation("schema target", "local", lambda doc: doc.update({"$schema": "other.json"}))
    def branches(doc):
        next(state["Branches"] for state in doc["States"].values() if len(state.get("Branches", [])) > 1).reverse()
    document_mutation("parallel branch order", "parallel", branches)
    old, _, memory, new_memory = inputs["rrt", "local"]
    for label, before, after in (("payload field", "pub units: u64", "pub units: u128"),
                                 ("discriminant", "Request(Request) = 0", "Request(Request) = 7"),
                                 ("size function", "108usize", "109usize"),
                                 ("literal contents", '"fourcans/workflows/local/memory/v1/progress"', '"fourcans/workflows/local/memory/v1/ progress"')):
        require(before in new_memory, f"self-test source anchor missing: {label}")
        reject(label, lambda before=before, after=after: check_memory(memory, new_memory.replace(before, after, 1), "local", label))
    reject("derive attachment", lambda: check_memory(memory, new_memory.replace("pub enum Progress", "pub enum OtherProgress", 1), "local", "derive"))
    reject("other derive order", lambda: check_memory(memory, new_memory.replace("Clone, Debug", "Debug, Clone", 1), "local", "derive order"))
    reject("duplicate derive path", lambda: check_memory(memory, new_memory.replace("pub enum Progress", "#[derive(cdk_rsx_takt::Progress)] pub enum Progress", 1), "local", "duplicate derive"))
    reject("decoded duplicate JSON key", lambda: strict_json(r'{"States":{},"Sta\u0074es":{}}', "duplicate"))
    forged = copy.deepcopy(index)
    forged["files"][0]["sha256"] = "0" * 64
    reject("baseline hash rewrite", lambda: index_rows(forged))
    # Formatting-only changes outside literals/comments remain accepted.
    check_memory(memory, "\n  " + new_memory.replace("pub enum Progress", "pub  enum\nProgress") + "\n", "local", "whitespace control")
    standalone = memory.replace("pub enum Progress", "#[derive(cdk_rsx_takt::Progress)] pub enum Progress", 1)
    check_memory(memory, standalone, "local", "standalone derive control")
    merged = memory.replace("cdk_rsx_memory_abi::Tagged)]\npub enum Progress", "cdk_rsx_memory_abi::Tagged, cdk_rsx_takt::Progress,)]\npub enum Progress", 1)
    require(merged != memory, "merged derive control anchor missing")
    check_memory(memory, merged, "local", "merged derive control")
    return {"forbidden_mutations_rejected": rejected, "accepted_whitespace_control": True,
            "accepted_derive_forms": ["standalone", "merged"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", required=True, type=Path)
    parser.add_argument("--candidate", required=True, type=Path)
    parser.add_argument("--self-test", action="store_true", help="also run in-memory rejection mutations")
    args = parser.parse_args()
    try:
        baseline, candidate = args.baseline.resolve(strict=True), args.candidate.resolve(strict=True)
        report, inputs, index, guard = verify(baseline, candidate)
        if args.self_test:
            report["self_test"] = self_test(inputs, index, candidate)
        for path, digest in guard.items():
            require(sha(path.read_bytes()) == digest, f"source changed during verification: {path}")
        report["guarded_files"] = len(guard)
    except (OSError, UnicodeError, VerificationError, KeyError, TypeError) as error:
        print(json.dumps({"status": "FAIL", "error": str(error)}), file=sys.stderr)
        return 1
    print(json.dumps(report, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
