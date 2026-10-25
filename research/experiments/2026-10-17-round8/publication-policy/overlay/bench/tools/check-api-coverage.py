#!/usr/bin/env python3
"""Fail closed when a scoped collection method or requested benchmark is missing.

This scans Rust declarations, not generated rustdoc or a hand-maintained list of
method names. It deliberately supports the source forms used by binding/*.rs;
an unrecognized public declaration requires review instead of being ignored.
"""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
INVENTORY = ROOT / "bench/api-coverage.json"
BINDING = ROOT / "ver1/crates/cdk-rsx-collections/src/binding"
KINDS = {"map", "set", "deque", "history-ring", "append-log", "node-store", "rtree", "cell", "blob", "radix-map", "hash-map", "hash-set", "bloom-filter"}


CONFIGURATION_POLICY_METHODS = {"HashMap::expected_len", "HashMap::set_expected_len"}


def require(ok: bool, message: str) -> None:
    if not ok:
        raise ValueError(message)


def masked_rust(source: str) -> str:
    """Blank comments/literals while preserving positions and newlines."""
    result = list(source)
    index = 0
    while index < len(source):
        start = index
        if source.startswith("//", index):
            end = source.find("\n", index)
            index = len(source) if end < 0 else end
        elif source.startswith("/*", index):
            index += 2
            depth = 1
            while depth and index < len(source):
                if source.startswith("/*", index):
                    depth += 1
                    index += 2
                elif source.startswith("*/", index):
                    depth -= 1
                    index += 2
                else:
                    index += 1
            require(depth == 0, "unterminated Rust block comment")
        elif match := re.match(r'(?:b?r)(#*)"', source[index:]):
            suffix = '"' + match.group(1)
            end = source.find(suffix, index + len(match.group(0)))
            require(end >= 0, "unterminated Rust raw string")
            index = end + len(suffix)
        elif source[index] == '"':
            index += 1
            while index < len(source):
                if source[index] == "\\":
                    index += 2
                elif source[index] == '"':
                    index += 1
                    break
                else:
                    index += 1
        elif match := re.match(r"'(?:[^'\\\n]|\\(?:.|u\{[0-9a-fA-F_]+\}))'", source[index:]):
            index += len(match.group(0))
        else:
            index += 1
            continue
        for position in range(start, index):
            if source[position] != "\n":
                result[position] = " "
    return "".join(result)


def declaration_owner(header: str) -> tuple[list[str], str | None]:
    header = header.strip()[4:].strip()  # impl
    if header.startswith("<"):
        depth = 0
        for index, char in enumerate(header):
            depth += (char == "<") - (char == ">" and (index == 0 or header[index - 1] != "-"))
            if depth == 0:
                header = header[index + 1:].strip()
                break
        else:
            raise ValueError("unrecognized impl generics")
    trait = None
    split = re.split(r"\s+for\s+", header, maxsplit=1)
    if len(split) == 2:
        trait, header = split
        trait = trait.split("<", 1)[0].strip().rsplit("::", 1)[-1]
        if trait in {"Clone", "Copy", "Debug", "Binding", "MemoryField", "FusedIterator"}:
            return [], trait
        require(trait == "Iterator", f"unclassified scoped trait implementation: {trait}")
    match = re.match(r"([A-Za-z_]\w*)", header)
    require(match is not None, f"unrecognized impl owner: {header}")
    owner = match.group(1)
    if owner == "Collection":
        match = re.match(r"Collection\s*<\s*([A-Za-z_]\w*)", header)
        require(match is not None, f"unrecognized Collection impl: {header}")
        owner = "Collection" if match.group(1) == "H" else match.group(1)
    owners = [owner]
    if "$raw" in header:
        require(owner in {"MapCursor", "MapKeys"}, f"unrecognized cursor macro owner: {owner}")
        owners.append({"MapCursor": "MapReverseCursor", "MapKeys": "MapReverseKeys"}[owner])
    return owners, trait


def source_inventory() -> list[dict]:
    paths = [BINDING.with_suffix(".rs"), *sorted(BINDING.rglob("*.rs"))]
    require(paths[0].is_file() and len(paths) > 1, "missing scoped binding sources")
    rows = []
    for path in paths:
        text = masked_rust(path.read_text())
        pairs, stack = {}, []
        for position, char in enumerate(text):
            if char == "{":
                stack.append(position)
            elif char == "}":
                require(bool(stack), f"unbalanced braces: {path}")
                pairs[stack.pop()] = position
        require(not stack, f"unbalanced braces: {path}")
        modifiers = r"(?:(?:const|async|unsafe|extern)\s+)*"
        name = r"(?:r#)?[A-Za-z_]\w*"
        public = {m.start() for m in re.finditer(r"\bpub\s+" + modifiers + r"fn\s+" + name, text)}
        found = set()
        for match in re.finditer(r"^[ \t]*impl(?=[<\s])[^{}]*\{", text, re.MULTILINE):
            opening = match.end() - 1
            closing = pairs[opening]
            owners, trait = declaration_owner(text[match.start():opening])
            for method in re.finditer(r"(?P<public>\bpub\s+)?" + modifiers + r"\bfn\s+(?P<name>" + name + r")\s*(?:<|\()", text[opening + 1:closing]):
                position = opening + 1 + method.start()
                # Direct impl members only; nested functions are not methods.
                nested = any(left < position < right for left, right in pairs.items() if opening < left < closing)
                if nested:
                    continue
                if method.group("public"):
                    found.add(position)
                if not (method.group("public") or trait == "Iterator"):
                    continue
                require(trait in {None, "Iterator"}, f"unclassified public trait method: {owners}::{method.group('name')}")
                for owner in owners:
                    rows.append({"method": f"{owner}::{method.group('name')}", "source": str(path.relative_to(ROOT)), "declaration": "iterator_override" if trait else "inherent"})
        require(public == found, f"unclassified public declarations in {path.relative_to(ROOT)} at offsets {sorted(public - found)}")
    counts = Counter(row["method"] for row in rows)
    require(all(count == 1 for count in counts.values()), f"duplicate API declarations: {counts}")
    return sorted(rows, key=lambda row: row["method"])


def validate_inventory(inventory: dict) -> tuple[dict[str, set[str]], set[str]]:
    require(inventory.get("schema_version") == 1, "unsupported API inventory schema")
    source = source_inventory()
    require(inventory.get("source_declarations") == source, "scoped API source changed: update and review api-coverage.json; --dump-source prints current declarations")
    required = {kind: set() for kind in KINDS}
    known = set()
    declarations = {row["method"] for row in source}
    entries = inventory.get("methods", [])
    require(isinstance(entries, list) and entries, "empty method inventory")
    for entry in entries:
        method = entry["method"]
        require(method not in known, f"duplicate inventory method: {method}")
        known.add(method)
        category = entry["category"]
        require(category in {"timed_scoped", "timed_constructor", "composition", "capability_projection", "configuration_policy"}, f"unknown category: {method}")
        require(isinstance(entry.get("reason"), str) and entry["reason"], f"missing classification rationale: {method}")
        kinds = entry.get("kinds", [])
        require(kinds and set(kinds) <= KINDS and len(kinds) == len(set(kinds)), f"invalid kinds: {method}")
        if category == "configuration_policy":
            require(method in CONFIGURATION_POLICY_METHODS and kinds == ["hash-map"],
                    "only the two reviewed HashMap policy methods use separate coverage")
            require(entry.get("timing_scope") == "outside_ordinary_matrix",
                    "policy methods must not claim ordinary matrix timing")
        elif category == "capability_projection":
            require(method == "Collection::bind", "only the zero-storage bind projection may be excluded from scoped timing")
        else:
            for kind in kinds:
                required[kind].add(method)
    require(declarations <= known, f"unclassified scoped methods: {sorted(declarations - known)}")
    for entry in entries:
        if entry["method"] not in declarations:
            require(entry["category"] in {"timed_constructor", "composition"}, f"inventory method absent from scoped source: {entry['method']}")
    exclusions = inventory.get("outside_scoped_timing", [])
    require(exclusions and all(item.get("category") and item.get("reason") and item.get("evidence") for item in exclusions), "missing explicit constructor/authoring/lifecycle exclusions")
    for item in exclusions:
        require(all(isinstance(path, str) and (ROOT / path).exists() for path in item["evidence"]), f"missing classification witness: {item['category']}")
    catalog = inventory.get("case_catalog", {})
    require(set(catalog) == KINDS and all(catalog.values()), "reviewed case catalog is incomplete")
    for kind, cases in catalog.items():
        names = [case["operation"] for case in cases]
        require(len(names) == len(set(names)) and "populate" in names, f"invalid case catalog: {kind}")
        methods = {method for case in cases for method in case["methods"]}
        require(methods <= known, f"unknown catalog method labels: {kind}: {sorted(methods - known)}")
        require(not (methods & CONFIGURATION_POLICY_METHODS), "policy timing belongs to its dedicated companion, not the ordinary catalog")
        require(required[kind] <= methods, f"case catalog omits required methods: {kind}: {sorted(required[kind] - methods)}")
    return required, known


def validate_results(data: dict, required: dict[str, set[str]], known: set[str], inventory: dict, allow_subset: bool = False) -> dict:
    require(data.get("schema_version") == 1 and data.get("status") == "complete", "refusing an incomplete/unsupported API run")
    kinds, placements, sizes = data["kinds"], data["placements"], data["sizes"]
    for values, label in [(kinds, "kinds"), (placements, "placements"), (sizes, "sizes")]:
        require(values and len(values) == len(set(values)), f"empty or duplicate {label}")
    require(set(kinds) <= KINDS, "unknown selected kind")
    require(set(placements) <= {"retained", "stable"}, "unknown placement")
    require(all(type(n) is int and n > 0 for n in sizes), "invalid size")
    trials = data["trials"]
    require(type(trials) is int and trials > 0, "invalid trials")
    if not allow_subset:
        full = inventory["full_suite"]
        require(set(kinds) == set(full["kinds"]) and set(placements) == set(full["placements"]) and set(sizes) == set(full["sizes"]) and trials == full["trials"], "not the complete default suite; use --allow-subset only for an explicitly partial/custom run")
    catalog = inventory["case_catalog"]
    require(set(catalog) == KINDS and all(catalog.values()), "reviewed case catalog is incomplete")
    expected_catalog = {}
    for kind, cases in catalog.items():
        expected_catalog[kind] = {case["operation"]: case for case in cases}
        require(len(expected_catalog[kind]) == len(cases), f"duplicate catalog case: {kind}")
        require("populate" in expected_catalog[kind], f"catalog omits population: {kind}")
    expected = {}
    coverage = defaultdict(set)
    for case in data["expected_cases"]:
        key = tuple(case[field] for field in ("kind", "placement", "size", "operation"))
        require(key not in expected, f"duplicate expected case: {key}")
        require(key[0] in kinds and key[1] in placements and key[2] in sizes, f"case outside requested matrix: {key}")
        methods = case["methods"]
        require(len(methods) == len(set(methods)) and set(methods) <= known, f"unknown/duplicate labels in {key}: {set(methods) - known}")
        require(methods or key[3] == "populate", f"unclassified case: {key}")
        require(key[3] in expected_catalog[key[0]], f"unreviewed workload: {key}")
        require(set(methods) == set(expected_catalog[key[0]][key[3]]["methods"]), f"workload method mapping differs from reviewed catalog: {key}")
        expected[key] = case
        coverage[key[:3]].update(methods)
    for kind in kinds:
        for placement in placements:
            for size in sizes:
                key = (kind, placement, size)
                require(key in coverage, f"missing requested cohort: {key}")
                cases = {candidate[3] for candidate in expected if candidate[:3] == key}
                require(cases == set(expected_catalog[kind]), f"case catalog mismatch in {key}; missing={sorted(set(expected_catalog[kind]) - cases)} extra={sorted(cases - set(expected_catalog[kind]))}")
                missing = required[kind] - coverage[key]
                require(not missing, f"unmeasured public methods in {key}: {sorted(missing)}")
    seen = set()
    for sample in data["samples"]:
        key = tuple(sample[field] for field in ("kind", "placement", "size", "operation"))
        trial = sample["trial"]
        require(key in expected and type(trial) is int and 1 <= trial <= trials, f"unexpected sample: {key}/{trial}")
        require((key, trial) not in seen, f"duplicate sample: {key}/{trial}")
        seen.add((key, trial))
        require(sample.get("verified") is True, f"unverified sample: {key}/{trial}")
        require(sample["methods"] == expected[key]["methods"], f"method labels changed across trials: {key}")
        steps = sample.get("steps")
        require(steps and all(step.get("verified") is True for step in steps), f"missing/unverified measured steps: {key}")
        require(type(sample["operations"]) is int and sample["operations"] > 0 and sample.get("unit"), f"invalid workload denominator: {key}")
        require(sample["instructions"] == sum(step["instructions"] for step in steps), f"body sum mismatch: {key}")
        require(sample["loop_instructions"] == sum(step["loop_instructions"] for step in steps), f"inner sum mismatch: {key}")
        require(all(0 < step["loop_instructions"] <= step["instructions"] for step in steps), f"invalid instruction counters: {key}")
        require(all("memory_before" in step and "memory_after" in step for step in steps), f"missing per-message memory: {key}")
    missing = {(key, trial) for key in expected for trial in range(1, trials + 1)} - seen
    require(not missing, f"missing expected samples: {sorted(missing)[:8]}")
    return {"status": "pass", "scope": "explicit subset/custom configuration" if allow_subset else "complete default suite", "samples": len(seen), "cohorts": len(coverage), "required_methods_by_kind": {kind: len(required[kind]) for kind in sorted(kinds)}}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("result", nargs="?", type=Path)
    parser.add_argument("--dump-source", action="store_true")
    parser.add_argument("--allow-subset", action="store_true", help="label a smoke/custom run explicitly; still require every case and method for selected configurations")
    args = parser.parse_args()
    if args.dump_source:
        print(json.dumps(source_inventory(), indent=2))
        return
    inventory = json.loads(INVENTORY.read_text())
    required, known = validate_inventory(inventory)
    if args.result:
        from json_io import load_json
        summary = validate_results(load_json(args.result), required, known, inventory, args.allow_subset)
        print(json.dumps(summary, indent=2))
    else:
        print(f"PASS: source inventory, {len(source_inventory())} scoped declarations, {len(known)} classified methods")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, TypeError, OSError, EOFError) as error:
        print(f"API coverage FAIL: {error}", file=sys.stderr)
        raise SystemExit(1)
