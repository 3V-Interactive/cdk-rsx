#!/usr/bin/env python3
"""Plan disjoint API benchmark cohorts against already built, frozen inputs.

Each job owns one collection/placement/size cohort and all configured trials.
The launcher runs up to eight jobs concurrently by default. Largest cohorts run
first, with Map and Set first within each size, so small jobs can fill the tail.
This is a scheduling heuristic, not a measured performance model.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re

BENCH = Path(__file__).resolve().parents[1]
KINDS = ("map", "set", "deque", "history-ring", "append-log", "node-store", "rtree", "cell", "blob", "radix-map", "hash-map", "hash-set", "bloom-filter")
PLACEMENTS = ("retained", "stable")
SIZES = (100, 10000, 100000)


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sha_file(path):
    digest = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def selector(environment, name, default, allowed=None):
    values = environment.get(name, ",".join(map(str, default))).split(",")
    require(all(values), f"{name} must not contain an empty selection")
    require(len(values) == len(set(values)), f"{name} contains duplicate selections")
    if allowed is not None:
        require(set(values) <= set(allowed), f"{name} contains unsupported selections: {sorted(set(values) - set(allowed))}")
    return values


def configuration(environment):
    kinds = selector(environment, "BENCH_KINDS", KINDS, KINDS)
    placements = selector(environment, "BENCH_PLACEMENTS", PLACEMENTS, PLACEMENTS)
    raw_sizes = selector(environment, "BENCH_SIZES", SIZES)
    require(all(re.fullmatch(r"[0-9]+", value) for value in raw_sizes), "BENCH_SIZES must contain unsigned decimal integers")
    sizes = list(map(int, raw_sizes))
    require(len(sizes) == len(set(sizes)), "BENCH_SIZES contains duplicate numeric sizes")
    require(all(64 <= value <= 100000 for value in sizes), "BENCH_SIZES must be within 64..100000")
    raw_trials = environment.get("BENCH_TRIALS", "3")
    require(re.fullmatch(r"[0-9]+", raw_trials) is not None, "BENCH_TRIALS must be an unsigned decimal integer")
    trials = int(raw_trials)
    require(1 <= trials <= 10, "BENCH_TRIALS must be within 1..10")
    return {"kinds": kinds, "placements": placements, "sizes": sizes, "trials": trials}


def default_runner(bench, environment):
    host = environment.get("ICRUSTMEM_HOST_TARGET")
    if host is None:
        toolchain = bench / "artifacts/toolchain.txt"
        require(toolchain.is_file(), f"missing toolchain description: {toolchain}; supply --runner")
        hosts = [line.removeprefix("host: ") for line in toolchain.read_text().splitlines() if line.startswith("host: ")]
        require(len(hosts) == 1, "toolchain description must contain one host target; supply --runner")
        host = hosts[0]
    require(re.fullmatch(r"[A-Za-z0-9_]+(?:-[A-Za-z0-9_]+)+", host) is not None, "invalid ICRUSTMEM_HOST_TARGET/toolchain host target")
    return bench / "target" / host / "release/api"


def make_plan(bench, runner=None, environment=None):
    bench = Path(bench).resolve()
    environment = os.environ if environment is None else environment
    selected = configuration(environment)
    # The runner always records this provenance, even with an explicit binary.
    require((bench / "artifacts/toolchain.txt").is_file(), "missing toolchain provenance: artifacts/toolchain.txt")
    runner = (Path(runner) if runner is not None else default_runner(bench, environment)).resolve()
    require(runner.is_file(), f"missing compiled runner: {runner}")
    require(os.access(runner, os.X_OK), f"compiled runner is not executable: {runner}")
    source_manifest = bench / "artifacts/source-manifest.json"
    require(source_manifest.is_file(), f"missing frozen source manifest: {source_manifest}")
    manifest_bytes = source_manifest.read_bytes()
    manifest = json.loads(manifest_bytes)
    require(isinstance(manifest, dict) and manifest, "frozen source manifest must be a nonempty object")
    for relative, expected in manifest.items():
        require(isinstance(relative, str) and not Path(relative).is_absolute(), "manifest source paths must be relative")
        require(isinstance(expected, str) and re.fullmatch(r"[0-9a-f]{64}", expected) is not None, f"invalid source hash: {relative}")
        source = (bench / relative).resolve()
        require(source.is_relative_to(bench.parent), f"source outside repository: {relative}")
        require(source.is_file(), f"missing frozen source: {relative}")
        require(sha_file(source) == expected, f"changed frozen source: {relative}")
    artifacts = {}
    for kind in selected["kinds"]:
        for placement in selected["placements"]:
            relative = f"artifacts/api/{kind}-{placement}.wasm"
            artifact = bench / relative
            require(artifact.is_file(), f"missing compiled artifact: {relative}")
            artifacts[relative] = sha_file(artifact)
    cohorts = [(kind, placement, size) for kind in selected["kinds"] for placement in selected["placements"] for size in selected["sizes"]]
    cohorts.sort(key=lambda item: (-item[2], KINDS.index(item[0]), PLACEMENTS.index(item[1])))
    workers = [{"id": f"{kind}-{placement}-{size}", "kinds": [kind], "placements": [placement],
                "sizes": [size], "trials": selected["trials"], "role": "measurement"}
               for kind, placement, size in cohorts]
    require(source_manifest.read_bytes() == manifest_bytes, "source manifest changed during planning")
    return {"schema_version": 1, "bench_root": str(bench), "runner": str(runner), "runner_sha256": sha_file(runner),
            "source_manifest_sha256": hashlib.sha256(manifest_bytes).hexdigest(), "artifacts": artifacts,
            "configuration": selected, "workers": workers}


def write_plan(plan, output, repo):
    output = Path(output).resolve()
    require(output.is_relative_to(Path(repo).resolve()), "plan output must stay within this repository")
    require(output.parent.is_dir(), f"plan parent must already exist: {output.parent}")
    encoded = json.dumps(plan, indent=2) + "\n"
    with output.open("x") as stream:
        stream.write(encoded)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="new plan JSON path inside the repository")
    parser.add_argument("--runner", type=Path, help="compiled runner (default: bench/target/<host>/release/api)")
    args = parser.parse_args(argv)
    try:
        require(not args.output.exists(), f"refusing to overwrite plan: {args.output}")
        plan = make_plan(BENCH, runner=args.runner)
        write_plan(plan, args.output, BENCH.parent)
    except (ValueError, OSError) as error:
        parser.error(str(error))
    print(f"Planned {len(plan['workers'])} independent cohorts, {plan['configuration']['trials']} trials each: {args.output}")


if __name__ == "__main__":
    main()
