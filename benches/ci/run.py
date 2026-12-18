#!/usr/bin/env python3
"""Build and run one bounded IC benchmark lane; never substitute native timing."""
import argparse
import hashlib
import importlib.util
import json
import os
import re
from pathlib import Path
import subprocess
import sys
import time
import tomllib

HERE = Path(__file__).resolve().parent
CONFIG = json.loads((HERE / "config.json").read_text())
REPOSITORY_ROOT = HERE.parents[1]
if str(REPOSITORY_ROOT / "tools") not in sys.path:
    sys.path.insert(0, str(REPOSITORY_ROOT / "tools"))
import impact as impact_tools
import results as result_tools



def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def fingerprint(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def clean_work(value):
    """Counters and storage geometry are costs, not the logical-work oracle."""
    if isinstance(value, dict):
        return {k: clean_work(v) for k, v in value.items() if k not in {
            "measurement", "body_instructions", "prelude_instructions", "check_instructions",
            "entry_counter", "end_counter", "warmup_instructions", "temporary_blocks",
            "scratch_bytes", "capacity_bytes", "allocated_bytes"}}
    if isinstance(value, list):
        return [clean_work(v) for v in value]
    return value


def metric_row(identifier, work, **metrics):
    return {"id": identifier, "workSha256": fingerprint(clean_work(work)),
            "metrics": {k: str(v) for k, v in metrics.items() if v is not None}}


def normalized(suite, output):
    if suite == "heavy16":
        data = json.loads((output / "heavy16-audit.json").read_text())
        if data["status"] != "PASS":
            raise ValueError("Heavy16 audit did not pass")
        latency = data["workflow_latency_millis"]
        # Compare actual owner outputs per cell as well as fleet totals.
        work = {**data["exact_work"], "ledgerResults": data["ledger_results"]}
        return [metric_row("heavy16", work,
            instructions=data["complete"]["replicated"]["instructions"],
            heapPageInstructions=data["complete"]["replicated"]["pageAccessInstructions"],
            heapCapacityBytes=data["memory_after_drain"]["wasm_memory_size"],
            stableCapacityBytes=data["memory_after_drain"]["stable_memory_size"],
            simulatedMillis=data["complete_millis"],
            workflowLatencyP95Millis=latency["p95"],
            physicalCalls=data["physical_calls"])], work
    data = json.loads((output / ("result.json" if suite == "collections" else "results.json")).read_text())
    if data["status"] != "PASS":
        raise ValueError(f"{suite} returned partial or failed measurements")
    rows = []
    if suite == "collections":
        for setup in data.get("setup", []):
            if "populationInstructions" not in setup:
                continue
            memory = setup["populated"]["status"]["memory_metrics"]
            rows.append(metric_row("population/" + setup["label"],
                {"entries": setup["entries"], "sourceEdgeSha256": setup["sourceEdgeSha256"],
                 "physicalUpdates": setup["replicatedPopulationCalls"]},
                instructions=setup["populationInstructions"],
                heapCapacityBytes=memory["wasm_memory_size"], stableCapacityBytes=memory["stable_memory_size"]))
        for row in data["rows"]:
            identifier = f"{row['layout']}/{row['shape']}/{row['name']}"
            # Mixed rows have two real updates per logical step. Keep that
            # population distinct from one-update lookup and BFS rows.
            work = {k: row.get(k) for k in ("inputs", "replies", "samples", "budgetPerCall",
                    "logicalQueriesPerCall", "logicalMutationsPerStep", "logicalLookupsPerStep", "physicalUpdatesPerStep")}
            metrics = {"instructions": row["instructions"]["mean"]}
            if "heapPageInstructions" in row:
                metrics["heapPageInstructions"] = row["heapPageInstructions"]["mean"]
            rows.append(metric_row(identifier, work, **metrics))
        return rows, {"samples": data["samples"], "vertices": data["vertices"], "protocol": data["protocol"]}
    for result in data["results"]:
        if result["status"] != "measured" or len(result["samples"]) != CONFIG[suite]["samples"]:
            raise ValueError(f"Missing actual {suite} samples")
        row = result["row"]
        identifier = (f"{row['case_id']}/{row['message_len']}B/N{row['batch']}" if suite == "crypto" else
                      f"{row['name']}/{row['direction']}/N{row['batch']}/{row['buffer']}")
        for index, sample in enumerate(result["samples"]):
            if not sample["ok"] or not sample["reply"]["ok"]:
                raise ValueError("Unsuccessful sample cannot be compared")
            logical_reply = sample["reply"] if suite == "crypto" else {
                key: value for key, value in sample["reply"].items() if key != "written"}
            rows.append(metric_row(f"{identifier}/sample{index + 1}",
                {"row": row, "reply": logical_reply},
                instructions=sample["endpoint"]["instructions"],
                heapPageInstructions=sample["endpoint"].get("pageAccessInstructions", sample["endpoint"].get("heapPageInstructions")),
                heapCapacityBytes=result["footprintAfter"]["heap_capacity_bytes"],
                outputBytes=None if suite == "crypto" else sample["reply"]["written"][0]))
    return rows, {"plannedRows": data["plannedRows"], "measuredRows": data["measuredRows"]}


def workload_inputs(source, suite, measurement_root=None):
    """Logical paths and physical files for fixtures and the measurement harness."""
    host = source if measurement_root is None else measurement_root
    roots = {"heavy16": ["benches/rrt/canister/src"],
             "crypto": ["benches/crypto/api/src", "benches/crypto/cases/src", "benches/crypto/canister/src"],
             "compression": ["benches/compression/canister/src", "benches/compression/oracle/src"],
             "collections": ["benches/minima-graph/src"]}[suite]
    harnesses = {"heavy16": ["benches/rrt/host", "benches/rrt/support", "benches/rrt/tools"],
                 "crypto": ["benches/crypto"], "compression": ["benches/compression"],
                 "collections": ["benches/minima-graph"]}[suite]
    fixtures = {path.relative_to(source).as_posix(): path for name in roots for path in (source / name).rglob("*")
                if path.is_file() and path.suffix in {".rs", ".c", ".h", ".bin", ".hex", ".json", ".kat"}}
    if suite == "heavy16" and (source / HEAVY16_MANIFEST).is_file():
        fixtures[HEAVY16_MANIFEST] = source / HEAVY16_MANIFEST
    if suite == "crypto":
        vector = "cdk-rsx/crates/crypto/lean-xmss/tests/vectors/known.kat"
        if (source / vector).is_file():
            fixtures[vector] = source / vector
    files = set()
    for name in [*harnesses, "tests/pocketic"]:
        files.update(path for path in (host / name).glob("*")
                     if path.suffix in {".mjs", ".py"} and path.is_file())
    # These entrypoints run standalone correctness checks. Benchmarks import
    # the shared PocketIC helpers, which still contribute to the fingerprint.
    files.difference_update(host / "tests/pocketic" / name
                            for name in ("sdk-lifecycle.mjs", "candid-lifecycle.mjs"))
    if suite != "heavy16":
        for name in ("benches/minima-graph/measurement.mjs", "benches/minima-graph/artifacts.mjs",
                     "benches/minima/measurement.mjs", "benches/minima/pic-http.mjs",
                     "benches/minima/run.mjs", "benches/minima-papers/profile.mjs"):
            path = host / name
            if path.is_file():
                files.add(path)
    if suite == "compression" and (host / "benches/crypto/profile.mjs").is_file():
        files.add(host / "benches/crypto/profile.mjs")
    for name in (["tests/pocketic", "benches/rrt"] if suite == "heavy16" else ["tests/pocketic"]):
        for manifest in ("package.json", "package-lock.json"):
            path = host / name / manifest
            if path.is_file():
                files.add(path)
    return fixtures | {path.relative_to(host).as_posix(): path for path in files}


def workload_files(source, suite):
    """Functional inputs for the planner, including when it reads older revisions."""
    return set(workload_inputs(source, suite).values())


def changed_files(source, base):
    """Both removed paths and local additions affect coverage admission."""
    changed = subprocess.check_output(
        ["git", "diff", "--no-renames", "--name-only", "-z", base, "--"], cwd=source).decode().split("\0")
    changed += subprocess.check_output(
        ["git", "ls-files", "--others", "--exclude-standard", "-z"], cwd=source).decode().split("\0")
    return sorted(set(filter(None, changed)))


CRYPTO_ROOT = "cdk-rsx/crates/crypto/"
PQ_MODULES = ("keccak", "lean_sphincs", "mldsa", "pq_verify", "xwing")
KECCAK_CASES = {"keccak256-simd2-fixed", "shake128-840-simd2-fixed", "shake256-64-simd2-fixed"}
PQ_CASES = {
    "lean-sphincs": {"lean-sphincs.verify.paired"},
    "lean-xmss": {"lean-xmss.verify.paired"},
    "mldsa": {"mldsa44.verify.fresh.paired", "mldsa44.verify.one-key.paired"},
    "slhdsa": {"slhdsa-shake-128s.verify.paired"},
    "xwing": {"xwing.encapsulate", "xwing.decapsulate"},
}


def crypto_uncovered(paths, options=None, *, new_crates=()):
    """Admit only implementation inputs with a matching case in the short screen.

    A multi-algorithm source or an unrecognized variant needs an explicit bounded
    case before its performance can be qualified. Native tests still run; unrelated
    screen timings cannot stand in for that missing measurement.
    """
    cases = set((options or CONFIG["crypto"])["cases"])
    exact = {"hash/src/sha256.rs": "sha256-optimized",
             "curves/src/ed25519.rs": "ed25519.verify"}
    missing = []
    prefix = CRYPTO_ROOT
    for path in paths:
        # Read old flattened paths as well when comparing the initial relocation.
        path = path.replace("cdk-rsx/ver1/crates/crypto/", prefix)
        if not path.startswith(prefix) or impact_tools.prose(path):
            continue
        relative = path.removeprefix(prefix)
        parts = Path(relative).parts
        if "tests" in parts or "benches" in parts or "docs" in parts:
            continue
        if parts[0] in PQ_CASES:
            # A new algorithm has no comparable base. Establish its own screen,
            # without granting all subsequent edits coverage by that screen.
            if parts[0] in new_crates and PQ_CASES[parts[0]] <= cases:
                continue
            if relative in {"lean-sphincs/src/verify.rs", "lean-sphincs/src/verify/paired.rs",
                            "lean-xmss/src/lib.rs", "mldsa/src/verify.rs", "mldsa/src/verify/scalar.rs",
                            "slhdsa/src/lib.rs", "xwing/src/lib.rs"} and PQ_CASES[parts[0]] <= cases:
                continue
        if relative in {"hash/src/keccak.rs", "hash/provenance/keccak-shake.json",
                        "hash/src/keccak/permutation.rs", "hash/src/keccak/sponge.rs",
                        "hash/src/keccak/tests.rs"} and KECCAK_CASES <= cases:
            continue
        case = exact.get(relative)
        if relative.startswith("vendor/blake3/"):
            case = "blake3-selected"
        if case not in cases:
            missing.append(path)
    return sorted(set(missing))


def hash_manifest(text):
    """Keep every setting except the package version and exact local hash version."""
    manifest = tomllib.loads(text)
    if isinstance(manifest["package"].get("version"), str):
        manifest["package"]["version"] = "<version>"
    dependency = manifest.get("dependencies", {}).get("cdk-rsx-crypto-hash")
    if (isinstance(dependency, dict) and dependency.get("path") == "../hash"
            and re.fullmatch(r"=\d+\.\d+\.\d+", dependency.get("version", ""))):
        dependency["version"] = "=<local>"
    return manifest


def outside_keccak(text):
    """A shared crate root requires identical non-Keccak code, including other controls."""
    return re.sub(
        r"^(?:pub )?mod keccak;\n|^pub use keccak::\{[\w, \n]+\};\n"
        r"|^    use sha3::digest::\{ExtendableOutput, XofReader\};\n"
        r"|^    pub use crate::keccak::keccak256;\n\n"
        r"|^    pub fn shake(?:128|256)\(input: &\[u8\], out: &mut \[u8\]\) \{\n(?:        [^\n]*\n)+    \}\n\n",
        "", text, flags=re.MULTILINE)


def require_crypto_coverage(source, base):
    changed = changed_files(source, base)
    existing = subprocess.check_output(
        ["git", "ls-tree", "--name-only", base, "--", CRYPTO_ROOT], cwd=source, text=True).splitlines()
    new_crates = PQ_CASES.keys() - {Path(path).name for path in existing}
    cases = set(CONFIG["crypto"]["cases"])
    cases.update(case for group in CONFIG["cryptoPq"] for case in group["cases"])
    missing = []
    for path in crypto_uncovered(changed, {"cases": cases}, new_crates=new_crates):
        relative = path.removeprefix(CRYPTO_ROOT)
        if relative in {f"{crate}/Cargo.toml" for crate in (
                "hash", "hpke", "batch", "ethereum", "lean-sphincs", "lean-xmss", "mldsa", "slhdsa")}:
            project = hash_manifest
        elif relative == "hash/src/lib.rs" and KECCAK_CASES <= cases:
            project = outside_keccak
        else:
            missing.append(path)
            continue
        old = subprocess.check_output(["git", "show", f"{base}:{path}"], cwd=source, text=True)
        if not (source / path).is_file() or project(old) != project((source / path).read_text()):
            missing.append(path)
    if missing:
        shown = ", ".join(missing[:8])
        extra = f" (+{len(missing) - 8} more)" if len(missing) > 8 else ""
        raise ValueError("Crypto performance coverage is blocked: add a matching bounded case for " + shown + extra)


def workload_digests(source, suite, measurement_root=None):
    # Preserve the exact first repository relocation, not arbitrary source edits.
    return {name: hashlib.sha256(path.read_bytes().replace(b"cdk-rsx/ver1", b"cdk-rsx")).hexdigest()
            for name, path in workload_inputs(source, suite, measurement_root).items()}


def workload_hash(source, suite, measurement_root=None):
    return fingerprint(workload_digests(source, suite, measurement_root))


HEAVY16_MANIFEST = "benches/rrt/canister/Cargo.toml"
HEAVY16_LEDGER = "benches/rrt/canister/src/ledger/mod.rs"
HEAVY16_NESTED = "benches/rrt/canister/src/ledger/nested/"
# Only this reviewed forward migration can compare unlike fixtures. The digest
# covers every changed file, including the complete optional owner subtree.
PREVIOUS_LEDGER = "cd3c9e535d8dd24025914aa5134d8129f4a5726b80bede43fdd66c7e5b35ffe9"
STORE_LEDGER = "74669e4eac7b8ffcb49d9285ad91eb84eb82b343f8e633ae3ded61c4dba6785c"
PREVIOUS_FILES = {
    HEAVY16_LEDGER: PREVIOUS_LEDGER,
    HEAVY16_MANIFEST: "afacbf629eeae208be2933cafe78c2d0f00b014861f5ccb1340a11041d331485",
    "benches/rrt/canister/src/ledger/selectors.rs": "c6860a9ea865dfbd03241f4052bf6053f4e61af0d8b6cfbbef54795127374029",
    "benches/rrt/canister/src/root/memory/mod.rs": "1ffdb73329a368057e45cb0fa4f1ec79532c3f4f366d738baf81d2df6925986e",
}
OWNER_FILES_SHA256 = "b8596afc2d8ca2d741e92f4b7a0c422fe80c5db0b20f36d47bdba903250dcb17"


def heavy16_predecessor(source, report):
    """Expected full base workload with only the reviewed owner migration reversed."""
    if report["suite"] != "heavy16" or report.get("ledgerSha256") != STORE_LEDGER:
        return None
    files = workload_digests(source, "heavy16")
    if (files.get(HEAVY16_LEDGER) != STORE_LEDGER or fingerprint(files) != report["workloadSha256"]
            or report["context"]["workload"].get("definitionSha256") != report["workloadSha256"]):
        raise ValueError("Heavy16 candidate workload does not match the measured fixture")
    changes = {name: digest for name, digest in files.items()
               if name in PREVIOUS_FILES or name.startswith(HEAVY16_NESTED)}
    if fingerprint(changes) != OWNER_FILES_SHA256:
        return None
    for name in changes:
        del files[name]
    return fingerprint(files | PREVIOUS_FILES)


def original_crypto_hash(source, host):
    """Compare the original fixture only for the transition adding the PQ registry."""
    inputs = workload_inputs(source, "crypto", host)
    roots = "benches/crypto/cases/src/"
    excluded = {roots + name + ".rs" for name in PQ_MODULES}
    excluded.update({roots + "slhdsa-sigver-337.kat", CRYPTO_ROOT + "lean-xmss/tests/vectors/known.kat",
                     "benches/crypto/canister/src/driver/registry_tests.rs"})  # #[cfg(test)]
    registrations = {line.encode() for name in PQ_MODULES for line in
                     (f"mod {name};\n", f"    out.extend({name}::cases());\n")}
    files = {}
    for name, path in inputs.items():
        if name in excluded or name.startswith(tuple(roots + sub + "/" for sub in
                                                   ("keccak", "lean_sphincs", "lean_xmss"))):
            continue
        data = path.read_bytes()
        if name == roots + "lib.rs":
            data = b"".join(line for line in data.splitlines(keepends=True) if line not in registrations)
        files[name] = hashlib.sha256(data).hexdigest()
    return fingerprint(files)


def crypto_groups(source, host):
    """Only a historical checkout predating all PQ additions can omit them."""
    cases = source / "benches/crypto/cases/src"
    modules = [cases / ("lean_sphincs/mod.rs" if name == "lean_sphincs" else name + ".rs")
               for name in PQ_MODULES]
    crates = [source / CRYPTO_ROOT / name / "Cargo.toml" for name in PQ_CASES]
    present = [path.is_file() for path in modules + crates]
    if source != host and not any(present):
        return []
    if not all(present):
        raise ValueError("Incomplete PQ crypto registry")
    groups = CONFIG["cryptoPq"]
    cases = {case for group in groups for case in group["cases"]}
    if not KECCAK_CASES.union(*PQ_CASES.values()) <= cases:
        raise ValueError("Missing required PQ crypto case")
    return groups


def crypto_ids(groups):
    return {f"{case}/{size}B/N{batch}/sample{i + 1}"
            for group in groups for case in group["cases"] for size in group["sizes"]
            for batch in group["batches"] for i in range(CONFIG["crypto"]["samples"])}


def matrix_command(root, suite, artifact, output, binary, options):
    command = ["node", root / f"benches/{suite}/run.mjs", "--artifact", artifact,
               "--out", output, "--pocket-ic", binary, "--profiles", "0", "--symbolize", "none"]
    for key, value in options.items():
        command.extend([f"--{key}", ",".join(map(str, value)) if isinstance(value, list) else str(value)])
    return command


def original_crypto_report(report, groups):
    """Keep the original comparison strict. The full report retains every new measurement."""
    workload = dict(report["context"]["workload"])
    sizes = [len(crypto_ids([group])) // CONFIG["crypto"]["samples"] for group in groups]
    counts = [{"plannedRows": n, "measuredRows": n} for n in sizes]
    if workload.pop("pq", []) != groups or report["work"].get("pq", []) != counts:
        raise ValueError("Unexpected crypto group definition or counts")
    original = crypto_ids([CONFIG["crypto"]])
    if {r["id"] for r in report["rows"]} != original | crypto_ids(groups):
        raise ValueError("Unexpected crypto population")
    workload["definitionSha256"] = report["originalCryptoSha256"]
    return {**report, "workloadSha256": workload["definitionSha256"],
            "context": {**report["context"], "workload": workload},
            "work": {key: v for key, v in report["work"].items() if key != "pq"},
            "rows": [r for r in report["rows"] if r["id"] in original]}


def normalized_flags(flags):
    """Ignore physical layout while preserving effective remap/option semantics."""
    remaps = [flag.removeprefix("--remap-path-prefix=").rsplit("=", 1)
              for flag in flags if flag.startswith("--remap-path-prefix=")]
    for physical, logical in remaps:
        # rustc uses the last textual prefix match. Canonical mappings put each
        # logical root in effect; a later broader override is a different build.
        effective = next(destination + physical[len(prefix):]
                         for prefix, destination in reversed(remaps) if physical.startswith(prefix))
        if effective != logical:
            raise ValueError("A later source remap shadows another remap root")
    ordinary = [flag for flag in flags if not flag.startswith("--remap-path-prefix=")]
    return ordinary + sorted("--remap-path-prefix=<physical>=" + logical for _, logical in remaps)


def measurement_context(canonical, suite, artifact, runtime, workload):
    build = canonical["canonicalBuild"]
    compiler = {"toolchain": build["toolchain"], "verbose": canonical["compiler"],
                "sha256": sha(build["compiler_path"])}
    if suite == "crypto":
        evidence = json.loads((artifact / "crypto-bench.c-toolchains.json").read_text())
        compiler["c"] = {name: {"sha256": row["executable"]["sha256"], "version": row["version"],
            "resourceHeaders": [{"name": Path(header["path"]).name, "sha256": header["sha256"]}
                                for header in row["resource_headers"]],
            "targetFlags": row["probe_target_flags"], "flags": row["effective_cflags"]}
            for name, row in evidence["c_compilers"].items()}
    return {"compiler": compiler, "target": build["target"],
            "features": sorted(build["features"]), "profile": build["profile"],
            "flags": normalized_flags(build["rustflags"]),
            "runtime": {"sha256": runtime},
            "workload": {"suite": suite, "options": CONFIG.get(suite, {}),
                         "definitionSha256": workload, "adapterSha256": sha(__file__),
                         "normalization": "newstack-pr-bench-v1"}}


def sdk_root(source):
    sdk = source / "cdk-rsx"
    return sdk if (sdk / "Cargo.toml").is_file() else sdk / "ver1"


def link_environment(snapshot, current, suite, env=None):
    """Link only immutable tools and identical npm installations into a snapshot."""
    exclusions = []
    compiler = sdk_root(snapshot) / ".rustup"
    installed = sdk_root(current) / ".rustup"
    if not installed.is_dir():
        raise ValueError("Pinned compiler installation is unavailable for baseline")
    compiler.symlink_to(installed.resolve(), target_is_directory=True)
    exclusions.append(compiler.relative_to(snapshot).as_posix())
    for name in (["tests/pocketic", "benches/rrt"] if suite == "heavy16" else ["tests/pocketic"]):
        destination, original = snapshot / name, current / name
        if not (destination / "package.json").is_file():
            raise ValueError(f"Baseline host package is missing: {name}")
        same = all((original / manifest).is_file() and (destination / manifest).read_bytes() == (original / manifest).read_bytes()
                   for manifest in ("package.json", "package-lock.json"))
        dependencies = json.loads((destination / "package.json").read_text()).get("dependencies", {})
        for wanted in dependencies.values():
            if not isinstance(wanted, str):
                raise ValueError("Invalid host dependency contract")
            if not wanted.startswith("file:"):
                continue
            relative = Path(os.path.normpath(str(destination.relative_to(snapshot) / wanted[5:])))
            if relative.is_absolute() or relative.parts[0] == "..":
                raise ValueError("Local npm dependency escapes the source snapshot")
            target = snapshot / relative
            if not target.exists():
                reference = current / relative
                if not reference.is_dir():
                    raise ValueError("Frozen local npm source is unavailable for baseline")
                target.parent.mkdir(parents=True, exist_ok=True)
                target.symlink_to(reference.resolve(), target_is_directory=True)
                exclusions.append(relative.as_posix())
        modules = original / "node_modules"
        if same and modules.is_dir():
            (destination / "node_modules").symlink_to(modules.resolve(), target_is_directory=True)
            exclusions.append((destination / "node_modules").relative_to(snapshot).as_posix())
        else:
            # This fresh snapshot owns the installation; scripts never execute.
            subprocess.run(["npm", "ci", "--ignore-scripts", "--prefix", str(destination)],
                           cwd=snapshot, env=env, check=True)
    exclude = snapshot / ".git/info/exclude"
    with exclude.open("a") as stream:
        stream.write("\n" + "".join("/" + name + "\n" for name in exclusions))


def definition_only_change(source, base, suite, other):
    """Unrelated test changes do not turn a new workload into a product delta."""
    functional = [name for name in changed_files(source, base) if name and not impact_tools.prose(name) and not name.startswith("research/")]
    allowed = {path.relative_to(source).as_posix() for path in workload_files(source, suite)}
    allowed.update(path.relative_to(other).as_posix() for path in workload_files(other, suite))
    allowed.update({"benches/ci/config.json"})
    # These owners test/report the SDK; their edits do not change the measured
    # product. SDK sources, compiler setup and unknown owners remain excluded.
    tooling = ("tests/", "verification/", ".github/workflows/", "benches/")
    return any(name in allowed for name in functional) and all(
        name in allowed or name.startswith(tooling) for name in functional)


def local_baseline(source, base, task_id, context):
    for path in sorted((source / "tmp/tests").glob("*/results.json"), reverse=True):
        try:
            document = result_tools.read_json(path)
            task = result_tools.benchmark_from_document(document, task_id, commit=base, context=context)
            return {"commit": base, "task": task, "path": str(path)}
        except (OSError, ValueError, KeyError, TypeError):
            continue
    return None


def cached_baseline_path(source, base, report):
    """One file per exact base revision and everything a comparison requires to match."""
    key = fingerprint({name: report[name] for name in ("suite", "workloadSha256", "serverSha256", "context")})
    return source / "tmp/benchmark-baselines" / report["suite"] / f"{base}-{key}.json"


def cached_baseline(path, base):
    try:
        before = result_tools.read_json(path)
        result_tools.validate_benchmark(before, commit=base)
        return before
    except (OSError, ValueError, KeyError, TypeError):
        return None


def save_cached_baseline(path, before):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_name(f".{path.name}.{os.getpid()}")
    temporary.write_text(json.dumps(before, sort_keys=True))
    os.replace(temporary, path)


def baseline_command(args, source, output, binary, measurement_root):
    command = [sys.executable, str(Path(__file__).resolve()), "--source-root", str(source),
               "--measurement-root", str(measurement_root),
               "--output", str(output), "--suite", args.suite, "--pocket-ic", str(binary),
               "--history", "none", "--build-jobs", str(args.build_jobs)]
    for name in ("cargo_home", "target_dir", "clang", "clang_resource_dir"):
        value = getattr(args, name, None)
        if value:
            command.extend(["--" + name.replace("_", "-"), str(Path(value).resolve())])
    return command


def complete_comparison(report, args, source, output, binary, env, *, lookup=None, execute=None):
    """Reuse exact trusted history or execute the exact base; never use latest."""
    allow_dirty = os.environ.get("GITHUB_ACTIONS", "").lower() != "true"
    result_tools.validate_benchmark(report, allow_dirty=allow_dirty)
    previous = heavy16_predecessor(source, report)
    def compare(before, *, allow_new=False):
        candidate = report
        migrated = before and previous and before["workloadSha256"] == previous
        if migrated:
            result_tools.validate_benchmark(before, suite="heavy16", commit=args.compare_base)
            workload = before["context"]["workload"]
            if before.get("ledgerSha256") != PREVIOUS_LEDGER or workload.get("definitionSha256") != previous:
                raise ValueError("Heavy16 base workload does not match the reviewed ledger")
            # Compare copies. Keep both receipts, all work, rows and every other context field intact.
            workload = {**workload, "definitionSha256": report["workloadSha256"]}
            before = {**before, "workloadSha256": report["workloadSha256"],
                      "context": {**before["context"], "workload": workload}}
        # A base without PQ implementations cannot produce those rows. Once both
        # revisions have PQ, compare all rows and the entire fixture as usual.
        if (before and report["suite"] == "crypto" and "pq" in report["work"]
                and "pq" not in before["work"] and before.get("originalCryptoSha256")):
            result_tools.validate_benchmark(before, suite="crypto", commit=args.compare_base)
            before = original_crypto_report(before, [])
            candidate = original_crypto_report(report, CONFIG["cryptoPq"])
        value = result_tools.compare_benchmarks(before, candidate, allow_new=allow_new,
                                               allow_dirty_candidate=allow_dirty)
        if migrated:
            value["rechainOwners"] = {
                "base": {"workloadSha256": previous, "ledgerSha256": PREVIOUS_LEDGER},
                "head": {"workloadSha256": report["workloadSha256"], "ledgerSha256": STORE_LEDGER}}
        if candidate is not report:
            value["newBaselineRows"] = sorted(crypto_ids(CONFIG["cryptoPq"]))
        if report["sourceClean"] is not True:
            value.update(sourceScope="local-working-tree", qualifiesSource=False)
        return value
    base = args.compare_base
    if not re.fullmatch(r"[0-9a-f]{40}", base or ""):
        raise ValueError("A full baseline source revision is required")
    if base == report["sourceCommit"] and report["sourceClean"] is True:
        report["baseline"] = {"commit": base, "origin": "same-commit-candidate", "path": "report.json"}
        report["comparison"] = compare(report)
        return
    task_id = "benchmark:" + args.suite
    saved = None
    if args.history == "github":
        find = lookup or result_tools.lookup_baseline
        saved = find(args.repository, base, task_id, report["context"], output / "history")
    elif args.history == "local":
        saved = local_baseline(source, base, task_id, report["context"])
    if saved:
        report["comparison"] = compare(saved["task"]["benchmark"])
        report["baseline"] = {"commit": base, "origin": args.history, "path": saved["path"]}
        if "runId" in saved:
            report["baseline"]["runId"] = saved["runId"]
        return
    # A developer machine keeps each measured base. Hosted runs use trusted history only.
    cache = cached_baseline_path(source, base, report) if allow_dirty and args.history != "none" else None
    before = cached_baseline(cache, base) if cache else None
    if before:
        try:
            report["comparison"] = compare(before)
            report["baseline"] = {"commit": base, "origin": "local-cache", "path": str(cache)}
            return
        except ValueError:
            pass
    with impact_tools.snapshot(source, base) as frozen:
        if (workload_hash(frozen, args.suite) != report["workloadSha256"]
                and not (previous and workload_hash(frozen, args.suite, source) == previous)
                and definition_only_change(source, base, args.suite, frozen)):
            report["comparison"] = compare(None, allow_new=True)
            report["baseline"] = {"commit": base, "origin": "new-definition"}
            return
        link_environment(frozen, source, args.suite, env)
        destination = output / "baseline"
        command = baseline_command(args, frozen, destination, binary, source)
        launch = execute or subprocess.run
        log = output / "baseline.log"
        try:
            with log.open("w") as stream:
                launch(command, cwd=source, env=env, stdout=stream, stderr=subprocess.STDOUT, check=True)
        except subprocess.CalledProcessError:
            with log.open("rb") as stream:
                stream.seek(max(0, log.stat().st_size - 32_768))
                print(stream.read().decode(errors="replace"), file=sys.stderr, flush=True)
            raise
        before = result_tools.read_json(destination / "report.json")
        report["comparison"] = compare(before)
        if cache:
            save_cached_baseline(cache, before)
        report["baseline"] = {"commit": base, "origin": "measured", "path": "baseline/report.json"}


def source_identity(source):
    diff = subprocess.check_output(["git", "diff", "--binary", "HEAD"], cwd=source)
    names = subprocess.check_output(["git", "ls-files", "--others", "--exclude-standard", "-z"], cwd=source).decode().split("\0")
    return {"commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=source, text=True).strip(),
            "trackedDiffSha256": hashlib.sha256(diff).hexdigest(),
            "untracked": {name: sha(source / name) for name in names if name and (source / name).is_file()}}


def argument_parser():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-root", required=True, type=Path)
    parser.add_argument("--measurement-root", type=Path, help=argparse.SUPPRESS)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--suite", choices=CONFIG["suites"], required=True)
    parser.add_argument("--pocket-ic", required=True, type=Path)
    parser.add_argument("--cargo-home", type=Path)
    parser.add_argument("--build-jobs", type=int, default=2)
    parser.add_argument("--target-dir", type=Path, help="Exclusively owned warm Cargo target")
    parser.add_argument("--compare-base", help="Exact baseline commit; require a valid comparison")
    parser.add_argument("--history", choices=("github", "local", "none"), default="github")
    parser.add_argument("--repository", default=os.environ.get("GITHUB_REPOSITORY", CONFIG["repository"]))
    parser.add_argument("--clang", default=os.environ.get("NEWSTACK_CLANG"), help="Explicit crypto C compiler (no installation)")
    parser.add_argument("--clang-resource-dir", default=os.environ.get("NEWSTACK_CLANG_RESOURCE_DIR"), help="Explicit crypto Clang resource headers")
    return parser


def main(argv=None):
    parser = argument_parser()
    args = parser.parse_args(argv)
    source, output, binary = args.source_root.resolve(strict=True), args.output.resolve(), args.pocket_ic.resolve(strict=True)
    measurement_root = args.measurement_root.resolve(strict=True) if args.measurement_root else source
    if args.compare_base and measurement_root != source:
        parser.error("The candidate checkout supplies the shared measurement harness")
    if args.build_jobs < 1:
        parser.error("--build-jobs must be positive")
    if args.compare_base and not re.fullmatch(r"[0-9a-f]{40}", args.compare_base):
        parser.error("--compare-base requires a full commit SHA")
    if sha(binary) != CONFIG["pocketIcSha256"]:
        parser.error("PocketIC binary differs from the fixed measurement pin")
    output.mkdir(parents=True, exist_ok=False)
    sdk = sdk_root(source)
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=source, text=True).strip()
    before = source_identity(source)
    measurement_before = before if measurement_root == source else source_identity(measurement_root)
    if os.environ.get("GITHUB_ACTIONS", "").lower() == "true" and (
            measurement_before["trackedDiffSha256"] != hashlib.sha256(b"").hexdigest() or measurement_before["untracked"]):
        parser.error("The hosted measurement harness must be a clean checkout")
    clean = before["trackedDiffSha256"] == hashlib.sha256(b"").hexdigest() and not before["untracked"]
    report = {"schema": "newstack-pr-bench-v1", "suite": args.suite, "status": "running", "sourceCommit": commit,
        "sourceCommitKind": "clean-head" if clean else "head-with-local-changes", "sourceClean": clean,
        "sdkTree": subprocess.check_output(["git", "rev-parse", f"HEAD:{sdk.relative_to(source)}"], cwd=source, text=True).strip(),
        "serverSha256": sha(binary), "planSha256": fingerprint(CONFIG), "runnerSha256": sha(__file__),
        "workloadSha256": workload_hash(source, args.suite, measurement_root), "sourceBefore": before,
        "measurementSource": measurement_before, "rows": []}
    if args.suite == "heavy16":
        report["ledgerSha256"] = sha(source / HEAVY16_LEDGER)
    def save():
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    save()
    started = time.monotonic()
    env = dict(os.environ)
    # Keep GitHub authentication in this process for exact baseline lookup.
    env.pop("GH_TOKEN", None)
    env.pop("GITHUB_TOKEN", None)
    env.pop("LD_LIBRARY_PATH", None)
    env.pop("POCKET_IC_LIBRARY_PATH", None)
    env.pop("RRT_PIC_SERVER_URL", None)  # --pocket-ic names the qualified executable, not an ambient viewer
    env["npm_config_cache"] = str(output / "npm-cache")
    target = args.target_dir.resolve() if args.target_dir else output / "target"
    env.update(CARGO_TARGET_DIR=str(target), TMPDIR=str(output / "temp"),
               CARGO_BUILD_JOBS=str(args.build_jobs), CDK_RSX_BENCH_TMPDIR="/dev/shm/newstack-ci",
               CDK_RSX_WIRE_RUNTIME=str(output / "wire-runtime/wire-runtime.mjs"))
    if args.cargo_home:
        env["CARGO_HOME"] = str(args.cargo_home.resolve())
    Path(env["TMPDIR"]).mkdir()
    def run(command, *, prepare=False):
        # Dependency downloads are explicit and locked; canonical builds stay offline.
        selected_env = dict(env, CARGO_NET_OFFLINE="false") if prepare else env
        subprocess.run(["bash", "-c", 'set -e; source "$1/tools/env.sh"; shift; exec "$@"', "ci-bench", str(source), *map(str, command)],
                       cwd=source, env=selected_env, check=True)
    def ensure_wire_runtime(tool):
        runtime = Path(env["CDK_RSX_WIRE_RUNTIME"])
        if runtime.is_file() and runtime.with_name("wire-codec.mjs").is_file():
            return
        helper = sdk / "tools/wire_runtime.py"
        if helper.is_file():
            # A historical benchmark uses its own archived producer.
            run([sys.executable, helper, "--wasm-tool", tool, "--out-dir", runtime.parent])
        else:
            run([tool, "wire-runtime-js", runtime.parent])

    builder = [sys.executable, sdk / "tools/build-app.py"]
    artifact, results = output / "artifact", output / "results"
    try:
        if args.suite == "crypto" and args.compare_base:
            try:
                require_crypto_coverage(source, args.compare_base)
            except ValueError as error:
                report["comparison"] = {"status": "blocked", "suite": args.suite,
                                        "reason": str(error), "rows": [], "warnings": []}
                raise
        manifests = [sdk / "Cargo.toml"]
        package = {"crypto": "cdk-rsx-crypto-bench", "compression": "cdk-rsx-compression-bench", "collections": "minima-graph-canister"}
        if args.suite == "heavy16":
            manifests.append(source / "benches/rrt/Cargo.toml")
        else:
            manifests.append(source / f"benches/{'minima-graph' if args.suite == 'collections' else args.suite}/Cargo.toml")
        spec = importlib.util.spec_from_file_location("canonical_dependency_builder", REPOSITORY_ROOT / "cdk-rsx/tools/build-app.py")
        canonical_builder = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(canonical_builder)
        for manifest in manifests:
            for command in canonical_builder.dependency_commands(manifest):
                run(command, prepare=True)
        if args.suite == "heavy16":
            run([sys.executable, source / "benches/rrt/tools/build.py", "--output", artifact,
                 "--target-dir", target, "--pocket-ic", binary, "--jobs", args.build_jobs])
            ensure_wire_runtime(artifact / "reactor_cell.wasm-tool")
            run([sys.executable, measurement_root / "benches/rrt/tools/run.py", "--artifact", artifact, "--output", results])
        else:
            stem = "crypto-bench" if args.suite == "crypto" else args.suite
            if args.suite == "crypto":
                command = [sys.executable, source / "benches/crypto/build.py", "--out-dir", artifact,
                           "--target-dir", target, "--temp-dir", output / "temp"]
                for name in ("clang", "clang_resource_dir"):
                    if getattr(args, name):
                        command.extend(["--" + name.replace("_", "-"), getattr(args, name)])
                run(command)
            else:
                # The exact base may use a builder that archives source by default.
                help_text = subprocess.check_output([*builder, "--help"], cwd=source, env=env, text=True)
                archive_option = ["--archive-sources"] if "--archive-sources" in help_text else []
                run([*builder, "--manifest-path", manifests[-1], "--package", package[args.suite],
                     "--name", stem, "--out-dir", artifact, *archive_option, "--offline", "--locked"])
            ensure_wire_runtime(artifact / f"{stem}.wasm-tool")
            if args.suite == "collections":
                reject = output / "reject-artifact"
                run([*builder, "--manifest-path", manifests[-1], "--package", package[args.suite],
                     "--name", "collections", "--features", "reject-contract", "--out-dir", reject,
                     *archive_option, "--offline", "--locked"])
                options = CONFIG["collections"]
                run(["node", measurement_root / "benches/minima-graph/run.mjs", "--artifact", artifact, "--reject-artifact", reject,
                     "--out", results, "--pocket-ic", binary, "--samples", options["samples"], "--vertices", options["vertices"],
                     "--kinds", ",".join(map(str, options["kinds"])), "--shapes", ",".join(options["shapes"]), "--screen-only", "--skip-profiles"])
            else:
                command = matrix_command(measurement_root, args.suite, artifact, results, binary, CONFIG[args.suite])
                if args.suite == "compression":
                    run(["cargo", "build", "--manifest-path", manifests[-1], "--package", "cdk-rsx-compression-oracle", "--locked", "--offline"])
                    # Cargo's host comes from the pinned compiler, not platform guesses.
                    host = subprocess.check_output(["bash", "-c", 'source "$1/tools/env.sh"; rustc -vV', "ci-bench", str(source)], cwd=source, env=env, text=True)
                    host = next(line.split(": ", 1)[1] for line in host.splitlines() if line.startswith("host: "))
                    command.extend(["--oracle", target / host / "debug/cdk-rsx-compression-oracle"])
                run(command)
        report["rows"], report["work"] = normalized(args.suite, results)
        stem = {"heavy16": "reactor_cell", "crypto": "crypto-bench"}.get(args.suite, args.suite)
        report["wasmBytes"] = (artifact / f"{stem}.wasm").stat().st_size
        report["wasmSha256"] = sha(artifact / f"{stem}.wasm")
        canonical = json.loads((artifact / f"{stem}.manifest.json").read_text())
        report["sourceClosureSha256"] = fingerprint(canonical["sources"])
        report["context"] = measurement_context(canonical, args.suite, artifact, report["serverSha256"], report["workloadSha256"])
        if args.suite == "crypto":
            report["originalCryptoSha256"] = original_crypto_hash(source, measurement_root)
            groups = crypto_groups(source, measurement_root)
            if groups:
                report["context"]["workload"]["pq"] = groups
                report["work"]["pq"] = []
            for index, group in enumerate(groups):
                destination = output / f"pq-{index}"
                run(matrix_command(measurement_root, "crypto", artifact, destination, binary, CONFIG["crypto"] | group))
                rows, work = normalized("crypto", destination)
                report["rows"].extend(rows)
                report["work"]["pq"].append(work)
            if {r["id"] for r in report["rows"]} != crypto_ids([CONFIG["crypto"], *groups]):
                raise ValueError("Incomplete crypto measurements")
        if not report["rows"] or len({row["id"] for row in report["rows"]}) != len(report["rows"]):
            raise ValueError("No measurements or duplicate measurement identities")
        report["status"] = "passed"
    except Exception as error:
        report.update(status="failed", error=str(error))
        raise
    finally:
        report["hostSeconds"] = time.monotonic() - started
        report["sourceAfter"] = source_identity(source)
        measurement_after = report["sourceAfter"] if measurement_root == source else source_identity(measurement_root)
        report["sourceUnchanged"] = before == report["sourceAfter"] and measurement_before == measurement_after
        save()
    if args.compare_base:
        try:
            complete_comparison(report, args, source, output, binary, env)
        except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
            report["comparison"] = {"status": "blocked", "suite": args.suite,
                                    "reason": str(error)[-4000:], "rows": [], "warnings": []}
            save()
            return 1
        report["sourceAfter"] = source_identity(source)
        report["sourceUnchanged"] = report["sourceBefore"] == report["sourceAfter"]
        if not report["sourceUnchanged"]:
            report["comparison"] = {"status": "blocked", "suite": args.suite,
                "reason": "Source changed during baseline comparison", "rows": [], "warnings": []}
            save()
            return 1
        save()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
