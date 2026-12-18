#!/usr/bin/env python3
"""Select and run repository tests with bounded concurrency and JSON results."""
from __future__ import annotations

import argparse
from concurrent.futures import FIRST_COMPLETED, ThreadPoolExecutor, wait
from contextlib import nullcontext
from dataclasses import asdict, dataclass, field
from datetime import datetime, timezone
import fnmatch
import fcntl
import glob
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import queue
import re
import shutil
import signal
import subprocess
import sys
import threading
import time
import tempfile
import tomllib
import uuid

# Keep imports working both as a CLI and through importlib-based unit tests.
TOOLS = Path(__file__).resolve().parent
if str(TOOLS) not in sys.path:
    sys.path.insert(0, str(TOOLS))
import impact
import results as common_results

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = "newstack-tests-v1"
TERMINAL = {"passed", "failed", "blocked", "timeout", "cancelled"}


def stamp():
    return datetime.now(timezone.utc).isoformat()


def atomic_json(path, value):
    temporary = path.with_suffix(path.suffix + ".tmp")
    temporary.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")
    temporary.replace(path)


@dataclass
class Task:
    id: str
    suite: str
    commands: list[list[str]]
    rust: bool = False
    node: bool = False
    node_packages: list[str] = field(default_factory=list)
    pocketic: bool = False
    clean_checkout: bool = False
    paths: list[str] = field(default_factory=list)
    dependencies: list[str] = field(default_factory=list)
    timeout: int = 1800
    environment_paths: dict[str, str] = field(default_factory=dict)
    owner: str | None = None
    packages: list[str] = field(default_factory=list)
    inputs: list[str] = field(default_factory=list)


def read_toml(path):
    with path.open("rb") as stream:
        return tomllib.load(stream)


def workspace_packages(root, manifest, **options):
    return impact.workspace_packages(root, manifest, **options)


def authored_files(root):
    """Avoid traversing ignored build caches when discovering host source tests."""
    top = subprocess.run(["git", "rev-parse", "--show-toplevel"], cwd=root, text=True,
                         stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    if top.returncode == 0 and Path(top.stdout.strip()).resolve() == root.resolve():
        result = subprocess.check_output(["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"], cwd=root)
        return [Path(name) for name in result.decode().split("\0") if name]
    return None


def discover(root, configuration, env=None, native=True):
    tasks, packages = [], {}
    metadata = impact.Metadata(root, env=env)
    for section, suite in (("native", "native"), ("benchmark_native", "benchmark-native")):
        for relative in configuration.get(section, {}).get("workspaces", []) if native else ():
            manifest = root / relative
            if not manifest.is_file():
                raise ValueError(f"Registered workspace is missing: {relative}")
            for name, info in workspace_packages(root, manifest, env=env, metadata=metadata).items():
                if name in packages:
                    raise ValueError(f"Package selected by multiple workspaces: {name}")
                packages[name] = info
                command = ["cargo", "test", "--manifest-path", str(manifest.relative_to(root)),
                           "--package", name, "--locked", "--offline"]
                features = configuration.get("native_features", {}).get(name, [])
                if features:
                    command += ["--features", ",".join(features)]
                command += ["--", "--test-threads", "{test_threads}"]
                tasks.append(Task(f"{suite}:{name}", suite, [command], rust=True, owner=name))
    for entry in configuration.get("task", []):
        value = dict(entry)
        if "command" in value:
            value["commands"] = [value.pop("command")]
        tasks.append(Task(**value))
    authored = authored_files(root)
    for discovery in configuration.get("discovery", []):
        paths = set()
        for pattern in discovery["patterns"]:
            if authored is None:
                paths.update(root.glob(pattern))
            else:
                paths.update(root / path for path in authored if fnmatch.fnmatch(path.as_posix(), pattern))
        for path in sorted(paths):
            relative = path.relative_to(root).as_posix()
            if not path.is_file() or any(fnmatch.fnmatch(relative, pattern)
                                         for pattern in discovery.get("exclude", [])):
                continue
            node = discovery["kind"] == "node"
            command = ["node", "--test", "--test-concurrency=1", relative] if node else ["python3", "-B", relative]
            if discovery.get("runner"):
                command = ["python3", "-B", discovery["runner"], path.stem]
            node_packages = list(discovery.get("node_packages", [])) if node else []
            overrides = configuration.get("node_package_overrides", {})
            prefixes = [prefix for prefix in overrides if relative.startswith(prefix)] if node else []
            if prefixes:
                node_packages = list(overrides[max(prefixes, key=len)])
            tasks.append(Task(f"{discovery['suite']}:{relative}", discovery["suite"], [command],
                              rust=path.name in discovery.get("rust_files", []), node=node, node_packages=node_packages,
                              clean_checkout=path.name in discovery.get("clean_files", []),
                              dependencies=["prepare:wire-runtime"] if node else []))
    if any(task.node for task in tasks):
        tasks.append(Task("prepare:wire-runtime", "host", [
            ["cargo", "build", "--manifest-path", "cdk-rsx/Cargo.toml", "--package",
             "cdk-rsx-wasm", "--bin", "cdk-rsx-wasm", "--locked", "--offline"],
            ["{target}/{host}/debug/cdk-rsx-wasm", "wire-runtime-js", "{run}/wire-runtime"]],
            rust=True, node=True))
    identifiers = [task.id for task in tasks]
    if len(identifiers) != len(set(identifiers)):
        raise ValueError("Duplicate task identifier in test registry")
    for task in tasks:
        if task.owner is None:
            source_paths = [(root / argument).resolve()
                            for command in task.commands for argument in command
                            if not argument.startswith(("-", "{"))]
            candidates = [name for name, info in packages.items()
                          if any(path == info["path"] or path.is_relative_to(info["path"])
                                 for path in source_paths)]
            if len(candidates) == 1:
                task.owner = candidates[0]
    proof_adapter = root / "verification/tools/checks.py"
    if proof_adapter.is_file():
        raw = subprocess.check_output([sys.executable, "-B", str(proof_adapter), "describe", "--json"], cwd=root, env=env)
        tasks.extend(Task(**entry) for entry in json.loads(raw)["tasks"])
        tooling = json.loads(subprocess.check_output([sys.executable, "-B", str(proof_adapter),
                             "describe", "--tooling", "--json"], cwd=root, env=env))
        for task in tasks:
            if task.suite == "verification":
                relative = task.id.split(":", 1)[1]
                task.inputs = tooling.get(relative, ["tests/verification/**", "verification/tools/**"])
    for task in tasks:
        if task.owner and not task.packages and task.owner in packages:
            task.packages = [packages[task.owner]["package_manifest"].relative_to(root).as_posix()]
        if not task.inputs:
            scripts = [argument for command in task.commands for argument in command
                       if argument.endswith((".py", ".mjs", ".sh")) and (root / argument).is_file()]
            task.inputs = sorted({str(Path(script).parent / "**") for script in scripts})
        if task.owner:
            task.inputs = sorted(set(task.inputs + configuration.get("package_inputs", {}).get(task.owner, [])))
        if task.node:
            task.inputs = sorted(set(task.inputs + ["tests/pocketic/**"]))
    # Markdown compiled as documentation is a task input, not a performance change.
    for name, info in packages.items():
        if info["metadata"].get("targets") and any(target.get("doctest") for target in info["metadata"]["targets"]):
            folder = info["path"].relative_to(root).as_posix()
            command = ["cargo", "test", "--manifest-path", info["manifest"].relative_to(root).as_posix(),
                       "--package", name, "--doc", "--locked", "--offline"]
            features = configuration.get("native_features", {}).get(name, [])
            if features:
                command += ["--features", ",".join(features)]
            tasks.append(Task(f"doctest:{name}", "doctest", [command], rust=True, inputs=[folder + "/**/*.md"]))
    by_id = {task.id: task for task in tasks}
    if "prepare:wire-runtime" in by_id:
        by_id["prepare:wire-runtime"].packages = ["cdk-rsx/crates/cdk-rsx-wasm/Cargo.toml"]
        by_id["prepare:wire-runtime"].inputs = ["tests/pocketic/wire-runtime.mjs"]
    if "fuzz:smoke" in by_id:
        by_id["fuzz:smoke"].packages = ["tests/fuzz/Cargo.toml"]
        by_id["fuzz:smoke"].inputs = ["tests/fuzz/**"]
    if "integration:examples" in by_id:
        by_id["integration:examples"].packages = ["tests/canisters/quickstart/Cargo.toml", "tests/canisters/shop/Cargo.toml", "tests/canisters/async-probe/Cargo.toml"]
        by_id["integration:examples"].inputs = ["tests/pocketic/**", "cdk-rsx/tools/**"]
    if "integration:rrt-correctness" in by_id:
        by_id["integration:rrt-correctness"].packages = ["benches/rrt/canister/Cargo.toml"]
    adapter = root / "benches/ci/run.py"
    if adapter.is_file() and any(name.startswith("benchmark:") for name in by_id):
        # The adapter already owns this functional inventory. Keep selection and
        # comparison identity attached to that same authority.
        spec = importlib.util.spec_from_file_location("newstack_benchmark_inputs", adapter)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        for name, task in by_id.items():
            if name.startswith("benchmark:"):
                task.inputs = sorted(set(task.inputs) | {path.relative_to(root).as_posix()
                                     for path in module.workload_files(root, name.split(":", 1)[1])})
    identifiers = [task.id for task in tasks]
    if len(identifiers) != len(set(identifiers)):
        raise ValueError("Duplicate task identifier in test registry")
    return sorted(tasks, key=lambda task: task.id), packages


def configurations(configuration, packages=None, tasks=(), root=None):
    manifests = set(configuration.get("native", {}).get("workspaces", ()))
    manifests.update(configuration.get("benchmark_native", {}).get("workspaces", ()))
    manifests.update(configuration.get("impact", {}).get("workspaces", ()))
    root = Path(root or ROOT)
    covered = {str(info["package_manifest"]) for info in (packages or {}).values()}
    covered.update(info["package_manifest"].relative_to(root).as_posix() for info in (packages or {}).values()
                   if info["package_manifest"].is_relative_to(root))
    for task in tasks:
        manifests.update(reference for reference in task.packages if reference.endswith("Cargo.toml") and reference not in covered)
    values = [{"manifest": path} for path in sorted(manifests)]
    for name, features in configuration.get("native_features", {}).items():
        info = (packages or {}).get(name)
        if info:
            values.append({"manifest": str(info["manifest"]),
                           "features": [name + "/" + value for value in features]})
    return values


def prerequisite_closure(tasks, identifiers):
    by_id = {task.id: task for task in tasks}
    selected = set(identifiers)
    pending = list(selected)
    while pending:
        for dependency in by_id[pending.pop()].dependencies:
            if dependency not in by_id:
                raise ValueError(f"Unknown prerequisite {dependency}")
            if dependency not in selected:
                selected.add(dependency)
                pending.append(dependency)
    return selected


def partition(identifiers, shard):
    if not shard:
        return set(identifiers)
    number, total = map(int, shard.split("/"))
    if not 1 <= number <= total:
        raise ValueError("--shard must satisfy 1 <= INDEX <= TOTAL")
    return {name for name in identifiers
            if int.from_bytes(hashlib.sha256(name.encode()).digest()[:8], "big") % total == number - 1}


def select(tasks, packages, configuration, args, root):
    known = {task.suite for task in tasks}
    suites = set(args.suite or [])
    if "ci" in suites:
        suites.remove("ci")
        suites.update(("pr", "tla", "downstream"))
    if "pr" in suites:
        suites.remove("pr")
        suites.update(configuration["selection"]["default"])
    if suites - known:
        raise ValueError("Unknown suites: " + ", ".join(sorted(suites - known)))
    if set(args.crate or []) - packages.keys():
        raise ValueError("Unknown crates: " + ", ".join(sorted(set(args.crate) - packages.keys())))
    if not (args.all or suites or args.crate or args.task):
        suites = set(configuration["selection"]["default"])
    selected = {task.id for task in tasks if args.all or task.suite in suites or task.owner in (args.crate or [])}
    for pattern in args.task or []:
        matched = {task.id for task in tasks if fnmatch.fnmatch(task.id, pattern)}
        if not matched:
            raise ValueError(f"No test task matches {pattern!r}")
        selected.update(matched)
    plan = {"schema": "newstack-impact-v1", "base": None, "head": None,
            "changed": [], "selected": sorted(selected), "reasons": {name: ["explicit/default selection"] for name in selected},
            "fallbacks": [], "removedTasks": []}
    if args.changed:
        env = getattr(args, "metadata_env", None)
        cheap = getattr(args, "prose_context", None)
        graph = impact.Graph(root) if cheap is not None else impact.load_graph(root, configurations(configuration, packages, tasks, root=root), env=env)
        if cheap is None:
            impact.validate_tasks(root, tasks, graph)
            impact.validate_workspace_coverage(root, graph, configuration.get("impact", {}).get("exclusions", {}))
        base, _, _ = impact.change_paths(root, args.changed)
        old_tasks, old_graph = (cheap, impact.Graph(root)) if cheap is not None else (None, None)
        notes = []
        if cheap is None:
            try:
                with impact.snapshot(root, base) as old_root:
                    old_configuration = read_toml(old_root / "tools/tests.toml")
                    old_tasks, old_packages = discover(old_root, old_configuration, env=env)
                    old_graph = impact.load_graph(old_root, configurations(old_configuration, old_packages, old_tasks, root=old_root), env=env)
                    if (root / "verification/tools/checks.py").exists() and not (old_root / "verification/tools/checks.py").exists():
                        notes.append("base proof input adapter unavailable")
            except (ValueError, OSError, subprocess.SubprocessError) as error:
                notes.append("base description unavailable: " + str(error)[-250:])
        plan = impact.select_changes(root, tasks, graph, args.changed, default_ids=selected,
                                     old_tasks=old_tasks, old_graph=old_graph, notes=notes)
        selected = set(plan["selected"])
    # cargo test already executes this package's doctests.
    selected = {name for name in selected if not (name.startswith("doctest:") and any(prefix + name.split(":", 1)[1] in selected for prefix in ("native:", "benchmark-native:")))}
    selected = prerequisite_closure(tasks, selected)
    args.plan_data = plan
    args.owned_tasks = partition(selected, args.shard)
    selected = prerequisite_closure(tasks, args.owned_tasks)
    return sorted([task for task in tasks if task.id in selected], key=lambda task: task.id)


def source_identity(root):
    def git(*arguments):
        return subprocess.check_output(["git", *arguments], cwd=root, stderr=subprocess.DEVNULL)
    diff = git("diff", "HEAD", "--binary")
    untracked = git("ls-files", "--others", "--exclude-standard", "-z").decode().split("\0")
    return {"commit": git("rev-parse", "HEAD").decode().strip(),
            "status": git("status", "--porcelain=v1").decode().splitlines(),
            "trackedDiffSha256": hashlib.sha256(diff).hexdigest(),
            "untracked": {name: hashlib.sha256((root / name).read_bytes()).hexdigest()
                          for name in sorted(untracked) if name and (root / name).is_file()}}


def pinned_environment(root, output):
    base = dict(os.environ, CARGO_HOME=str(output / "bootstrap/cargo-home"),
                CARGO_TARGET_DIR=str(output / "bootstrap/target"), TMPDIR=str(output / "bootstrap/temp"),
                RUSTUP_AUTO_INSTALL="0")
    result = subprocess.run(["bash", "--noprofile", "--norc", "-c", 'set -e; source "$1" >&2; env -0',
                             "test-environment", str(root / "tools/env.sh")],
                            cwd=root, env=base, capture_output=True, check=True, timeout=30)
    env = dict(entry.split("=", 1) for entry in result.stdout.decode().split("\0") if entry)
    if not env.get("RUSTC") or not Path(env["RUSTC"]).is_relative_to((root / "cdk-rsx/.rustup").resolve()):
        raise ValueError("Pinned SDK compiler is unavailable; run bash cdk-rsx/tools/wasm-retain/setup.sh")
    return env


def tail(path, maximum=8192):
    with path.open("rb") as stream:
        stream.seek(0, os.SEEK_END)
        stream.seek(max(0, stream.tell() - maximum))
        return stream.read().decode(errors="replace")


def stop_process(process):
    if process.poll() is None:
        try:
            os.killpg(process.pid, signal.SIGTERM)
        except ProcessLookupError:
            return
        try:
            process.wait(timeout=3)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()


class CacheLeaseError(ValueError):
    pass


def overlapping(first, second):
    return first == second or first.is_relative_to(second) or second.is_relative_to(first)


def validate_cache_root(root, cache, output, seed):
    root, cache, output, seed = (path.resolve() for path in (root, cache, output, seed))
    allowed = root / "tmp"
    if cache == allowed or not cache.is_relative_to(allowed):
        raise CacheLeaseError("--cache-root must be below the repository-root ignored tmp/ directory")
    if overlapping(cache, output) or overlapping(cache, seed):
        raise CacheLeaseError("--cache-root must not overlap the report output or dependency cache seed")
    return cache


class CacheLease:
    """One process owns every mutable worker cache until this lease closes."""
    def __init__(self, root, cache, output, seed, run_id):
        self.root, self.output, self.run_id = root, output, run_id
        self.path = validate_cache_root(root, cache, output, seed)
        self.stream = None
        self.identity = None

    def __enter__(self):
        self.path.mkdir(parents=True, exist_ok=True)
        lease = self.path / ".lease"
        marker = self.path / "identity.json"
        owner = self.path / "owner.json"
        if any(path.is_symlink() for path in (lease, marker, owner)):
            raise CacheLeaseError("Test cache metadata must not be symlinks")
        self.stream = lease.open("a+")
        try:
            try:
                fcntl.flock(self.stream.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as error:
                raise CacheLeaseError(f"Test cache is already leased by another active run: {self.path}") from error
            if marker.exists():
                self.identity = json.loads(marker.read_text())
                if self.identity.get("schema") != "newstack-test-cache-v1" or not self.identity.get("id"):
                    raise CacheLeaseError(f"Unrecognized test cache identity: {marker}")
            else:
                if any(path.name != ".lease" for path in self.path.iterdir()):
                    raise CacheLeaseError("Refusing to adopt a nonempty directory without a test cache identity")
                self.identity = {"schema": "newstack-test-cache-v1", "id": uuid.uuid4().hex,
                                 "created": stamp(), "checkout": str(self.root.resolve())}
                atomic_json(marker, self.identity)
            self.owner = {"pid": os.getpid(), "runId": self.run_id, "started": stamp(),
                          "checkout": str(self.root.resolve()), "output": str(self.output), "active": True}
            atomic_json(owner, self.owner)
            return self
        except Exception:
            self.stream.close()
            self.stream = None
            raise

    def __exit__(self, kind, error, traceback):
        try:
            self.owner.update(active=False, released=stamp())
            atomic_json(self.path / "owner.json", self.owner)
        finally:
            fcntl.flock(self.stream.fileno(), fcntl.LOCK_UN)
            self.stream.close()
            self.stream = None


def temporary_in_use(temporary):
    """Keep live state intact if a task left a process using its temporary tree."""
    def inside(path):
        return path.is_absolute() and (path == temporary or path.is_relative_to(temporary))
    for process in Path("/proc").iterdir():
        if not process.name.isdigit() or int(process.name) == os.getpid():
            continue
        try:
            if inside((process / "cwd").readlink()):
                return True
        except OSError:
            pass
        try:
            for entry in (process / "environ").read_bytes().split(b"\0"):
                if entry.startswith((b"TMPDIR=", b"TMP=", b"TEMP=")) and inside(Path(os.fsdecode(entry.split(b"=", 1)[1]))):
                    return True
        except OSError:
            pass
        try:
            for descriptor in (process / "fd").iterdir():
                try:
                    if inside(descriptor.readlink()):
                        return True
                except OSError:
                    pass
        except OSError:
            pass
    return False


def record_source_after(root, report):
    try:
        report["sourceAfter"] = source_identity(root)
        report["sourceUnchanged"] = (report["sourceAfter"] == report["source"]) if report.get("source") else None
    except (OSError, subprocess.SubprocessError) as error:
        report["sourceAfter"] = {"unavailable": str(error)}
        report["sourceUnchanged"] = None


class Runner:
    def __init__(self, root, output, *, jobs, test_threads, build_jobs, cargo_home, timeout=None, cache_root=None):
        self.root, self.output = root, output
        self.test_threads, self.build_jobs, self.cargo_home = test_threads, build_jobs, cargo_home
        self.timeout = timeout
        self.planned_tasks = frozenset()
        self.cache_root = validate_cache_root(root, cache_root, output, cargo_home) if cache_root is not None else None
        self.worker_root = (self.cache_root or self.output) / "workers"
        self.worker_records = {}
        self.cancel = threading.Event()
        self.workers = queue.Queue()
        for number in range(jobs):
            self.workers.put(number)
        self.ready = set()
        self.environment, self.environment_error = None, None
        self.bootstrap_lock = threading.Lock()
        self.run_id = uuid.uuid4().hex

    def worker_environment(self, number, rust):
        folder = self.worker_root / str(number)
        temporary = folder / "temp" / self.run_id if self.cache_root else folder / "temp"
        self.worker_records[number] = {"home": str(folder / "cargo-home"), "target": str(folder / "target"), "temporary": str(temporary)}
        temporary.mkdir(parents=True, exist_ok=True)
        env = dict(os.environ, TMPDIR=str(temporary), TMP=str(temporary), TEMP=str(temporary), PYTHONDONTWRITEBYTECODE="1")
        if rust:
            with self.bootstrap_lock:
                if self.environment is None and self.environment_error is None:
                    try:
                        self.environment = pinned_environment(self.root, self.output)
                    except (ValueError, OSError, subprocess.SubprocessError) as error:
                        self.environment_error = str(error)
            if self.environment_error:
                raise ValueError(self.environment_error)
            env.update(self.environment)
            if number not in self.ready:
                home = folder / "cargo-home"
                home.mkdir(parents=True, exist_ok=True)
                builder_path = self.root / "cdk-rsx/tools/build-app.py"
                builder = canonical_builder(self.root) if builder_path.is_file() else None
                gate = builder.locked([builder.lock_path(self.cargo_home, "dependency-seed")]) if builder else nullcontext()
                with gate:
                    for name in ("registry", "git"):
                        source = self.cargo_home / name
                        if source.exists():
                            destination = home / name
                            destination.mkdir(parents=True, exist_ok=True)
                            # A leased worker can already hold read-only Git objects.
                            # Replace those files without changing the seed's permissions.
                            subprocess.run(["cp", "-a", "--dereference", "--reflink=auto",
                                            "--remove-destination", str(source) + "/.", str(destination)], check=True)
                self.ready.add(number)
            env.update(CARGO_HOME=str(folder / "cargo-home"), CARGO_TARGET_DIR=str(folder / "target"),
                       TMPDIR=str(temporary), TMP=str(temporary), TEMP=str(temporary), CARGO_NET_OFFLINE="true",
                       CARGO_BUILD_JOBS=str(self.build_jobs), RUST_TEST_THREADS=str(self.test_threads),
                       CARGO_UNSTABLE_CHECKSUM_FRESHNESS="true", CARGO_BUILD_FINGERPRINT="content")
        env["CDK_RSX_WIRE_RUNTIME"] = str(self.output / "wire-runtime/wire-runtime.mjs")
        env["NEWSTACK_FUZZ_ARTIFACTS"] = str(self.output / "fuzz-artifacts")
        return env

    def log_path(self, identifier):
        digest = hashlib.sha256(identifier.encode()).hexdigest()[:16]
        return self.output / "logs" / (digest + ".log")

    def run_task(self, task):
        number = self.workers.get()
        start = time.monotonic()
        safe = hashlib.sha256(task.id.encode()).hexdigest()[:16]
        log = self.log_path(task.id)
        log.parent.mkdir(parents=True, exist_ok=True)
        result = {"id": task.id, "suite": task.suite, "owner": task.owner, "status": "running",
                  "started": stamp(), "plannedCommands": task.commands, "commands": [], "exitCode": None,
                  "nodePackages": task.node_packages, "log": str(log), "worker": number}
        process = None
        try:
            if self.cancel.is_set():
                result.update(status="cancelled", reason="Run interrupted before task started")
                return result
            env = self.worker_environment(number, task.rust)
            if not task.commands:
                raise ValueError("No admitted comparison adapter for this full benchmark; see its owning guide")
            if task.id in {"prepare:rrt", "integration:rrt-correctness"}:
                env["TAKT_BUILD_DIR"] = str(self.output / "rrt-artifact")
                env["CDK_RSX_WIRE_RUNTIME"] = str(self.output / "rrt-wire-runtime/wire-runtime.mjs")
            if task.suite == "benchmark":
                env["CARGO_NET_OFFLINE"] = "false"  # explicit locked preparation; builds remain --offline
            else:
                # Only benchmark history lookup needs GitHub authentication.
                env.pop("GH_TOKEN", None)
                env.pop("GITHUB_TOKEN", None)
            if task.clean_checkout and subprocess.check_output(
                    ["git", "status", "--porcelain=v1"], cwd=self.root).strip():
                raise ValueError("This qualification-admission test requires a clean committed checkout")
            if task.rust:
                result["compiler"] = {name: env.get(name) for name in ("RUSTC", "RUSTDOC", "ICRUSTMEM_TOOLCHAIN", "CARGO_BUILD_TARGET", "CARGO_BUILD_FINGERPRINT")}
            for relative in task.paths:
                if not (self.root / relative).exists():
                    raise ValueError(f"Required path is unavailable: {relative}")
            if task.node:
                node = shutil.which("node", path=env.get("PATH"))
                if not node:
                    raise ValueError("Node.js 24+ is unavailable")
                version = subprocess.check_output([node, "--version"], text=True, timeout=10).strip()
                if int(version.lstrip("v").split(".")[0]) < 24:
                    raise ValueError("Node.js 24+ is required")
                for package in task.node_packages:
                    if not (self.root / package / "node_modules/@dfinity/pic/package.json").exists():
                        raise ValueError(f"Host dependencies missing; run npm ci --ignore-scripts --prefix {package}")
            for name, relative in task.environment_paths.items():
                selected = env.get(name)
                if not selected or not (Path(selected) / relative).is_file():
                    raise ValueError(f"Set {name} to a directory containing {relative}")
            if task.pocketic:
                binary = env.get("POCKET_IC_BIN")
                if not binary or not Path(binary).is_file() or not os.access(binary, os.X_OK):
                    raise ValueError("Set POCKET_IC_BIN to an executable qualified PocketIC binary")
            scratch = (self.output / "benchmarks" / safe if task.suite == "benchmark" else
                       self.root / "tests/tmp/test-runner" / self.run_id / safe)
            scratch.mkdir(parents=True, exist_ok=True)
            target = self.worker_root / str(number) / "target"
            context = {"root": str(self.root), "run": str(self.output), "target": str(target),
                       "host": env.get("ICRUSTMEM_HOST_TARGET", ""), "test_threads": str(self.test_threads),
                       "scratch": str(scratch), "pocketic": env.get("POCKET_IC_BIN", ""),
                       "cargo_home": env.get("CARGO_HOME", str(self.cargo_home)), "build_jobs": str(self.build_jobs)}
            # Keep standalone checks complete. In a frozen plan the paired
            # TLA+ task owns witnesses and controls, even on a different shard.
            if task.id in ("downstream:ic-services", "downstream:ic-cycles"):
                companion = task.id.replace("downstream:", "tla:", 1)
                paired = {task.id, companion} <= self.planned_tasks
                context["tlc_coverage"] = "projection" if paired else "full"
            with log.open("wb") as stream:
                for command in task.commands:
                    actual = []
                    for argument in command:
                        for key, value in context.items():
                            argument = argument.replace("{" + key + "}", value)
                        actual.append(argument)
                    if task.suite == "benchmark":
                        base = self.plan.get("identity", {}).get("base")
                        if base:
                            actual += ["--compare-base", base]
                    result["commands"].append(actual)
                    stream.write(("$ " + json.dumps(actual) + "\n").encode())
                    stream.flush()
                    executable = shutil.which(actual[0], path=env.get("PATH"))
                    if not executable:
                        raise ValueError(f"Required executable is unavailable: {actual[0]}")
                    process = subprocess.Popen(actual, cwd=self.root, env=env, stdout=stream,
                                               stderr=subprocess.STDOUT, start_new_session=True)
                    deadline = start + (self.timeout or task.timeout)
                    while True:
                        try:
                            code = process.wait(timeout=0.1)
                            break
                        except subprocess.TimeoutExpired:
                            if self.cancel.is_set() or time.monotonic() >= deadline:
                                stop_process(process)
                                result.update(status="cancelled" if self.cancel.is_set() else "timeout",
                                              exitCode=process.returncode, reason="Run interrupted" if self.cancel.is_set() else "Task time limit exceeded")
                                return result
                    result["exitCode"] = code
                    if code:
                        result.update(status="failed", reason=f"Command exited {code}")
                        return result
            result["status"] = "passed"
            if task.suite == "benchmark":
                payload = common_results.read_json(scratch / "candidate/report.json")
                common_results.validate_benchmark(payload, allow_dirty=os.environ.get("GITHUB_ACTIONS") != "true")
                result["benchmark"] = payload
                if "comparison" in payload:
                    result["comparison"] = payload["comparison"]
                result["details"] = str(scratch / "candidate/report.json")
        except (ValueError, OSError, subprocess.SubprocessError) as error:
            if process is not None:
                stop_process(process)
            result.update(status="blocked", reason=str(error))
        finally:
            if task.suite == "benchmark":
                raw_path = self.output / "benchmarks" / safe / "candidate/report.json"
                if raw_path.is_file():
                    result["details"] = str(raw_path)
                    try:
                        payload = common_results.read_json(raw_path)
                        common_results.validate_benchmark(payload, allow_dirty=os.environ.get("GITHUB_ACTIONS") != "true")
                        result["benchmark"] = payload
                        if "comparison" in payload:
                            result["comparison"] = payload["comparison"]
                    except (ValueError, OSError):
                        pass  # Failed/incomplete raw diagnostics remain in the detail report.
            if log.exists():
                content = tail(log, 65536)
                counts = dict((name, int(count)) for name, count in re.findall(
                    r"(?m)^(?:# |ℹ )?(tests|pass|fail|skipped)\s+(\d+)\s*$", content))
                if counts:
                    result["testCounts"] = counts
            result["durationSeconds"] = round(time.monotonic() - start, 6)
            result["finished"] = stamp()
            if log.exists() and result["status"] != "passed":
                result["failureTail"] = tail(log)
            self.workers.put(number)
        return result

    def execute(self, tasks, report):
        self.plan = report.get("plan", {})
        self.planned_tasks = {row["id"] for row in self.plan.get("tasks", ())}
        report["cache"] = {"mode": "leased" if self.cache_root else "fresh", "root": str(self.cache_root or self.output),
                           "dependencySeed": str(self.cargo_home), "workerRoot": str(self.worker_root)}
        if not report.get("source"):
            try:
                report["source"] = source_identity(self.root)
            except (OSError, subprocess.SubprocessError):
                report["source"] = None
        if self.cache_root is None:
            return self._execute(tasks, report)
        try:
            with CacheLease(self.root, self.cache_root, self.output, self.cargo_home, self.run_id) as lease:
                report["cache"].update(identity=lease.identity, leaseRunId=self.run_id)
                try:
                    result = self._execute(tasks, report)
                finally:
                    # These directories are unique to this run. Build targets and
                    # dependency caches remain warm for the next exclusive owner.
                    for worker in self.worker_records.values():
                        temporary = Path(worker["temporary"])
                        busy = temporary.exists() and temporary_in_use(temporary)
                        if temporary.exists() and not busy:
                            shutil.rmtree(temporary)
                        worker["temporaryRemoved"] = not temporary.exists()
                        if busy:
                            worker["temporaryRetainedReason"] = "A live process still uses this run's temporary directory"
                    report["cache"]["workers"] = list(self.worker_records.values())
                    atomic_json(self.output / "report.json", report)
            report["cache"]["leaseReleased"] = True
            atomic_json(self.output / "report.json", report)
            return result
        except CacheLeaseError as error:
            report.update(status="blocked", finished=stamp(), reason=str(error),
                          counts={status: len(tasks) if status == "blocked" else 0 for status in sorted(TERMINAL)},
                          tasks=[{"id": task.id, "suite": task.suite, "owner": task.owner, "status": "blocked",
                                  "reason": str(error), "plannedCommands": task.commands, "commands": [], "exitCode": None}
                                 for task in tasks])
            record_source_after(self.root, report)
            atomic_json(self.output / "report.json", report)
            (self.output / "summary.md").write_text("# Test results\n\nStatus: **blocked**\n\n" + str(error) + "\n")
            return report

    def _execute(self, tasks, report):
        by_id = {task.id: task for task in tasks}
        records = {task.id: {"id": task.id, "suite": task.suite, "owner": task.owner, "status": "pending",
                             "plannedCommands": task.commands, "commands": [], "exitCode": None,
                             "nodePackages": task.node_packages, "log": str(self.log_path(task.id))}
                   for task in tasks}
        (self.output / "logs").mkdir(parents=True, exist_ok=True)
        report["scratchRoot"] = str(self.root / "tests/tmp/test-runner" / self.run_id)
        report["tasks"] = list(records.values())
        parallelism = self.workers.qsize()
        executor = ThreadPoolExecutor(max_workers=parallelism)
        running = {}
        interrupted = False
        def save():
            report["tasks"] = [records[name] for name in sorted(records)]
            atomic_json(self.output / "report.json", report)
        save()
        try:
            while any(record["status"] not in TERMINAL for record in records.values()):
                for name, record in records.items():
                    if len(running) >= parallelism:
                        break
                    if record["status"] != "pending":
                        continue
                    dependencies = [records[dependency] for dependency in by_id[name].dependencies]
                    refused = [item for item in dependencies if item["status"] in TERMINAL - {"passed"}]
                    if refused:
                        record.update(status="blocked", reason="Prerequisite did not pass: " + ", ".join(item["id"] for item in refused),
                                      dependencies=by_id[name].dependencies, exitCode=None)
                    elif all(item["status"] == "passed" for item in dependencies):
                        record.update(status="running", started=stamp(), submitted=stamp())
                        Path(record["log"]).touch()
                        running[executor.submit(self.run_task, by_id[name])] = name
                save()
                if not running:
                    if any(record["status"] == "pending" for record in records.values()):
                        raise ValueError("Test prerequisite cycle")
                    break
                completed, _ = wait(running, timeout=0.2, return_when=FIRST_COMPLETED)
                for future in completed:
                    name = running.pop(future)
                    try:
                        records[name].update(future.result())
                    except Exception as error:
                        records[name].update(status="failed", reason=f"Runner error: {error}", exitCode=None)
                    print(f"{records[name]['status'].upper():9} {name}", flush=True)
                save()
        except KeyboardInterrupt:
            interrupted = True
            self.cancel.set()
        except Exception:
            self.cancel.set()
            raise
        finally:
            executor.shutdown(wait=True, cancel_futures=True)
            for future, name in running.items():
                if future.done() and not future.cancelled():
                    records[name].update(future.result())
                else:
                    records[name].update(status="cancelled", reason="Run interrupted", exitCode=None)
            for record in records.values():
                if record["status"] not in TERMINAL:
                    record.update(status="cancelled", reason="Run ended before task completed", exitCode=None)
            counts = {status: sum(record["status"] == status for record in records.values()) for status in sorted(TERMINAL)}
            report.update(finished=stamp(), counts=counts,
                          status="interrupted" if interrupted else ("no-tests" if not records else ("passed" if all(r["status"] == "passed" for r in records.values()) else "failed")))
            record_source_after(self.root, report)
            report["cache"]["workers"] = list(self.worker_records.values())
            save()
            lines = ["# Test results", "", f"Status: **{report['status']}**", "", "| Result | Tasks |", "| --- | ---: |"]
            lines += [f"| {status} | {count} |" for status, count in counts.items()]
            if report["sourceUnchanged"] is False:
                lines += ["", "Source changed during this run. Task outcomes do not qualify the final whole-tree source state."]
            lines += ["", "Machine-readable details: `report.json`. Per-task commands, exit codes and failure tails are recorded there."]
            for record in report["tasks"]:
                if record["status"] != "passed":
                    lines += ["", f"- `{record['id']}`: {record['status']} — {record.get('reason', '')}"]
            (self.output / "summary.md").write_text("\n".join(lines) + "\n")
        return report


def canonical_builder(root):
    spec = __import__("importlib.util", fromlist=["util"]).spec_from_file_location(
        "canonical_dependency_builder", root / "cdk-rsx/tools/build-app.py")
    module = __import__("importlib.util", fromlist=["util"]).module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def prepare(root, configuration, cargo_home, environment):
    builder = canonical_builder(root)
    cargo_home.mkdir(parents=True, exist_ok=True)
    env = dict(environment, CARGO_HOME=str(cargo_home), CARGO_NET_OFFLINE="false")
    manifests = sorted({impact.configuration(value)["manifest"] for value in configurations(configuration)})
    with builder.locked([builder.lock_path(cargo_home, "dependency-seed")]):
        for manifest in manifests:
            for command in builder.dependency_commands(root / manifest):
                subprocess.run(command, cwd=root, env=env, check=True)
    return manifests


def task_description(task):
    value = asdict(task)
    value["nodePackages"] = value["node_packages"]
    return value


def finish_plan(tasks, selected, arguments, root):
    plan = getattr(arguments, "plan_data", {})
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()
    tested = os.environ.get("NEWSTACK_TESTED_REVISION", commit)
    if tested != commit:
        raise ValueError("Tested revision differs from the actual checkout")
    base = os.environ.get("NEWSTACK_BASE_REVISION") or plan.get("base")
    if base is None and any(task.suite == "benchmark" for task in selected):
        reference = subprocess.run(["git", "merge-base", "HEAD", "origin/main"], cwd=root,
                                   text=True, capture_output=True)
        base = reference.stdout.strip() if reference.returncode == 0 else commit
    plan.update(tasks=[task_description(task) for task in selected], source=source_identity(root),
                identity={"base": base,
                          "prHead": os.environ.get("NEWSTACK_PR_HEAD") or None, "tested": tested})
    plan["requirements"] = {key: any(getattr(task, key) for task in selected) for key in ("rust", "node", "pocketic")}
    plan["requirements"]["nodePackages"] = sorted({path for task in selected for path in task.node_packages})
    return plan


def parser():
    result = argparse.ArgumentParser(description=__doc__)
    result.add_argument("action", choices=("list", "plan", "prepare", "run"))
    result.add_argument("--suite", action="append", help="Repeatable suite. pr selects local defaults. ci adds tla and downstream.")
    result.add_argument("--crate", action="append", help="Package name and its registered checks")
    result.add_argument("--task", action="append", help="Repeatable task ID/glob")
    result.add_argument("--all", action="store_true", help="All registered bounded actions including optional proof/campaign tasks")
    result.add_argument("--changed", metavar="GIT_REF", help="Cargo and runner input impact since merge-base, including local changes")
    result.add_argument("--prose-only", action="store_true", help="Plan without Cargo when safely prose-only; exit 3 when metadata is needed")
    result.add_argument("--plan", type=Path, help="Execute an exact frozen task plan")
    result.add_argument("--shard", metavar="INDEX/TOTAL", help="Stable task ownership partition; prerequisites execute locally")
    result.add_argument("--jobs", type=int, default=min(4, os.cpu_count() or 1))
    result.add_argument("--test-threads", type=int, default=2)
    result.add_argument("--build-jobs", type=int, default=2)
    result.add_argument("--output", type=Path, help="Fresh output under an ignored repository tmp/ path")
    result.add_argument("--cargo-home", type=Path, help="Prepared immutable dependency seed; prepare fetches here exclusively")
    result.add_argument("--cache-root", type=Path, help="Exclusively leased warm worker caches below tmp/")
    result.add_argument("--timeout", type=int)
    result.add_argument("--json", action="store_true")
    return result


def main(argv=None):
    arguments = parser().parse_args(argv)
    if min(arguments.jobs, arguments.test_threads, arguments.build_jobs, arguments.timeout or 1) < 1:
        raise SystemExit("Worker, thread and timeout values must be positive")
    cargo_home = (arguments.cargo_home or Path(os.environ.get("CARGO_HOME", ROOT / "cdk-rsx/.cargo-home"))).resolve()
    try:
        planning_source = source_identity(ROOT)
        configuration = read_toml(ROOT / "tools/tests.toml")
        if arguments.prose_only and (arguments.action != "plan" or not arguments.changed or arguments.plan):
            raise ValueError("--prose-only requires plan --changed")
        (ROOT / "tmp").mkdir(exist_ok=True)
        frozen = common_results.read_json(arguments.plan) if arguments.plan else None
        needs_native = frozen is None or any(task.get("rust") for task in frozen.get("tasks", []))
        cheap_tasks = None
        if frozen is None and arguments.changed and not any((arguments.suite, arguments.crate, arguments.task, arguments.all)):
            base, _, changed = impact.change_paths(ROOT, arguments.changed)
            cheap_tasks, _ = discover(ROOT, configuration, native=False)
            try:
                with impact.snapshot(ROOT, base) as old_root:
                    old_configuration = read_toml(old_root / "tools/tests.toml")
                    old_tasks, _ = discover(old_root, old_configuration, native=False)
                # External functional package inputs matter even when Cargo is
                # deliberately absent from this documentation preflight.
                declared = [Task("declared:" + name, "native", [], inputs=inputs)
                            for name, inputs in configuration.get("package_inputs", {}).items()]
                old_declared = [Task("declared:" + name, "native", [], inputs=inputs)
                                for name, inputs in old_configuration.get("package_inputs", {}).items()]
                if impact.prose_only(changed, cheap_tasks + declared, old_tasks + old_declared):
                    needs_native = False
                    arguments.prose_context = old_tasks
                else:
                    cheap_tasks = None
            except (ValueError, OSError, subprocess.SubprocessError):
                cheap_tasks = None
        if arguments.prose_only and needs_native:
            return 3
        with tempfile.TemporaryDirectory(prefix="planning-", dir=ROOT / "tmp") as temporary:
            env = pinned_environment(ROOT, Path(temporary)) if needs_native else dict(os.environ)
            env.update(CARGO_HOME=str(cargo_home), CARGO_NET_OFFLINE="true")
            arguments.metadata_env = env
            if arguments.action == "prepare":
                manifests = prepare(ROOT, configuration, cargo_home, env)
                print(json.dumps({"prepared": manifests, "cargoHome": str(cargo_home)}))
                return 0
            tasks, packages = (cheap_tasks, {}) if cheap_tasks is not None else discover(ROOT, configuration, env=env, native=needs_native)
            if needs_native:
                membership = impact.Graph(ROOT)
                membership.packages = {info["package_manifest"].relative_to(ROOT).as_posix(): info
                                       for info in packages.values()}
                membership.member_packages = {item["manifest"]: set() for item in configurations(configuration, packages)
                                              if not Path(item["manifest"]).is_absolute()}
                impact.validate_workspace_coverage(ROOT, membership, configuration.get("impact", {}).get("exclusions", {}))
            if arguments.plan:
                if arguments.changed or arguments.suite or arguments.crate or arguments.task or arguments.all:
                    raise ValueError("--plan cannot be combined with new selectors")
                plan = frozen
                identity = plan.get("identity", {})
                if identity.get("tested") != planning_source["commit"]:
                    raise ValueError("Frozen plan tested identity differs from actual checkout")
                for key, variable in (("base", "NEWSTACK_BASE_REVISION"), ("prHead", "NEWSTACK_PR_HEAD"), ("tested", "NEWSTACK_TESTED_REVISION")):
                    if variable in os.environ and identity.get(key) != (os.environ[variable] or None):
                        raise ValueError("Frozen plan identity differs from " + variable)
                if plan.get("source") != source_identity(ROOT):
                    raise ValueError("Frozen plan source differs from checkout")
                by_id = {task.id: task for task in tasks}
                entries = plan.get("tasks", [])
                identifiers = [entry["id"] for entry in entries]
                if len(identifiers) != len(set(identifiers)):
                    raise ValueError("Duplicate task in frozen plan")
                for entry in entries:
                    actual = task_description(by_id[entry["id"]])
                    if not needs_native:
                        # These impact-only fields were frozen by source identity;
                        # executing non-Rust plans must not require Cargo/compiler setup.
                        for key in ("packages", "inputs", "owner"):
                            actual[key] = entry[key]
                    if entry != actual:
                        raise ValueError("Task definition changed after planning: " + entry["id"])
                arguments.owned_tasks = partition(identifiers, arguments.shard)
                selected_ids = prerequisite_closure(tasks, arguments.owned_tasks)
                selected = [task for task in tasks if task.id in selected_ids]
            else:
                selected = select(tasks, packages, configuration, arguments, ROOT)
                plan = finish_plan(tasks, selected, arguments, ROOT)
            if source_identity(ROOT) != planning_source:
                raise ValueError("Source changed while creating/reading the task plan; replan")
            if arguments.action in ("list", "plan"):
                if arguments.json:
                    print(json.dumps(plan if arguments.action == "plan" else plan["tasks"], indent=2))
                else:
                    if arguments.action == "plan":
                        for reason in plan.get("fallbacks", []):
                            print(f"Conservative fallback: {reason}")
                    for task in selected:
                        print(f"{task.suite:17} {task.id}")
                        if arguments.action == "plan":
                            for reason in plan.get("reasons", {}).get(task.id, []):
                                print("  " + reason)
                    print(f"{len(selected)} selected tasks")
                return 0
        output = (arguments.output or ROOT / "tmp/tests" / (datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + uuid.uuid4().hex[:8])).resolve()
        if not output.is_relative_to(ROOT) or "tmp" not in output.relative_to(ROOT).parts:
            raise ValueError("--output must be a fresh directory under a repository tmp/ path")
        output.mkdir(parents=True, exist_ok=False)
        if cargo_home == output or cargo_home.is_relative_to(output):
            raise ValueError("Dependency seed must be outside fresh run output")
        report = {"schema": SCHEMA, "started": stamp(), "status": "running", "source": source_identity(ROOT), "plan": plan,
                  "ownedTasks": sorted(arguments.owned_tasks),
                  "selection": {key: getattr(arguments, key) for key in ("all", "suite", "crate", "task", "changed", "shard")},
                  "settings": {"jobs": arguments.jobs, "testThreads": arguments.test_threads, "buildJobs": arguments.build_jobs},
                  "scope": "Registered actions and their declared proof/benchmark scopes; no inferred full proof coverage."}
        if source_identity(ROOT) != plan["source"]:
            raise ValueError("Source changed after task planning; replan")
        runner = Runner(ROOT, output, jobs=arguments.jobs, test_threads=arguments.test_threads,
                        build_jobs=arguments.build_jobs, cargo_home=cargo_home, timeout=arguments.timeout,
                        cache_root=arguments.cache_root.resolve() if arguments.cache_root else None)
        report = runner.execute(selected, report)
        result = common_results.write_results(report, output, plan=plan)
        print(json.dumps({"status": result["status"], "counts": result["counts"], "results": str(output / "results.json")}))
        return 0 if result["status"] in common_results.SUCCESS else 1
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as error:
        print(f"Test runner: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
