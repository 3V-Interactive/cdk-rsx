"""Cargo-backed change planning. This module never builds or executes checks."""
from __future__ import annotations

from collections import defaultdict, deque
from contextlib import contextmanager
from dataclasses import dataclass, field
import fnmatch
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile


class PlanningError(ValueError):
    """The current source cannot produce a trustworthy impact plan."""


def _get(task, key, default=None):
    return task.get(key, default) if isinstance(task, dict) else getattr(task, key, default)


def _relative(root, path):
    path = Path(path)
    if not path.is_absolute():
        path = root / path
    try:
        return path.resolve().relative_to(root.resolve()).as_posix()
    except ValueError as error:
        raise PlanningError(f"Input is outside the repository: {path}") from error


def _git(root, *arguments):
    return subprocess.check_output(["git", *arguments], cwd=root, stderr=subprocess.PIPE)


@dataclass
class Graph:
    root: Path
    packages: dict = field(default_factory=dict)
    reverse: dict = field(default_factory=lambda: defaultdict(set))
    by_name: dict = field(default_factory=lambda: defaultdict(set))
    member_packages: dict = field(default_factory=lambda: defaultdict(set))

    def resolve(self, reference):
        """Accept a local manifest/directory or a unique package name."""
        value = str(reference)
        if value in self.packages:
            return value
        if value + "/Cargo.toml" in self.packages:
            return value + "/Cargo.toml"
        if Path(value).is_absolute():
            value = _relative(self.root, value)
            if value in self.packages:
                return value
            if value + "/Cargo.toml" in self.packages:
                return value + "/Cargo.toml"
        names = self.by_name.get(value, set())
        if len(names) == 1:
            return next(iter(names))
        if len(names) > 1:
            raise PlanningError(f"Ambiguous Cargo package {reference!r}; use its manifest path")
        raise PlanningError(f"Unknown Cargo package: {reference}")

    def roots(self, reference):
        value = str(reference)
        if Path(value).is_absolute():
            value = _relative(self.root, value)
        if value in self.member_packages:
            return set(self.member_packages[value])
        if value + "/Cargo.toml" in self.member_packages:
            return set(self.member_packages[value + "/Cargo.toml"])
        return {self.resolve(reference)}

    def owner(self, path):
        candidates = [key for key in self.packages
                      if path == key or path.startswith(key.removesuffix("Cargo.toml"))]
        return max(candidates, key=len) if candidates else None

    def affected(self, owners):
        result, pending = set(owners), deque(owners)
        while pending:
            for consumer in self.reverse.get(pending.popleft(), ()):
                if consumer not in result:
                    result.add(consumer)
                    pending.append(consumer)
        return result

    def workspace_owners(self, path):
        """Workspace manifests/locks/configuration affect every member."""
        result = set()
        for manifest, members in self.member_packages.items():
            parent = Path(manifest).parent
            shared = {manifest, (parent / "Cargo.lock").as_posix(),
                      (parent / "rust-toolchain.toml").as_posix(),
                      (parent / ".cargo/config.toml").as_posix()}
            if path in shared:
                result.update(members)
        return result


def configuration(value):
    value = {"manifest": str(value)} if isinstance(value, (str, Path)) else dict(value)
    manifest = value.get("manifest", value.get("manifest_path"))
    if not manifest:
        raise PlanningError("A Cargo configuration needs a manifest")
    features = value.get("features", ())
    features = features.replace(",", " ").split() if isinstance(features, str) else features
    return {"manifest": str(manifest), "features": tuple(sorted(set(features))),
            "no_default_features": bool(value.get("no_default_features", False))}


class Metadata:
    """One command's resolved metadata cache; package IDs remain opaque."""
    def __init__(self, root, env=None, cargo="cargo"):
        self.root, self.env, self.cargo = Path(root).resolve(), env, str(cargo)
        self.cache = {}

    def read(self, value, *, no_deps=False):
        config = configuration(value)
        manifest = _relative(self.root, config["manifest"])
        key = (manifest, config["features"], config["no_default_features"], no_deps)
        if key not in self.cache:
            command = [self.cargo, "metadata", "--manifest-path", str(self.root / manifest),
                       "--format-version", "1", "--locked", "--offline"]
            if no_deps:
                command += ["--no-deps"]
            if config["features"]:
                command += ["--features", ",".join(config["features"])]
            if config["no_default_features"]:
                command += ["--no-default-features"]
            try:
                completed = subprocess.run(command, cwd=self.root, env=self.env, capture_output=True,
                                           text=True, check=True, timeout=120)
                data = json.loads(completed.stdout)
                if not no_deps and not isinstance(data.get("resolve", {}).get("nodes"), list):
                    raise ValueError("resolved nodes missing; --no-deps is not an impact graph")
                if not isinstance(data.get("packages"), list) or not isinstance(data.get("workspace_members"), list):
                    raise ValueError("Cargo workspace package membership is missing")
            except (OSError, subprocess.SubprocessError, ValueError, AttributeError) as error:
                detail = getattr(error, "stderr", "") or str(error)
                raise PlanningError(f"Cargo metadata failed for {manifest}: {detail[-2500:]}") from error
            self.cache[key] = data
        return self.cache[key]


def add_metadata(graph, data):
    ids = {}
    workspace = _relative(graph.root, Path(data["workspace_root"]) / "Cargo.toml")
    for package in data["packages"]:
        manifest = Path(package["manifest_path"]).resolve()
        # Registry dependencies are edges inside this resolve, but not repository
        # change owners. Local path patches and vendor members remain owners.
        if not manifest.is_relative_to(graph.root):
            ids[package["id"]] = "external:" + package["id"]
            continue
        key = manifest.relative_to(graph.root).as_posix()
        ids[package["id"]] = key
        graph.packages[key] = {"name": package["name"], "path": manifest.parent,
                               "manifest": graph.root / workspace,
                               "package_manifest": manifest, "metadata": package,
                               "data": {"package": package}}
        graph.by_name[package["name"]].add(key)
    for member in data["workspace_members"]:
        if member in ids:
            graph.member_packages[workspace].add(ids[member])
    for node in data["resolve"]["nodes"]:
        consumer = ids.get(node["id"])
        if consumer:
            for dependency in node.get("deps", []):
                provider = ids.get(dependency["pkg"])
                if provider:
                    graph.reverse[provider].add(consumer)
    return graph


def load_graph(root, configurations, env=None, cargo="cargo", metadata=None):
    graph = Graph(Path(root).resolve())
    reader = metadata or Metadata(root, env=env, cargo=cargo)
    for config in configurations:
        add_metadata(graph, reader.read(config))
    return graph


def workspace_packages(root, manifest, env=None, cargo="cargo", metadata=None):
    """Cheap discovery from Cargo membership; dependency resolution is separate."""
    root = Path(root).resolve()
    reader = metadata or Metadata(root, env=env, cargo=cargo)
    data = reader.read(manifest, no_deps=True)
    members = set(data["workspace_members"])
    workspace = Path(data["workspace_root"]) / "Cargo.toml"
    result = {}
    for package in data["packages"]:
        if package["id"] not in members:
            continue
        package_manifest = Path(package["manifest_path"]).resolve()
        if not package_manifest.is_relative_to(root):
            raise PlanningError(f"Workspace member is outside repository: {package_manifest}")
        info = {"name": package["name"], "path": package_manifest.parent,
                "manifest": workspace, "package_manifest": package_manifest,
                "metadata": package, "data": {"package": package}}
        if package["name"] in result:
            raise PlanningError(f"Duplicate native package name: {package['name']}")
        result[package["name"]] = info
    return result


def change_paths(root, reference):
    root = Path(root).resolve()
    base = _git(root, "merge-base", reference, "HEAD").decode().strip()
    head = _git(root, "rev-parse", "HEAD").decode().strip()
    # --no-renames intentionally represents both old and new names as D/A.
    paths = _git(root, "diff", "--no-renames", "--name-only", "-z", base, "--").decode().split("\0")
    paths += _git(root, "ls-files", "--others", "--exclude-standard", "-z").decode().split("\0")
    return base, head, sorted(set(filter(None, paths)))


@contextmanager
def snapshot(root, revision):
    """Read a frozen source/index without modifying an existing worktree."""
    root = Path(root).resolve()
    revision = _git(root, "rev-parse", "--verify", revision + "^{commit}").decode().strip()
    objects = _git(root, "rev-parse", "--git-path", "objects").decode().strip()
    objects = (root / objects).resolve()
    with tempfile.TemporaryDirectory(prefix="newstack-impact-") as temporary:
        destination = Path(temporary) / "source"
        destination.mkdir()
        process = subprocess.Popen(["git", "archive", revision], cwd=root, stdout=subprocess.PIPE,
                                   stderr=subprocess.PIPE)
        try:
            try:
                with tarfile.open(fileobj=process.stdout, mode="r|") as archive:
                    archive.extractall(destination, filter="data")
            except (tarfile.TarError, OSError) as error:
                raise PlanningError(f"Cannot materialize safe base source: {error}") from error
            error = process.stderr.read()
            if process.wait() != 0:
                raise PlanningError(f"Cannot read base source: {error.decode(errors='replace')}")
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            process.stdout.close()
            process.stderr.close()
        # Inventories using git ls-files must see the base index, not the current
        # checkout's parent index. This private metadata shares only read-only objects.
        _git(destination, "init", "--quiet")
        alternate = destination / ".git/objects/info/alternates"
        alternate.write_text(str(objects) + "\n")
        _git(destination, "read-tree", revision)
        (destination / ".git/HEAD").write_text(revision + "\n")
        yield destination


def _matches(path, pattern):
    pattern = str(pattern).replace(os.sep, "/").removeprefix("./").rstrip("/")
    if any(part == ".." for part in Path(pattern).parts) or Path(pattern).is_absolute():
        raise PlanningError(f"Task inputs must be repository-relative: {pattern}")
    options = {pattern}
    while any("**/" in option for option in options):
        expanded = options | {option.replace("**/", "", 1) for option in options if "**/" in option}
        if expanded == options:
            break
        options = expanded
    return path == pattern or path.startswith(pattern + "/") or any(fnmatch.fnmatchcase(path, p) for p in options)


def prose(path):
    value = Path(path)
    known_name = (value.name in {"AGENTS.md", "README.md", "LICENSE", "NOTICE", "COPYING", "tsys.md",
                                "CHANGELOG.md", "CONTRIBUTING.md", "SECURITY.md", "UPSTREAM.md", "TODO.md"}
                  or value.name.startswith(("README.", "LICENSE.", "NOTICE."))
                  and value.suffix.lower() in {".md", ".txt", ".rst", ".markdown"})
    documentation = path.startswith("docs/") or "/docs/" in path
    # Verification scope notes may be theorem premises, not ordinary guidance.
    if path.startswith("verification/docs/"):
        documentation = False
    return known_name or documentation and value.suffix.lower() in {".md", ".txt", ".rst"}


def _functional_text(pattern):
    """A broad owner directory must not make its README an executable input."""
    return Path(str(pattern)).suffix.lower() in {".md", ".txt", ".rst", ".hex"}


def _task_roots(task, graph):
    refs = list(_get(task, "packages", ()) or ())
    if not refs and _get(task, "owner"):
        refs = [_get(task, "owner")]
    return set().union(*(graph.roots(value) for value in refs)) if refs else set()


def _input_patterns(task):
    return list(_get(task, "inputs", ()) or ())


def prose_only(changed_paths, tasks, old_tasks=None):
    """Whether non-native inventories prove that Cargo setup is unnecessary.

    Missing base descriptions cannot prove absence of an old functional input.
    Native discovery also supplies doctest inputs, so source-owner prose stays on
    the normal path when only non-native inventories are available here.
    """
    if old_tasks is None:
        return False
    descriptions = [*tasks, *old_tasks]
    for raw_path in changed_paths:
        path = str(raw_path).replace(os.sep, "/")
        if not (prose(path) or path.startswith("research/")):
            return False
        if path.startswith(("cdk-rsx/", "benches/", "tests/")):
            return False
        for task in descriptions:
            if _get(task, "suite") == "static":
                continue
            for pattern in _input_patterns(task):
                if _matches(path, pattern) and (not prose(path) or _functional_text(pattern)):
                    return False
    return True


def validate_workspace_coverage(root, graph, exclusions=None):
    """Reject authored Cargo areas which no registered resolve discovers.

    Cargo owns member discovery; this check only compares its manifest set with
    Git's authored files. Proof and research toolchains have separate owners.
    Intentional product/test/benchmark exclusions need an explained registry
    entry, rather than silently treating every nested manifest as covered by its
    nearest registered ancestor.
    """
    root = Path(root).resolve()
    exclusions = exclusions or {}
    if not isinstance(exclusions, dict):
        raise PlanningError("Cargo coverage exclusions must map paths/globs to reasons")
    for pattern, reason in exclusions.items():
        _matches("", pattern)
        if not isinstance(reason, str) or not reason.strip():
            raise PlanningError(f"Cargo coverage exclusion needs a reason: {pattern}")
    known = set(graph.packages) | set(graph.member_packages)
    authored = _git(root, "ls-files", "--cached", "--others", "--exclude-standard", "-z")
    missing = []
    for name in sorted(set(authored.decode().split("\0"))):
        path = Path(name)
        if (not name or path.name != "Cargo.toml" or path.parts[0] not in {"cdk-rsx", "benches", "tests"}
                or not (root / path).is_file() or name in known):
            continue
        if not any(_matches(name, pattern) for pattern in exclusions):
            missing.append(name)
    if missing:
        raise PlanningError("Unregistered Cargo source areas: " + ", ".join(missing)
                            + "; register their workspace in tools/tests.toml or explain an exclusion")


def validate_tasks(root, tasks, graph):
    """Check registered impacts/prerequisites without executing a task."""
    root = Path(root).resolve()
    by_id = {_get(task, "id"): task for task in tasks}
    if len(by_id) != len(tasks):
        raise PlanningError("Duplicate task ID")
    for name, task in by_id.items():
        _task_roots(task, graph)
        for pattern in _input_patterns(task):
            _matches("", pattern)  # validate relative geometry, even when nothing changed
            prefix = []
            for part in Path(pattern).parts:
                if any(char in part for char in "*?["):
                    break
                prefix.append(part)
            if prefix and not (root.joinpath(*prefix)).exists():
                raise PlanningError(f"Missing task input root for {name}: {pattern}")
        missing = set(_get(task, "dependencies", ())) - by_id.keys()
        if missing:
            raise PlanningError(f"Unknown prerequisite for {name}: {', '.join(sorted(missing))}")
    completed = set()
    def visit(name, pending):
        if name in pending:
            raise PlanningError(f"Cyclic task prerequisites: {name}")
        if name not in completed:
            for dependency in _get(by_id[name], "dependencies", ()):
                visit(dependency, pending | {name})
            completed.add(name)
    for name in by_id:
        visit(name, set())


def reason_summary(reasons, *, fallback):
    """Bound repeated diagnostics after selection. Full inputs and fallbacks stay on the plan."""
    ordered = sorted(reasons)
    if len(ordered) > 16:
        ordered = ordered[:16] + [f"{len(ordered) - 16} more matches (see changed inputs)"]
    if fallback:
        ordered.append("conservative fallback: see plan fallbacks")
    return ordered


def select_changes(root, tasks, graph, reference=None, *, default_ids=None, old_tasks=None,
                   old_graph=None, changed_paths=None, notes=()):
    """Return JSON-safe selected IDs/reasons; callers execute this plan unchanged."""
    root = Path(root).resolve()
    current = {_get(task, "id"): task for task in tasks}
    if len(current) != len(tasks):
        raise PlanningError("Duplicate task ID")
    eligible = set(current) if default_ids is None else set(default_ids)
    if eligible - current.keys():
        raise PlanningError("Unknown eligible task IDs")
    if changed_paths is None:
        if not reference:
            raise PlanningError("A comparison reference is required")
        base, head, changed_paths = change_paths(root, reference)
    else:
        base = head = None
        changed_paths = sorted(set(changed_paths))
    changed_paths = [str(path).replace(os.sep, "/") for path in changed_paths]
    sources = [(current, graph)]
    if old_tasks is not None and old_graph is not None:
        sources.append(({_get(task, "id"): task for task in old_tasks}, old_graph))
    reasons, fallbacks = defaultdict(set), list(notes)
    reverse_tasks = defaultdict(set)
    changed_owners = []
    global_change = any(path.startswith(("tools/", "cdk-rsx/tools/")) and not prose(path)
                        or path.startswith(".github/workflows/") and Path(path).suffix in {".yml", ".yaml"}
                        for path in changed_paths)
    functional_paths = []
    # Many verification tasks share the same source inventories. Evaluate
    # each pattern once per changed path across both revisions of the graph.
    patterns = {p for descriptions, _ in sources for task in descriptions.values()
                for p in _input_patterns(task)}
    for path in changed_paths:
        text = prose(path)
        matches = {p for p in patterns if _matches(path, p) and (not text or _functional_text(p))}
        matched = False
        explicit = False
        for descriptions, context in sources:
            for name, task in descriptions.items():
                if not matches.isdisjoint(_input_patterns(task)):
                    reasons[name].add(f"input: {path}")
                    # Repository boundary/link checks observe wide directories;
                    # that observation cannot certify who executes a new input.
                    if _get(task, "suite") != "static":
                        explicit = matched = True
                    # A library's declared functional input can live outside its
                    # directory or use a prose suffix. Its consumers still rebuild.
                    # Pure doctest/proof inputs have no product package attachment.
                    roots = _task_roots(task, context)
                    if roots:
                        changed_owners.append((descriptions, context, roots, path))
        # Historical research is not executable unless a task declares reading it.
        if text or path.startswith("research/") and not explicit:
            if text and explicit:
                functional_paths.append(path)
            for name, task in current.items():
                if _get(task, "suite") == "static" and name in {"static:docs", "static:research"}:
                    reasons[name].add(f"documentation: {path}")
            continue
        functional_paths.append(path)
        for descriptions, context in sources:
            owners = context.workspace_owners(path)
            owner = context.owner(path)
            if owner:
                owners.add(owner)
            if owners:
                changed_owners.append((descriptions, context, owners, path))
                matched = True
        if not matched:
            fallbacks.append(f"unknown functional owner: {path}")
    if functional_paths and (old_tasks is None or old_graph is None):
        fallbacks.append("base input/graph description unavailable")
    for descriptions, context, owners, path in changed_owners:
        affected = context.affected(owners)
        for name, task in descriptions.items():
            roots = _task_roots(task, context)
            common = roots & affected
            if common:
                reasons[name].add(f"{path} -> {', '.join(sorted(common))}")
    for descriptions, _ in sources:
        for name, task in descriptions.items():
            for dependency in _get(task, "dependencies", ()):
                reverse_tasks[dependency].add(name)
    pending = deque(reasons)
    while pending:
        provider = pending.popleft()
        for consumer in reverse_tasks[provider]:
            if consumer not in reasons:
                reasons[consumer].add(f"prerequisite changed: {provider}")
                pending.append(consumer)
    if global_change:
        fallbacks.append("shared tooling/build/environment/workflow changed")
    selected = eligible.copy() if fallbacks else set(reasons) & eligible
    removed = sorted(set(reasons) - current.keys())
    pending = deque(selected)
    while pending:
        name = pending.popleft()
        for dependency in _get(current[name], "dependencies", ()):
            if dependency not in current:
                raise PlanningError(f"Unknown prerequisite {dependency} for {name}")
            if dependency not in selected:
                selected.add(dependency)
                reasons[dependency].add(f"required by: {name}")
                pending.append(dependency)
    return {"schema": "newstack-impact-v1", "base": base, "head": head,
            "changed": changed_paths, "selected": sorted(selected),
            "reasons": {name: reason_summary(reasons[name], fallback=bool(fallbacks) and name in eligible)
                        for name in sorted(selected)},
            "removedTasks": removed, "fallbacks": sorted(set(fallbacks))}
