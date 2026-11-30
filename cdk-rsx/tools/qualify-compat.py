#!/usr/bin/env python3
"""Qualify exact SDK implementation aliases using frozen builds and reviewed gates.

This coordinator binds evidence to exact inputs/artifacts; trusted runners and
an explicit owner review establish its meaning. It cannot infer Rust semantic
equivalence from a passing command. No aliases are installed by plan or run.

Use preflight --baseline OLD.manifest.json --candidate NEW.manifest.json to
compare effective compiler policies for a KEEP rehearsal using existing builds.

Workflow: plan --baseline OLD.manifest.json --candidate RAW.manifest.json
--output PLAN; run --plan PLAN/plan.json --suite SUITE.json --output RUN;
approve --qualification RUN/qualification.json --review REVIEW.json
--registry approved.json. Output directories must be fresh. verify accepts
--qualification (full local evidence), --plan, or --registry (portable approval).

Suite format cdk-rsx-compat-suite-v1 has inputs (pinned files including runner,
helper/import closure and host dependency locks), server:{path,bytes,sha256},
candidate_build:[argv], candidate_manifest:path, artifacts:{layout,meaning,
unqualified,trap} manifest paths, and nonempty native/ic gate arrays. Each gate
has name, contract (reviewed meaning), argv; native also has role baseline,
candidate or pair, covering both versions. Commands run without a shell.
Placeholders: {aliases}, {output}, {baseline_manifest}, {candidate_manifest},
{baseline_wasm}, {candidate_wasm}, {result}; candidate fields become available
after the canonical candidate build. Relative paths resolve from suite.parent;
optional cwd selects command working directory. Native commands consume their
role's manifest; IC commands consume both Wasm paths and a fresh result path.

IC result format cdk-rsx-compat-lifecycle-v1 contains target, baseline_sha256,
candidate_sha256, server record, artifacts (six exact baseline/candidate/layout/
meaning/unqualified/trap file records), the eight CHECKS booleans, and detailed
stages. First stages old_state_populated/forward_keep/fresh_writes/reverse_keep
include sha256 for baseline/candidate/candidate/baseline, in that order.
Checks: old_state_populated, forward_keep, fresh_writes, reverse_keep,
trap_rollback, layout_rejected, meaning_rejected, unqualified_rejected.
Review format cdk-rsx-compat-review-v1 is emitted as a template by plan: fill
reviewer, common_class_invariant:true, and every scope's unchanged read/write
interpretation statements. Gate results do not supply that semantic review.
"""

import argparse
from contextlib import contextmanager
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import signal
import subprocess
import sys

from compatibility import (canonical_bytes, eligible_scope, load_document,
                           load_registry, merge_aliases, sha256_file,
                           validate_aliases, validate_inventory)

TOOLS = Path(__file__).resolve().parent
CHECKS = ("old_state_populated", "forward_keep", "fresh_writes", "reverse_keep",
          "trap_rollback", "layout_rejected", "meaning_rejected", "unqualified_rejected")
ROLES = ("baseline", "candidate", "layout", "meaning", "unqualified", "trap")
GEOMETRY = ("profile", "memory64", "pointer_width", "page_size", "address_limit",
            "platform_format", "stack_bytes", "hot_control_base", "hot_control_bytes",
            "static_data_base", "static_limit", "control_base", "bootstrap_address",
            "initial_memory_bytes", "typed_root")
EMPTY_ALIASES = {"format": "cdk-rsx-compat-aliases-v1", "entries": []}
HEX = re.compile(r"[0-9a-f]{64}\Z")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def document(path, kind):
    value = load_document(Path(path))
    require(isinstance(value, dict) and value.get("format") == kind,
            f"expected {kind}: {path}")
    return value


def record(path):
    path = Path(path).resolve(strict=True)
    require(path.is_file(), f"not a file: {path}")
    return {"path": str(path), "bytes": path.stat().st_size, "sha256": sha256_file(path)}


def checked(row, base=None):
    require(isinstance(row, dict) and isinstance(row.get("path"), str)
            and HEX.fullmatch(row.get("sha256", ""))
            and isinstance(row.get("bytes"), int) and not isinstance(row["bytes"], bool),
            "invalid pinned file record")
    path = Path(row["path"])
    if not path.is_absolute():
        require(base is not None, f"relative evidence path without base: {path}")
        path = Path(base) / path
    actual = record(path)
    require(actual["sha256"] == row["sha256"] and actual["bytes"] == row["bytes"],
            f"pinned input changed: {path}")
    return actual


def write_new(path, value):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("xb") as output:
        output.write(canonical_bytes(value))
    return record(path)


def fresh_output(path):
    path = Path(path).resolve()
    path.mkdir(parents=True, exist_ok=False)
    return path


def completion(path, outputs):
    marker = path.with_name(path.name.removesuffix(".manifest.json") + ".SHA256SUMS")
    expected = {Path(row["path"]).name: row["sha256"] for row in outputs}
    expected[path.name] = sha256_file(path)
    actual = {}
    for line in marker.read_text().splitlines():
        require(len(line) > 66 and line[64:66] == "  " and HEX.fullmatch(line[:64]),
                f"invalid completion marker: {marker}")
        name = line[66:]
        require(Path(name).name == name and name not in actual,
                f"unsafe or duplicate completion entry: {name}")
        actual[name] = line[:64]
    require(actual == expected, f"incomplete or stale artifact publication: {marker}")
    return record(marker)


def artifact_manifest(path, *, candidate=False, include_rustflags=False):
    path = Path(path).resolve(strict=True)
    require(path.name.endswith(".manifest.json"), "expected canonical *.manifest.json")
    value = document(path, "cdk-rsx-typed-root-artifacts-v1")
    build = value.get("canonicalBuild", {})
    require(value.get("implementation") == "cdk-rsx"
            and value.get("sourceUnchangedDuringBuild") is True
            and isinstance(build, dict)
            and build.get("source_unchanged_during_build") is True
            and build.get("runtime") == "typed-root", "not a complete canonical typed-root build")
    outputs = [checked(row) for row in value.get("outputs", [])]
    require(outputs and len({row["path"] for row in outputs}) == len(outputs),
            "missing or duplicate artifact outputs")
    require(all(Path(row["path"]).parent == path.parent for row in outputs),
            "artifact outputs must share their manifest directory")
    published = completion(path, outputs)
    by_name = {Path(row["path"]).name: row for row in outputs}
    stem = path.name.removesuffix(".manifest.json")

    def output(suffix):
        name = f"{stem}.{suffix}"
        require(name in by_name, f"missing completed artifact output: {name}")
        return by_name[name]

    wasm, raw = output("wasm"), output("raw.wasm")
    require(value.get("wasmSha256") == wasm["sha256"]
            and build.get("raw_wasm_sha256") == raw["sha256"], "Wasm role/hash mismatch")
    compat = build.get("compatibility", {})
    require(isinstance(compat, dict) and compat.get("status") in ("approved", "candidate"),
            "missing build compatibility provenance")
    require(candidate or compat["status"] == "approved", f"build uses unapproved candidate identities: {path}")
    aliases = validate_aliases(compat.get("aliases"))
    require(compat.get("aliases_sha256") == hashlib.sha256(canonical_bytes(aliases)).hexdigest(),
            "build alias payload hash mismatch")
    target = build.get("target")
    require(target in ("wasm32-unknown-unknown", "wasm64-unknown-unknown"), "unsupported target")
    context = compat.get("context")
    require(isinstance(context, str) and HEX.fullmatch(context), "missing exact build context")
    inventories = [validate_inventory(load_document(output(suffix)["path"]), aliases,
                                      context=context, target=target)
                   for suffix in ("raw.policies.json", "policies.json")]
    require(inventories[0] == inventories[1], "raw/prepared policy inventories differ")
    memory = load_document(output("memory.json")["path"])
    require(all(key in memory for key in GEOMETRY), "missing target geometry facts")
    sources = value.get("sources")
    require(isinstance(sources, list) and sources and all(isinstance(row, dict) for row in sources),
            "missing frozen source closure")
    require(len({row.get("path") for row in sources}) == len(sources), "duplicate source inputs")
    configuration = {"package": value.get("package"), "library": build.get("library"),
                     "target": target, "features": sorted(value.get("features", [])),
                     "geometry": {key: memory[key] for key in GEOMETRY}}
    require(configuration["package"] == build.get("package")
            and configuration["features"] == sorted(build.get("features", [])),
            "package/features disagree with build receipt")
    receipt = {"manifest": record(path), "completion": published, "wasm": wasm, "raw_wasm": raw,
               "configuration": configuration, "policies": inventories[0], "aliases": aliases,
               "context": context, "sources": sources, "compatibility_status": compat["status"]}
    if include_rustflags:
        flags = build.get("rustflags", [])
        require(isinstance(flags, list) and all(isinstance(flag, str) for flag in flags),
                f"invalid recorded Rust flags: {path}")
        receipt["rustflags"] = flags
    return receipt


def by_scope(inventory):
    rows = inventory["entries"]
    result = {row["scope"]: row for row in rows}
    require(len(rows) == len(result), "one exact policy per scope is required")
    require(all(eligible_scope(scope) for scope in result), "ineligible SDK policy scope")
    return result


def preflight(baseline_path, candidate_path):
    result, remaps = {}, {}
    for role, path in (("baseline", baseline_path), ("candidate", candidate_path)):
        artifact = artifact_manifest(path, include_rustflags=True)
        scope = f"compiler/{artifact['configuration']['target']}"
        policy = by_scope(artifact["policies"])[scope]
        result[role] = {"manifest": artifact["manifest"]["path"],
                        "wasm_sha256": artifact["wasm"]["sha256"],
                        "compiler": {key: policy[key] for key in ("scope", "identity", "raw")}}
        remaps[role] = [flag for flag in artifact["rustflags"] if flag.startswith("--remap-path-prefix=")]

    baseline, candidate = result["baseline"]["compiler"], result["candidate"]["compiler"]
    if baseline["scope"] != candidate["scope"]:
        result.update(status="target-mismatch", next_check="Build the candidate for the installed Wasm target.")
    elif baseline["identity"] != candidate["identity"]:
        result.update(status="compiler-policy-mismatch", next_check=(
            "Compare recorded path remaps, Rust flags, pinned toolchains and SDK dependency closures. "
            "For a path-only change, rebuild the candidate at the original build paths."
        ))
    else:
        result.update(status="compiler-policy-match", next_check=(
            "If the root changed, check that the candidate declares the installed root as a predecessor. "
            "Rehearse KEEP with populated state."
        ))
    if remaps["baseline"] != remaps["candidate"]:
        result["path_remaps"] = remaps
    return result


def plan(baseline_path, candidate_path, output_path):
    baseline = artifact_manifest(baseline_path)
    candidate = artifact_manifest(candidate_path)
    require(baseline["configuration"] == candidate["configuration"],
            "package, target, features or persisted geometry changed")
    old, new = by_scope(baseline["policies"]), by_scope(candidate["policies"])
    require(old.keys() == new.keys(), "policy scopes changed; unknown scopes cannot be aliased")
    changed = []
    for scope, row in sorted(new.items()):
        if row["identity"] != old[scope]["identity"]:
            require(row["identity"] == row["raw"], "cannot reinterpret an already approved identity")
            changed.append(dict(row, identity=old[scope]["identity"]))
    require(changed, "no new SDK policy aliases require qualification")
    aliases = merge_aliases(candidate["aliases"], {"format": EMPTY_ALIASES["format"], "entries": changed})
    output = fresh_output(output_path)
    alias_record = write_new(output / "aliases.json", aliases)
    review = {"format": "cdk-rsx-compat-review-v1", "reviewer": "", "common_class_invariant": False,
              "scopes": [dict(row, unchanged_read_interpretation="", unchanged_write_interpretation="")
                         for row in changed]}
    write_new(output / "review-template.json", review)
    return write_new(output / "plan.json", {
        "format": "cdk-rsx-compat-plan-v1", "baseline": baseline, "candidate": candidate,
        "aliases": alias_record, "changes": changed})


def load_plan(path):
    value = document(path, "cdk-rsx-compat-plan-v1")
    aliases = validate_aliases(load_document(checked(value["aliases"])["path"]))
    for key in ("baseline", "candidate"):
        saved = value[key]
        checked(saved["manifest"])
        require(artifact_manifest(saved["manifest"]["path"]) == saved, f"changed planned {key} build")
    old, new = by_scope(value["baseline"]["policies"]), by_scope(value["candidate"]["policies"])
    require(old.keys() == new.keys()
            and value["baseline"]["configuration"] == value["candidate"]["configuration"],
            "plan changed scopes or configuration")
    expected = [dict(row, identity=old[scope]["identity"]) for scope, row in sorted(new.items())
                if row["identity"] != old[scope]["identity"]]
    require(value["changes"] == expected and expected, "plan's scoped policy mapping changed")
    require(aliases == merge_aliases(value["candidate"]["aliases"],
                                    {"format": EMPTY_ALIASES["format"], "entries": expected}),
            "plan alias payload is not exact")
    return value


def candidate_matches_plan(candidate, planned):
    require(candidate["compatibility_status"] == "candidate", "rebuilt artifact must be provisional")
    require(candidate["configuration"] == planned["candidate"]["configuration"], "candidate configuration changed")
    source_rows = {row["path"]: row for row in planned["candidate"]["sources"]}
    source_rows[planned["aliases"]["path"]] = planned["aliases"]
    require({row["path"]: row for row in candidate["sources"]} == source_rows,
            "candidate source closure differs from plan plus exact staged aliases")
    old = by_scope(planned["baseline"]["policies"])
    raw = by_scope(planned["candidate"]["policies"])
    built = by_scope(candidate["policies"])
    require(old.keys() == raw.keys() == built.keys(), "rebuilt policy scopes changed")
    require(candidate["aliases"] == validate_aliases(load_document(planned["aliases"]["path"])),
            "candidate did not compile the exact plan alias payload")
    for scope, row in built.items():
        require((row["raw"], row["context"]) == (raw[scope]["raw"], raw[scope]["context"])
                and row["identity"] == old[scope]["identity"], f"unqualified rebuilt policy: {scope}")
    require(candidate["wasm"]["sha256"] != planned["baseline"]["wasm"]["sha256"],
            "qualification must use distinct old/new executables")


def companion_matches(role, companion, candidate, planned):
    require(companion["configuration"] == planned["baseline"]["configuration"],
            f"{role} fixture changed package/target/features/geometry")
    expected = planned["candidate"]["policies"] if role == "unqualified" else candidate["policies"]
    require(companion["policies"] == expected,
            f"{role} probe must preserve its declared SDK policy inventory")


def pinned_inputs(items, base):
    require(isinstance(items, list) and items, "suite needs pinned source/runner/helper inputs")
    rows = []
    for item in items:
        if isinstance(item, str):
            rows.append(record(Path(base) / item))
        else:
            rows.append(checked(item, base))
    require(len({row["path"] for row in rows}) == len(rows), "duplicate suite input")
    return rows


def expand(argv, substitutions):
    require(isinstance(argv, list) and argv and all(isinstance(arg, str) and arg for arg in argv),
            "commands must be nonempty argv arrays")
    return [arg.format_map(substitutions) for arg in argv]


def execute(argv, cwd, log):
    with Path(log).open("xb") as output:
        output.write(("+ " + shlex.join(argv) + "\n").encode())
        output.flush()
        with subprocess.Popen(argv, cwd=cwd, stdout=output, stderr=subprocess.STDOUT,
                              start_new_session=True) as child:
            try:
                status = child.wait()
            except BaseException:
                try:
                    os.killpg(child.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                child.wait()
                raise
    require(status == 0, f"gate exited {status}; see {log}")


def source_guard(rows):
    return [checked(row) for row in rows]


def qualification_inputs(planned, suite, suite_path):
    rows = pinned_inputs(suite.get("inputs"), suite_path.parent)
    rows.append(checked(suite.get("server"), suite_path.parent))
    rows += [record(suite_path), record(Path(__file__)), record(TOOLS / "compatibility.py")]
    rows += source_guard(planned["baseline"]["sources"])
    rows += source_guard(planned["candidate"]["sources"])
    explicit = {row["path"] for row in rows}
    cwd = (suite_path.parent / suite.get("cwd", ".")).resolve(strict=True)
    commands = [suite.get("candidate_build"), *[gate.get("argv") for kind in ("native", "ic")
                                               for gate in suite.get(kind, [])]]
    for argv in commands:
        require(isinstance(argv, list) and argv and isinstance(argv[0], str), "invalid suite command")
        executable = shutil.which(argv[0]) if "/" not in argv[0] else str(cwd / argv[0])
        require(executable is not None, f"suite executable unavailable: {argv[0]}")
        rows.append(record(executable))
        # Script/helper imports remain explicitly declared by the suite author.
        for argument in argv[1:]:
            if "{" not in argument and Path(argument).suffix in (".py", ".sh", ".js", ".mjs"):
                require(str((cwd / argument).resolve(strict=True)) in explicit,
                        f"suite runner must be a pinned input: {argument}")
    return sorted({row["path"]: row for row in rows}.values(), key=lambda row: row["path"])


def canonical_builder(argv, inputs):
    require(len(argv) > 1, "candidate build must directly invoke canonical build-app.py")
    # The candidate SDK may be a frozen worktree at a different absolute path.
    path = Path(argv[1]).resolve(strict=True)
    require(path.name == "build-app.py" and sha256_file(path) == sha256_file(TOOLS / path.name),
            "candidate build is not the current canonical builder")
    pinned = {row["path"] for row in inputs}
    require(str(path) in pinned, "candidate builder must be a pinned suite input")
    helper = path.with_name("compatibility.py")
    require(str(helper.resolve()) in pinned and sha256_file(helper) == sha256_file(TOOLS / helper.name),
            "candidate compatibility helper must match the canonical helper and be pinned")
    require("--offline" in argv and "--locked" in argv and "--compatibility-candidate" in argv,
            "candidate build needs --offline --locked --compatibility-candidate")


def suite_gates(suite):
    native, ic = suite.get("native"), suite.get("ic")
    require(isinstance(native, list) and native and isinstance(ic, list) and ic,
            "explicit nonempty native and IC gate lists are required")
    require(all(isinstance(gate, dict) and isinstance(gate.get("name"), str) and gate["name"]
                and isinstance(gate.get("contract"), str) and gate["contract"].strip()
                and isinstance(gate.get("argv"), list)
                and all(isinstance(arg, str) and arg for arg in gate["argv"])
                for gate in native + ic), "each gate needs argv, name and reviewed meaning contract")
    require(len({gate["name"] for gate in native + ic}) == len(native + ic), "duplicate gate names")
    coverage = set()
    for gate in native:
        role = gate.get("role")
        require(role in ("baseline", "candidate", "pair"), "native gate needs baseline/candidate/pair role")
        coverage.update(("baseline", "candidate") if role == "pair" else (role,))
        for name in (("baseline", "candidate") if role == "pair" else (role,)):
            require(any("{" + name + "_manifest}" in arg for arg in gate["argv"]),
                    f"native {name} gate must consume its planned manifest")
    require(coverage == {"baseline", "candidate"}, "native gates must cover old and new sources")
    for gate in ic:
        require(all(any("{" + key + "}" in arg for arg in gate["argv"])
                    for key in ("baseline_wasm", "candidate_wasm", "result")),
                "IC gate must consume old/new artifacts and write a fresh result")
    return native, ic


def lifecycle(path, baseline, candidate, target, artifacts, server):
    value = document(path, "cdk-rsx-compat-lifecycle-v1")
    require(value.get("target") == target
            and value.get("baseline_sha256") == baseline["sha256"]
            and value.get("candidate_sha256") == candidate["sha256"], "lifecycle artifact/target mismatch")
    require(checked(value.get("server")) == server, "lifecycle server differs from pinned suite")
    checks = value.get("checks", {})
    require(set(checks) == set(CHECKS) and all(checks[key] is True for key in CHECKS),
            "missing, unknown or failed lifecycle checks")
    roles = value.get("artifacts", {})
    require(set(roles) == set(ROLES), "lifecycle needs all exact artifact roles")
    for role in ROLES:
        require(checked(roles[role]) == artifacts[role], f"lifecycle {role} artifact mismatch")
    stages = value.get("stages")
    require(isinstance(stages, list) and stages and all(isinstance(row, dict) for row in stages),
            "lifecycle needs detailed stage evidence")
    sequence = [row.get("stage") for row in stages]
    require(all(name in sequence for name in ("old_state_populated", "forward_keep", "fresh_writes", "reverse_keep"))
            and [sequence.index(name) for name in CHECKS[:4]] == sorted(sequence.index(name) for name in CHECKS[:4]),
            "lifecycle must populate old, KEEP new, write new, then KEEP old")
    for stage, artifact in zip(CHECKS[:4], (baseline, candidate, candidate, baseline)):
        require(stages[sequence.index(stage)].get("sha256") == artifact["sha256"],
                f"lifecycle {stage} used the wrong executable")
    return value


def run_qualification(plan_path, suite_path, output_path):
    planned = load_plan(plan_path)
    suite_path = Path(suite_path).resolve(strict=True)
    suite = document(suite_path, "cdk-rsx-compat-suite-v1")
    inputs = qualification_inputs(planned, suite, suite_path)
    server = checked(suite["server"], suite_path.parent)
    native, ic = suite_gates(suite)
    companions = {}
    for role in ROLES[2:]:
        name = suite.get("artifacts", {}).get(role)
        require(isinstance(name, str), f"missing {role} artifact manifest")
        companion = artifact_manifest(Path(suite_path.parent) / name, candidate=True)
        require(companion["configuration"] == planned["baseline"]["configuration"],
                f"{role} fixture changed package/target/features/geometry")
        companions[role] = companion
    output = fresh_output(output_path)
    report = {"format": "cdk-rsx-compat-qualification-v1", "status": "failed", "output": str(output),
              "plan": record(plan_path), "suite": record(suite_path), "aliases": planned["aliases"],
              "changes": planned["changes"], "server": server,
              "inputs": inputs, "gates": [], "companions": companions}
    try:
        substitutions = {"aliases": planned["aliases"]["path"], "output": str(output),
                         "baseline_manifest": planned["baseline"]["manifest"]["path"],
                         "baseline_wasm": planned["baseline"]["wasm"]["path"]}
        build_argv = expand(suite.get("candidate_build"), substitutions)
        canonical_builder(build_argv, inputs)
        alias_index = build_argv.index("--compatibility-candidate")
        require(alias_index + 1 < len(build_argv) and Path(build_argv[alias_index + 1]).resolve()
                == Path(planned["aliases"]["path"]), "candidate builder must use exact plan aliases")
        cwd = (suite_path.parent / suite.get("cwd", ".")).resolve(strict=True)
        log = output / "candidate-build.log"
        execute(build_argv, cwd, log)
        report["build"] = {"argv": build_argv, "log": record(log)}
        candidate_path = suite["candidate_manifest"].format_map(substitutions)
        candidate = artifact_manifest(Path(suite_path.parent) / candidate_path, candidate=True)
        candidate_matches_plan(candidate, planned)
        report["candidate"] = candidate
        for role, companion in companions.items():
            companion_matches(role, companion, candidate, planned)
        artifacts = {"baseline": planned["baseline"]["wasm"], "candidate": candidate["wasm"],
                     **{role: value["wasm"] for role, value in companions.items()}}
        require(len({artifacts[role]["sha256"] for role in ROLES[:5]}) == 5,
                "layout/meaning/unqualified probes must be distinct old/new fixture artifacts")
        report["artifacts"] = artifacts
        substitutions.update(candidate_manifest=candidate["manifest"]["path"], candidate_wasm=candidate["wasm"]["path"])
        for kind, gates in (("native", native), ("ic", ic)):
            for index, gate in enumerate(gates):
                stem = f"{kind}-{index}"
                result = output / f"{stem}.json"
                substitutions["result"] = str(result)
                argv = expand(gate["argv"], substitutions)
                log = output / f"{stem}.log"
                execute(argv, cwd, log)
                evidence = {"kind": kind, "name": gate["name"], "contract": gate["contract"],
                            "role": gate.get("role"), "argv": argv, "log": record(log)}
                if kind == "ic":
                    lifecycle(result, artifacts["baseline"], artifacts["candidate"],
                              candidate["configuration"]["target"], artifacts, server)
                    evidence["result"] = record(result)
                report["gates"].append(evidence)
        source_guard(inputs)
        load_plan(plan_path)
        require(artifact_manifest(candidate["manifest"]["path"], candidate=True) == candidate,
                "candidate artifacts changed during gates")
        for role, companion in companions.items():
            require(artifact_manifest(companion["manifest"]["path"], candidate=True) == companion,
                    f"{role} artifacts changed during gates")
        report["status"] = "passed"
    except BaseException as error:
        report["error"] = str(error)
        write_new(output / "qualification.json", report)
        raise
    return write_new(output / "qualification.json", report)


def verify_qualification(path):
    report = document(path, "cdk-rsx-compat-qualification-v1")
    require(report.get("status") == "passed", "qualification did not pass")
    planned = load_plan(checked(report["plan"])["path"])
    suite_path = Path(checked(report["suite"])["path"])
    suite = document(suite_path, "cdk-rsx-compat-suite-v1")
    native, ic = suite_gates(suite)
    checked(report["aliases"])
    require(report["aliases"] == planned["aliases"], "qualification aliases differ from plan")
    require(report["changes"] == planned["changes"], "qualification scope claims differ from plan")
    require(report["inputs"] == qualification_inputs(planned, suite, suite_path),
            "qualification input obligations were changed or dropped")
    require(report["server"] == checked(suite["server"], suite_path.parent), "qualification server changed")
    source_guard(report["inputs"])
    checked(report["build"]["log"])
    candidate = artifact_manifest(report["candidate"]["manifest"]["path"], candidate=True)
    require(candidate == report["candidate"], "tested candidate changed")
    candidate_matches_plan(candidate, planned)
    require(set(report["companions"]) == set(ROLES[2:]), "missing negative fixture manifests")
    for role, companion in report["companions"].items():
        require((suite_path.parent / suite["artifacts"][role]).resolve()
                == Path(companion["manifest"]["path"]), "negative fixture differs from reviewed suite")
        require(artifact_manifest(companion["manifest"]["path"], candidate=True) == companion,
                f"tested {role} fixture changed")
        companion_matches(role, companion, candidate, planned)
        require(report["artifacts"][role] == companion["wasm"], "negative artifact role mismatch")
    require(report["artifacts"]["baseline"] == planned["baseline"]["wasm"]
            and report["artifacts"]["candidate"] == candidate["wasm"], "tested old/new artifacts changed")
    require(set(report["artifacts"]) == set(ROLES)
            and len({report["artifacts"][role]["sha256"] for role in ROLES[:5]}) == 5,
            "qualification roles do not identify distinct fixtures")
    substitutions = {"aliases": planned["aliases"]["path"], "output": report["output"],
                     "baseline_manifest": planned["baseline"]["manifest"]["path"],
                     "baseline_wasm": planned["baseline"]["wasm"]["path"]}
    build_argv = expand(suite["candidate_build"], substitutions)
    canonical_builder(build_argv, report["inputs"])
    require(report["build"]["argv"] == build_argv, "candidate command differs from reviewed suite")
    require((suite_path.parent / suite["candidate_manifest"].format_map(substitutions)).resolve()
            == Path(candidate["manifest"]["path"]), "tested candidate differs from suite output")
    substitutions.update(candidate_manifest=candidate["manifest"]["path"], candidate_wasm=candidate["wasm"]["path"])
    expected = [(kind, index, gate) for kind, gates in (("native", native), ("ic", ic))
                for index, gate in enumerate(gates)]
    require(len(report["gates"]) == len(expected), "suite gates were dropped or added")
    for gate, (kind, index, declared) in zip(report["gates"], expected):
        result_path = Path(report["output"]) / f"{kind}-{index}.json"
        substitutions["result"] = str(result_path)
        require((gate["kind"], gate["name"], gate["contract"], gate.get("role"), gate["argv"])
                == (kind, declared["name"], declared["contract"], declared.get("role"),
                    expand(declared["argv"], substitutions)), "gate differs from reviewed suite")
        checked(gate["log"])
        if kind == "ic":
            require(Path(gate["result"]["path"]) == result_path, "lifecycle result role changed")
            lifecycle(checked(gate["result"])["path"], planned["baseline"]["wasm"], candidate["wasm"],
                      candidate["configuration"]["target"], report["artifacts"], report["server"])
    return report, planned


def review_document(path, changes):
    review = document(path, "cdk-rsx-compat-review-v1")
    require(isinstance(review.get("reviewer"), str) and review["reviewer"].strip()
            and review.get("common_class_invariant") is True, "explicit reviewed common-class invariant required")
    rows = review.get("scopes")
    require(isinstance(rows, list) and len(rows) == len(changes), "review must cover every changed scope exactly")
    for row, expected in zip(rows, changes):
        require(all(row.get(key) == value for key, value in expected.items()), "review scope binding changed")
        require(all(isinstance(row.get(key), str) and row[key].strip()
                    for key in ("unchanged_read_interpretation", "unchanged_write_interpretation")),
                "each scope needs unchanged read/write interpretation statements")
    return review


@contextmanager
def registry_lock(path):
    spec = importlib.util.spec_from_file_location("canonical_builder", TOOLS / "build-app.py")
    builder = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(builder)
    with builder.locked([path.with_name(path.name + ".lock")]):
        yield


def immutable_copy(directory, kind, data):
    digest = hashlib.sha256(data).hexdigest()
    path = directory / f"{digest}.{kind}.json"
    if path.exists():
        require(path.read_bytes() == data, f"conflicting immutable record: {path}")
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("xb") as output:
            output.write(data)
    return path


def approve(qualification_path, review_path, registry_path):
    qualification_pin, review_pin = record(qualification_path), record(review_path)
    report, planned = verify_qualification(qualification_path)
    review_document(review_path, planned["changes"])
    registry = Path(registry_path).resolve()
    registry.parent.mkdir(parents=True, exist_ok=True)
    with registry_lock(registry):
        current = document(registry, "cdk-rsx-compat-registry-v1") if registry.exists() else {
            "format": "cdk-rsx-compat-registry-v1", "qualifications": []}
        prior = load_registry(registry)[0] if registry.exists() else EMPTY_ALIASES
        aliases = validate_aliases(load_document(planned["aliases"]["path"]))
        merge_aliases(prior, aliases)  # Conflict check before publishing anything active.
        # Recheck after taking the publication lock, including the review itself.
        verify_qualification(qualification_path)
        review_document(review_path, planned["changes"])
        checked(qualification_pin)
        checked(review_pin)
        directory = registry.parent / "records"
        alias_path = immutable_copy(directory, "aliases", canonical_bytes(aliases))
        report_path = immutable_copy(directory, "qualification", Path(qualification_path).read_bytes())
        review_copy = immutable_copy(directory, "review", Path(review_path).read_bytes())
        approval = {"format": "cdk-rsx-compat-approval-v1", "status": "approved",
                    "aliases_sha256": sha256_file(alias_path),
                    "qualification": dict(record(report_path), path=report_path.name),
                    "review": dict(record(review_copy), path=review_copy.name), "artifacts": {
                        "baseline_sha256": report["artifacts"]["baseline"]["sha256"],
                        "candidate_sha256": report["artifacts"]["candidate"]["sha256"],
                        "target": report["candidate"]["configuration"]["target"]},
                    "evidence": [report["plan"], report["suite"], report["build"]["log"],
                                 *[row[key] for row in report["gates"] for key in ("log", "result") if key in row]]}
        approval_path = immutable_copy(directory, "approval", canonical_bytes(approval))
        row = {"aliases": str(alias_path.relative_to(registry.parent)), "sha256": sha256_file(alias_path),
               "approval": str(approval_path.relative_to(registry.parent)), "approval_sha256": sha256_file(approval_path)}
        if row not in current["qualifications"]:
            current["qualifications"].append(row)
        temporary = registry.with_name(registry.name + f".{os.getpid()}.tmp")
        try:
            with temporary.open("xb") as output:
                output.write(canonical_bytes(current))
                output.flush()
                os.fsync(output.fileno())
            load_registry(temporary)
            temporary.replace(registry)  # The only activation, always last.
        finally:
            temporary.unlink(missing_ok=True)
    return record(registry)


def verify_registry(path):
    aliases, _ = load_registry(path)
    registry = document(path, "cdk-rsx-compat-registry-v1")
    for row in registry["qualifications"]:
        approval_path = Path(path).resolve().parent / row["approval"]
        approval = document(approval_path, "cdk-rsx-compat-approval-v1")
        # A portable approval is a reviewed, immutable attestation. Reopening
        # original run artifacts belongs to verify --qualification, not builds.
        report = document(checked(approval["qualification"], approval_path.parent)["path"],
                          "cdk-rsx-compat-qualification-v1")
        review_document(checked(approval["review"], approval_path.parent)["path"], report["changes"])
        require(report["status"] == "passed" and report["aliases"]["sha256"] == row["sha256"],
                "approval does not bind the tested alias payload")
        require(approval["artifacts"]["baseline_sha256"] == report["artifacts"]["baseline"]["sha256"]
                and approval["artifacts"]["candidate_sha256"] == report["artifacts"]["candidate"]["sha256"],
                "approval artifact binding changed")
    return aliases


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    item = commands.add_parser("preflight", help="compare compiler policies in two completed build receipts")
    item.add_argument("--baseline", required=True)
    item.add_argument("--candidate", required=True)
    item = commands.add_parser("plan")
    item.add_argument("--baseline", required=True)
    item.add_argument("--candidate", required=True)
    item.add_argument("--output", required=True)
    item = commands.add_parser("run")
    item.add_argument("--plan", required=True)
    item.add_argument("--suite", required=True)
    item.add_argument("--output", required=True)
    item = commands.add_parser("approve")
    item.add_argument("--qualification", required=True)
    item.add_argument("--review", required=True)
    item.add_argument("--registry", required=True)
    item = commands.add_parser("verify")
    choice = item.add_mutually_exclusive_group(required=True)
    choice.add_argument("--qualification")
    choice.add_argument("--registry")
    choice.add_argument("--plan")
    args = parser.parse_args(argv)
    try:
        if args.command == "preflight":
            result = preflight(args.baseline, args.candidate)
            print(json.dumps(result, indent=2))
            return 0 if result["status"] == "compiler-policy-match" else 1
        if args.command == "plan":
            result = plan(args.baseline, args.candidate, args.output)
        elif args.command == "run":
            result = run_qualification(args.plan, args.suite, args.output)
        elif args.command == "approve":
            result = approve(args.qualification, args.review, args.registry)
        elif args.registry:
            result = {"verified": str(Path(args.registry).resolve()),
                      "entries": len(verify_registry(args.registry)["entries"])}
        elif args.plan:
            result = {"verified": str(Path(args.plan).resolve()),
                      "changed_scopes": len(load_plan(args.plan)["changes"])}
        else:
            result = {"verified": str(Path(args.qualification).resolve()),
                      "gates": len(verify_qualification(args.qualification)[0]["gates"])}
        print(json.dumps(result, sort_keys=True))
        return 0
    except (ValueError, OSError, KeyError, TypeError) as error:
        if args.command == "preflight":
            print(f"KEEP preflight rejected: {error}", file=sys.stderr)
            return 2
        print(f"compatibility qualification rejected: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
