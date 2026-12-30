#!/usr/bin/env python3
"""Build one cdk-rsx application and its descriptor-derived Wire interface.

Application/SDK inputs must stay fixed for the complete pipeline. Advisory locks
coordinate cooperating builders, not bare Cargo commands or source edits. Named
outputs are replaceable; readers need the destination lock or their own snapshot.
"""

import argparse
import base64
from collections import defaultdict
from contextlib import contextmanager, ExitStack
import fcntl
import gzip
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import tomllib

SDK = Path(__file__).resolve().parents[1]
if str(SDK / "tools") not in sys.path:
    sys.path.insert(0, str(SDK / "tools"))
from compatibility import (PACKAGE_ROOTS_ENV, build_context, canonical_bytes, load_document,
                           load_registry, merge_aliases, tooling_fingerprint, validate_inventory,
                           verified_sdk_packages)
WASM_TARGET = "wasm64-unknown-unknown"
BUILD_STD_CRATES = "std,panic_abort"
WASM_TARGETS = (WASM_TARGET, "wasm32-unknown-unknown")


def lock_path(directory, *identity):
    """One registry for physical output namespaces, independent of features/pkg."""
    digest = hashlib.sha256(json.dumps(identity).encode()).hexdigest()
    return Path(directory).resolve() / ".cdk-rsx-build-locks" / f"{digest}.lock"


def library_lock(target_directory, name):
    # One gate covers native and Wasm release library outputs.
    return lock_path(target_directory, "release", "library", name)


@contextmanager
def locked(paths):
    """Close our references, never unlink/unlock an inode still held by a child."""
    with ExitStack() as stack:
        descriptors = []
        for path in sorted(set(paths)):
            path.parent.mkdir(parents=True, exist_ok=True)
            handle = stack.enter_context(path.open("a+b"))
            fcntl.flock(handle, fcntl.LOCK_EX)
            descriptors.append(handle.fileno())
        yield tuple(descriptors)


def materialize_compatibility_aliases(target_directory, payload):
    """Keep the tracked alias-file path stable for identical semantic bytes.

    Cache entries are immutable build outputs, not source/approval evidence.
    Publish a complete private file by exclusive link; never replace a hit.
    """
    target_directory = Path(target_directory).resolve()
    digest = hashlib.sha256(payload).hexdigest()
    directory = target_directory / ".cdk-rsx-compat-aliases"
    destination = directory / f"{digest}.json"

    def verify():
        if (destination.is_symlink() or not destination.is_file()
                or destination.read_bytes() != payload):
            raise ValueError(f"compatibility alias cache differs from its digest: {destination}")

    with locked([lock_path(target_directory, "compatibility-aliases", digest)]):
        if directory.is_symlink():
            raise ValueError(f"compatibility alias cache cannot be a symlink: {directory}")
        directory.mkdir(parents=True, exist_ok=True)
        if destination.exists() or destination.is_symlink():
            verify()
            return destination
        with tempfile.TemporaryDirectory(prefix=".publish-", dir=directory) as temporary:
            staged = Path(temporary) / "aliases.json"
            staged.write_bytes(payload)
            try:
                os.link(staged, destination)
            except FileExistsError:
                pass  # An immutable concurrent publication must still match.
            verify()
    return destination


def execute(argv, *, cwd, env, capture=False, capture_stderr=False, pass_fds=()):
    # Shared-path writers retain the same open-file-description locks if this
    # Python process is killed. Normal cancellation kills/reaps its process group.
    command = list(map(str, argv))
    with subprocess.Popen(command, cwd=cwd, env=env, text=True, pass_fds=pass_fds,
                          start_new_session=True, stdout=subprocess.PIPE if capture else None,
                          stderr=subprocess.PIPE if capture_stderr else None) as child:
        try:
            stdout, stderr = child.communicate()
        except BaseException:
            try:
                os.killpg(child.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            child.wait()
            raise
        return subprocess.CompletedProcess(command, child.returncode, stdout, stderr)


def run(argv, *, cwd, env, capture=False, capture_stderr=False, label=None, pass_fds=()):
    print("+ " + (label or shlex.join(map(str, argv))), file=sys.stderr, flush=True)
    result = execute(argv, cwd=cwd, env=env, capture=capture, capture_stderr=capture_stderr,
                     pass_fds=pass_fds)
    if result.stderr:
        print(result.stderr, file=sys.stderr, end="", flush=True)
    result.check_returncode()
    return result.stdout


def cargo_metadata(cargo, manifest, options, *, stage, env, pass_fds=()):
    command = [cargo, "metadata", "--format-version=1", "--manifest-path", manifest, *options]
    try:
        return json.loads(run(command, cwd=manifest.parent, env=env, capture=True,
                              capture_stderr=True, pass_fds=pass_fds))
    except subprocess.CalledProcessError as error:
        diagnostic = error.stderr or ""
        missing_archive = "attempting to make an HTTP request, but --offline was specified" in diagnostic
        missing_index_entry = "offline mode (via `--offline`)" in diagnostic and (
            "no matching package named " in diagnostic
            or "failed to select a version for the requirement " in diagnostic
        )
        if missing_archive or missing_index_entry:
            fetch = shlex.join(["cargo", "fetch", "--locked", "--manifest-path", str(manifest)])
            print(f"build-app: {stage} Cargo metadata could not resolve offline dependencies. "
                  f"Run this command with the pinned SDK environment and the same CARGO_HOME.\n  {fetch}",
                  file=sys.stderr, flush=True)
        raise


def cargo_build(cargo, arguments, *, cwd, env, pass_fds=()):
    """Use Cargo's artifact addresses, never guess filenames from package names."""
    command = list(map(str, [cargo, "build", *arguments, "--message-format=json-render-diagnostics"]))
    print("+ " + shlex.join(command), file=sys.stderr, flush=True)
    result = execute(command, cwd=cwd, env=env, capture=True, pass_fds=pass_fds)
    messages = [json.loads(line) for line in result.stdout.splitlines() if line.startswith("{")]
    for message in messages:
        if message.get("reason") == "compiler-message":
            print(message["message"].get("rendered", ""), file=sys.stderr, end="")
    result.check_returncode()
    return messages


def artifact(messages, package_id, target_name, suffix):
    candidates = [
        (Path(filename), message)
        for message in messages
        if message.get("reason") == "compiler-artifact"
        and message["package_id"] == package_id
        and message["target"]["name"] == target_name
        for filename in message["filenames"]
        if filename.endswith(suffix)
    ]
    if len(candidates) != 1:
        raise ValueError(f"Cargo did not report one {suffix} artifact for {target_name}")
    return candidates[0]


def select_package(metadata, manifest, requested):
    members = [p for p in metadata["packages"] if p["id"] in metadata["workspace_members"]]
    if requested:
        candidates = [p for p in members if p["name"] == requested]
    else:
        candidates = [p for p in members if Path(p["manifest_path"]).resolve() == manifest]
        if not candidates:
            candidates = [p for p in members if p["id"] in metadata["workspace_default_members"]]
    if len(candidates) != 1:
        names = ", ".join(p["name"] for p in members)
        raise ValueError(f"select one application with --package (workspace packages: {names})")
    package = candidates[0]
    libraries = [t for t in package["targets"] if "cdylib" in t["crate_types"]]
    if len(libraries) != 1 or "rlib" not in libraries[0]["crate_types"]:
        raise ValueError('the application needs [lib] crate-type = ["cdylib", "rlib"]')
    return package, libraries[0]


def tool_outputs(metadata, target_directory, host):
    packages = [p for p in metadata["packages"] if p["name"] == "cdk-rsx-wasm"
                and p["id"] in metadata["workspace_members"]]
    if len(packages) != 1:
        raise ValueError("SDK metadata must select one cdk-rsx-wasm package")
    package = packages[0]
    paths = []
    for target in package["targets"]:
        if "bin" in target["kind"]:
            paths.append(lock_path(target_directory, "release", "binary", host, target["name"]))
        elif set(target["kind"]) & {"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"}:
            paths.append(library_lock(target_directory, target["name"]))
    return package, paths


def native_interface(cargo, common, host, manifest, native_env, pass_fds, package, library, did_path):
    """Export this revision's interface from the original application's native rlib."""
    rustc = native_env["RUSTC"]
    native = cargo_build(cargo, [*common, "--target", host], cwd=manifest.parent,
                         env=native_env, pass_fds=pass_fds)
    rmeta, native_app = artifact(native, package["id"], library["name"], ".rmeta")
    rlib, _ = artifact(native, package["id"], library["name"], ".rlib")
    with tempfile.TemporaryDirectory(prefix="cdk-rsx-wire-", dir=native_env["TMPDIR"]) as temporary:
        driver = Path(temporary) / "main.rs"
        driver.write_text(
            "extern crate rsx_app;\n"
            "unsafe extern \"Rust\" {\n"
            "    fn __cdk_rsx_wire_interface() -> Result<String, String>;\n"
            "}\n"
            "fn main() -> Result<(), Box<dyn std::error::Error>> {\n"
            "    // SAFETY: the linked root exports this exact Rust signature.\n"
            "    println!(\"{}\", unsafe { __cdk_rsx_wire_interface()? });\n"
            "    Ok(())\n}\n"
        )
        executable = Path(temporary) / "wire-interface"
        search_paths = set()
        for message in native:
            if message.get("reason") == "build-script-executed":
                search_paths.update(message["linked_paths"])
            elif message.get("reason") == "compiler-artifact":
                search_paths.update(f"dependency={Path(path).parent}" for path in message["filenames"])
        link_options = [option for path in sorted(search_paths) for option in ("-L", path)]
        run([rustc, "--edition=2024", "--target", host, driver,
             "--extern", f"rsx_app={rmeta}", "--extern", f"rsx_app={rlib}",
             *link_options, "-o", executable], cwd=manifest.parent, env=native_env,
            label="link generated native Wire descriptor driver", pass_fds=pass_fds)
        did_path.write_text(run([executable], cwd=manifest.parent, env=native_env,
                                capture=True, pass_fds=pass_fds))
    return native_app


def wasm_application(cargo, common, manifest, env, pass_fds, package, library, package_config):
    messages = cargo_build(cargo, [*common, "--config", package_config,
                                 "--target", env["CARGO_BUILD_TARGET"], f"-Zbuild-std={BUILD_STD_CRATES}"],
                           cwd=manifest.parent, env=env, pass_fds=pass_fds)
    path, application = artifact(messages, package["id"], library["name"], ".wasm")
    application = dict(application, generated_source_directories=sorted({
        message["out_dir"] for message in messages
        if message.get("reason") == "build-script-executed" and message.get("out_dir")
    }))
    return path, application


def record(path, *, published=None):
    path = Path(path).resolve()
    data = path.read_bytes()
    return {"path": str(Path(published).resolve() if published else path),
            "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def inherited_manifests(manifest):
    """Pin these local workspace manifests without archiving unrelated siblings."""
    def inherits(table):
        return (table.get("workspace") is True
                or any(inherits(value) for value in table.values() if isinstance(value, dict)))

    for directory in manifest.parents:
        candidate = directory / "Cargo.toml"
        if candidate != manifest and not candidate.is_file():
            continue
        document = tomllib.loads(candidate.read_text(encoding="utf-8-sig"))
        package = document.get("package", document.get("project", {}))
        if "workspace" in document or "workspace" in package:
            if candidate != manifest:
                yield candidate.resolve()
            if "workspace" in package:
                yield (directory / package["workspace"] / "Cargo.toml").resolve(strict=True)
            return
        package.pop("metadata", None)
        if candidate == manifest and not inherits(document):
            return
    raise ValueError(f"cannot locate workspace inherited by {manifest}")


def generated_directories(metadata, directories):
    """Exclude declared outputs without hiding Cargo or canonical builder inputs."""
    roots = sorted({Path(path).resolve() for path in directories})
    if not roots:
        return roots
    files = {Path(__file__).resolve(), SDK / "tools/env.sh"}
    source_roots = {SDK / "tools"}
    workspaces = {SDK.resolve()}
    for document in metadata:
        if document.get("workspace_root"):
            workspaces.add(Path(document["workspace_root"]).resolve())
        for package in document["packages"]:
            manifest = Path(package["manifest_path"]).resolve()
            files.add(manifest)
            if package.get("source") is None:
                files.update(inherited_manifests(manifest))
            source_roots.add(manifest.parent / "src")
            for target in package["targets"]:
                source = Path(target["src_path"]).resolve()
                files.add(source)
                # A root-level lib.rs/build.rs shares its directory with outputs.
                # Protect that entry file, and every distinct source directory.
                if source.parent != manifest.parent:
                    source_roots.add(source.parent)
    for workspace in workspaces:
        files.update(workspace / name for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"))
        for ancestor in (workspace, *workspace.parents):
            files.update(ancestor / name for name in (".cargo/config", ".cargo/config.toml"))
    files = {path.resolve() for path in files}
    source_roots = {path.resolve() for path in source_roots}
    for root in roots:
        if root.exists() and not root.is_dir():
            raise ValueError(f"--generated-dir must name a directory: {root}")
        hidden = next((path for path in sorted(files) if path.is_relative_to(root)), None)
        if hidden is None:
            hidden = next((path for path in sorted(source_roots)
                           if path.is_relative_to(root) or root.is_relative_to(path)), None)
        if hidden is not None:
            raise ValueError(f"--generated-dir {root} overlaps a build input: {hidden}")
    return roots


def source_snapshot(metadata, *, output, target, cargo_home, extra_files=(), generated_dirs=(),
                    debug_sources=False, rust_sources=None):
    """Pin local Cargo packages, workspace manifests and effective configuration.

    Debug bundles additionally pin dependency and standard-library sources.
    Generated OUT_DIR Rust is captured separately from the exact Wasm build.
    """
    excluded = [Path(path).resolve() for path in
                (output, target, SDK / ".rustup", SDK / "tmp")]
    excluded.extend(generated_directories(metadata, generated_dirs))
    if not debug_sources:
        excluded.append(Path(cargo_home).resolve())
    files = {Path(__file__).resolve()}
    files.update(Path(path).resolve() for path in extra_files)
    workspaces = {SDK.resolve()}
    for document in metadata:
        if document.get("workspace_root"):
            workspaces.add(Path(document["workspace_root"]).resolve())
        for package in document["packages"]:
            if package.get("source") is not None and not debug_sources:
                continue
            manifest = Path(package["manifest_path"]).resolve()
            if package.get("source") is None:
                files.update(inherited_manifests(manifest))
            root = manifest.parent
            sources = {root / "src"}
            for entry in package["targets"]:
                source = Path(entry["src_path"])
                script = "custom-build" in entry["kind"] and source.parent == root
                sources.add(source if script else source.parent)
            for current, directories, names in os.walk(root):
                current = Path(current)
                # Resolving links erases which module a source path selected.
                if package.get("source") is None:
                    for name in directories + names:
                        path = current / name
                        if path.is_symlink() and any(
                                path.is_relative_to(src) or src.is_relative_to(path) for src in sources):
                            raise ValueError(f"cannot track a symlink in Rust sources: {path}")
                directories[:] = sorted(name for name in directories
                    if name not in (".git", ".rustup", ".cargo-home", "node_modules", "__pycache__")
                    and not any((current / name).resolve().is_relative_to(path) for path in excluded))
                files.update(current / name for name in names
                    if not name.endswith((".pyc", ".pyo")) and (current / name).is_file())
    for workspace in workspaces:
        files.update(path for path in (workspace / "Cargo.toml", workspace / "Cargo.lock",
                                      workspace / "rust-toolchain.toml") if path.is_file())
        for ancestor in (workspace, *workspace.parents):
            files.update(path for path in (ancestor / ".cargo/config", ancestor / ".cargo/config.toml")
                         if path.is_file())
    files.update(path for path in (Path(cargo_home) / "config", Path(cargo_home) / "config.toml",
                                  SDK / "tools/env.sh") if path.is_file())
    if debug_sources and rust_sources:
        files.update((Path(rust_sources) / "library").rglob("*.rs"))
    return [record(path) for path in sorted(files)]


def first_source_difference(before, after):
    if before == after:
        return None

    previous = defaultdict(list)
    current = defaultdict(list)
    for snapshot, by_path in ((before, previous), (after, current)):
        for row in snapshot:
            by_path[row["path"]].append(row)
    for path in sorted(previous.keys() | current.keys()):
        if path not in previous:
            return "added", path
        if path not in current:
            return "removed", path
        if previous[path] != current[path]:
            return "changed", path

    # Paths resolved through aliases can change order in the recorded snapshot.
    return "reordered", next(new["path"] for old, new in zip(before, after) if old != new)


def write_gzip(path, value):
    Path(path).write_bytes(gzip.compress(json.dumps(value, separators=(",", ":")).encode(), mtime=0))


def write_source_archive(path, archive):
    write_gzip(path, archive)
    path.chmod(0o600)


def archive_sources(sources):
    root = Path(os.path.commonpath([str(Path(row["path"]).parent) for row in sources]))
    files = []
    for row in sources:
        path = Path(row["path"])
        data = path.read_bytes()
        if len(data) != row["bytes"] or hashlib.sha256(data).hexdigest() != row["sha256"]:
            raise ValueError(f"source changed during build: {path}")
        files.append({"path": str(path.relative_to(root)), "bytes": len(data),
                      "sha256": row["sha256"], "contents_base64": base64.b64encode(data).decode()})
    return {"format": "cdk-rsx-exact-source-v1", "recorded_build_root": str(root) + "/", "files": files}


def source_remappings(metadata, cargo_home, target, rust_sources):
    """Give every local Cargo source a stable path without changing known roots."""
    remappings = list({
        (str(SDK.resolve()), "/icrustmem"), (str(Path(cargo_home).resolve()), "/cargo"),
        (str(Path(target).resolve()), "/build"), (str(Path(rust_sources).resolve()), "/rust-src"),
    })

    def covered(path, roots):
        return any(path.is_relative_to(root) for root, _ in roots)

    workspace = Path(metadata["workspace_root"]).resolve()
    if not covered(workspace, remappings):
        remappings.append((str(workspace), "/workspace"))
    roots = tuple(remappings)
    local = {}
    for package in metadata["packages"]:
        if package.get("source") is not None:
            continue
        directory = Path(package["manifest_path"]).resolve().parent
        if covered(directory, roots):
            continue
        logical = f"/packages/{package['name']}-{package['version']}"
        previous = local.setdefault(logical, str(directory))
        if previous != str(directory):
            raise ValueError(f"local package path mapping {logical} is ambiguous: {previous}, {directory}")
    remappings.extend((physical, logical) for logical, physical in sorted(local.items()))
    # Prefix length controls precedence. Unrelated equal-length prefixes need
    # a stable order too because the ABI class hashes the complete Rust flags.
    return sorted(remappings, key=lambda pair: (len(pair[0]), pair[1], pair[0]))


def debug_source_archive(sources, generated_directories, remappings, installed_sha256):
    """Archive compiled inputs and exact OUT_DIR Rust, never browse live files."""
    rows = {row["path"]: row for row in sources}
    for directory in generated_directories:
        for path in Path(directory).rglob("*"):
            if path.is_file() and (path.suffix == ".rs" or path.name.endswith(".rs.map.json")):
                rows[str(path.resolve())] = record(path)
    files = []
    for row in sorted(rows.values(), key=lambda row: row["path"]):
        path = Path(row["path"])
        data = path.read_bytes()
        if len(data) != row["bytes"] or hashlib.sha256(data).hexdigest() != row["sha256"]:
            raise ValueError(f"source changed before debug archive: {path}")
        logical = str(path)
        for physical, prefix in sorted(remappings, key=lambda pair: len(pair[0]), reverse=True):
            if path.is_relative_to(physical):
                logical = str(Path(prefix) / path.relative_to(physical))
                break
        files.append({"path": logical, "physical_path": str(path), "bytes": len(data),
                      "sha256": row["sha256"], "contents_base64": base64.b64encode(data).decode()})
    return {"format": "cdk-rsx-debug-sources-v1", "installed_sha256": installed_sha256,
            "path_remappings": [{"physical": physical, "logical": logical}
                                for physical, logical in remappings], "files": files}


def build(args):
    if not args.offline or not args.locked:
        raise ValueError("canonical builds require --offline --locked")
    wasm_target = getattr(args, "wasm_target", WASM_TARGET)
    if wasm_target not in WASM_TARGETS:
        raise ValueError(f"unsupported Wasm target: {wasm_target}")
    started = time.monotonic()
    manifest = Path(args.manifest_path).resolve(strict=True)
    output = Path(args.out_dir).resolve()
    env = os.environ.copy()
    # Canonical provenance is reconstructed below, never inherited from an
    # earlier candidate build or applied to native descriptor/tool aliasing.
    for key in ("CDK_RSX_COMPAT_CONTEXT", "CDK_RSX_COMPAT_ALIASES", "CDK_RSX_COMPAT_TOOLING",
                PACKAGE_ROOTS_ENV, "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER",
                "CARGO_BUILD_RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
                "CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER", "CARGO_TARGET_WASM64_UNKNOWN_UNKNOWN_LINKER",
                "CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS"):
        env.pop(key, None)
    for name, default in (
        ("CARGO_HOME", SDK / ".cargo-home"),
        ("CARGO_TARGET_DIR", SDK / "target"),
        ("TMPDIR", SDK / "tmp"),
    ):
        env[name] = str(Path(env.get(name, default)).resolve())
        Path(env[name]).mkdir(parents=True, exist_ok=True)
    env.setdefault("CARGO_BUILD_JOBS", "4")
    env.setdefault("CARGO_INCREMENTAL", "0")
    # Worktrees sharing a target may have older source mtimes than its artifacts.
    # This pinned Cargo separates the checksum feature gate from its selection.
    env.update(CARGO_UNSTABLE_CHECKSUM_FRESHNESS="true", CARGO_BUILD_FINGERPRINT="content")
    env["RUSTUP_HOME"] = str((SDK / ".rustup").resolve())
    env.update(CARGO_PROFILE_RELEASE_LTO="thin", CARGO_PROFILE_RELEASE_CODEGEN_UNITS="1",
               CARGO_PROFILE_RELEASE_OPT_LEVEL="3", CARGO_PROFILE_RELEASE_DEBUG="0",
               CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS="false")
    toolchain = tomllib.loads((SDK / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    env["RUSTUP_TOOLCHAIN"] = toolchain
    try:
        rustc = str(Path(run(["rustup", "which", "--toolchain", toolchain, "rustc"],
                             cwd=SDK, env=env, capture=True).strip()).resolve())
    except subprocess.CalledProcessError as error:
        raise ValueError(f"install the pinned local compiler first: bash {SDK}/tools/wasm-retain/setup.sh") from error
    compiler_dir = Path(rustc).parent
    cargo = compiler_dir / "cargo"
    env["RUSTC"] = rustc
    env["RUSTDOC"] = str(compiler_dir / "rustdoc")
    env["PATH"] = str(compiler_dir) + os.pathsep + env["PATH"]
    compiler = run([rustc, "-Vv"], cwd=SDK, env=env, capture=True)
    host = next((line.removeprefix("host: ") for line in compiler.splitlines() if line.startswith("host: ")), None)
    if not host:
        raise ValueError("the pinned compiler did not report its native host target")
    native_env = dict(env, CARGO_BUILD_TARGET=host, CARGO_ENCODED_RUSTFLAGS="", RUSTFLAGS="",
                      CARGO_PROFILE_RELEASE_PANIC="unwind")
    cargo_options = ["--offline", "--locked"]
    feature_options = []
    for features in args.features:
        feature_options.extend(["--features", features])
    if args.all_features:
        feature_options.append("--all-features")
    if args.no_default_features:
        feature_options.append("--no-default-features")
    metadata = cargo_metadata(cargo, manifest, [*feature_options, *cargo_options],
                              stage="application", env=native_env)
    package, library = select_package(metadata, manifest, args.package)
    name = args.name or package["name"]
    if not name or name in (".", "..") or Path(name).name != name or "/" in name or "\\" in name:
        raise ValueError("--name must be a filename stem without directory separators")
    if any(char in name for char in "#?%\t\r\n"):
        raise ValueError("--name must be a Wire filename stem without #, ?, %, tabs or line breaks")
    if name.endswith((".raw", ".stripped")):
        raise ValueError("--name filename stem cannot end in .raw or .stripped (reserved for intermediate Wasm)")
    common = [
        "--manifest-path", manifest, "--package", package["name"], "--lib", "--release",
        *feature_options, *cargo_options,
    ]
    profile = tomllib.loads((SDK / ".cargo/config.toml").read_text())["target"][wasm_target]["rustflags"]
    rust_sources = compiler_dir.parent / "lib/rustlib/src/rust"
    remappings = source_remappings(metadata, env["CARGO_HOME"], env["CARGO_TARGET_DIR"], rust_sources)
    debug_artifacts = getattr(args, "debug_artifacts", False)
    include_source_archive = getattr(args, "archive_sources", False)
    keep_names = getattr(args, "keep_names", False)
    # Capture full function names in the raw host artifact in both modes.
    # DWARF stays out of ordinary release output; debug mode keeps its sidecars.
    env["CARGO_PROFILE_RELEASE_STRIP"] = "none" if debug_artifacts else "debuginfo"
    native_env["CARGO_PROFILE_RELEASE_STRIP"] = env["CARGO_PROFILE_RELEASE_STRIP"]
    if debug_artifacts:
        profile = [*profile, "-Cdebuginfo=2", "-Cstrip=none"]
    profile = [*profile, *(f"--remap-path-prefix={physical}={logical}"
                          for physical, logical in remappings)]
    wasm_env = dict(env, CARGO_BUILD_TARGET=wasm_target, CARGO_ENCODED_RUSTFLAGS="\x1f".join(profile))
    if debug_artifacts:
        wasm_env["CARGO_PROFILE_RELEASE_DEBUG"] = "2"
    # These settings apply even when the application is outside the SDK workspace.
    wasm_env["CARGO_PROFILE_RELEASE_PANIC"] = "abort"
    output.mkdir(parents=True, exist_ok=True)
    with locked([lock_path(output, "destination", name)]) as destination_fds:
        # No other writer can recreate this marker while this rebuild can fail.
        marker = output / f"{name}.SHA256SUMS"
        marker.unlink(missing_ok=True)
        # Same filesystem for atomic per-file rename; failed checks leave the
        # previous data files intact. The six files are not an unlocked snapshot.
        with tempfile.TemporaryDirectory(prefix=".cdk-rsx-build-", dir=output) as staging:
            stage = Path(staging)
            tool_options = cargo_options
            tool_metadata = cargo_metadata(cargo, SDK / "Cargo.toml", tool_options,
                                           stage="SDK workspace", env=native_env,
                                           pass_fds=destination_fds)
            documents = [metadata, tool_metadata]
            archives = getattr(args, "compatibility_package_archives", None)
            if archives is not None:
                archives = Path(archives).resolve(strict=True)
            package_inputs = verified_sdk_packages(metadata, tool_metadata, SDK, env["CARGO_HOME"], archives)
            package_roots, package_records, package_files = package_inputs
            registry_path = SDK / "compatibility/approved.json"
            candidate_path = getattr(args, "compatibility_candidate", None)
            if candidate_path is not None:
                candidate_path = Path(candidate_path).resolve(strict=True)

            def alias_inputs():
                approved, inputs = load_registry(registry_path)
                inputs.append(SDK / "tools/compatibility.py")
                if candidate_path is not None:
                    approved = merge_aliases(approved, load_document(candidate_path))
                    inputs.append(candidate_path)
                return approved, sorted(set(inputs))

            aliases, compatibility_inputs = alias_inputs()
            generated_dirs = generated_directories(documents, args.generated_dir)
            tooling_excluded = [output, env["CARGO_TARGET_DIR"], env["CARGO_HOME"], *generated_dirs]
            tooling, tooling_facts, tooling_inputs = tooling_fingerprint(documents, SDK, excluded=tooling_excluded)
            native_env["CDK_RSX_COMPAT_TOOLING"] = tooling
            wasm_env["CDK_RSX_COMPAT_TOOLING"] = tooling
            context, context_facts = build_context(metadata, wasm_target, profile, compiler, tooling)
            alias_bytes = canonical_bytes(aliases)
            alias_path = materialize_compatibility_aliases(env["CARGO_TARGET_DIR"], alias_bytes)
            wasm_env.update(CDK_RSX_COMPAT_CONTEXT=context, CDK_RSX_COMPAT_ALIASES=str(alias_path))
            # Command-line Cargo configuration takes precedence over a consumer's
            # [env] settings, including when the verified ownership map is empty.
            package_config = stage / "package-ownership.toml"
            ownership = json.dumps(canonical_bytes(package_roots).decode().strip())
            package_config.write_text(f"[env]\n{PACKAGE_ROOTS_ENV} = {{value = {ownership}, force = true}}\n")
            tracked_files = [*args.source_file, *compatibility_inputs, *tooling_inputs, *package_files]
            before = source_snapshot(documents, output=output, target=env["CARGO_TARGET_DIR"],
                                     cargo_home=env["CARGO_HOME"], extra_files=tracked_files,
                                     generated_dirs=generated_dirs,
                                     debug_sources=debug_artifacts, rust_sources=rust_sources)
            write_gzip(stage / f"{name}.metadata.json.gz", documents)
            (stage / f"{name}.source-before.json").write_text(json.dumps(before, indent=2) + "\n")
            tool_package, gates = tool_outputs(tool_metadata, env["CARGO_TARGET_DIR"], host)
            # The tool also writes a root library (cdk_rsx_wasm). Share that
            # namespace with applications, and never take tool gates under an
            # application gate: colliding library names would otherwise deadlock.
            with locked(gates) as tool_fds:
                tool_messages = cargo_build(
                    cargo, ["--manifest-path", SDK / "Cargo.toml", "--package", "cdk-rsx-wasm",
                            "--release", "--target", host, *tool_options],
                    cwd=SDK, env=native_env, pass_fds=destination_fds + tool_fds,
                )
                executables = [m["executable"] for m in tool_messages
                               if m.get("reason") == "compiler-artifact" and m["package_id"] == tool_package["id"]
                               and m["target"]["name"] == "cdk-rsx-wasm" and m.get("executable")]
                if len(executables) != 1:
                    raise ValueError("Cargo did not report one cdk-rsx-wasm executable")
                wasm_tool = stage / f"{name}.wasm-tool"
                shutil.copy2(executables[0], wasm_tool)
            tool_sha256 = hashlib.sha256(wasm_tool.read_bytes()).hexdigest()
            did_path = stage / f"{name}.wire.json"
            wasm_path = stage / f"{name}.wasm"
            app_gates = [library_lock(env["CARGO_TARGET_DIR"], library["name"])]
            with locked(app_gates) as app_fds:
                pass_fds = destination_fds + app_fds
                # Preserve the original workspace's lockfile, patches, feature
                # forwarding and build scripts. Its inputs must remain fixed.
                native_app = native_interface(cargo, common, host, manifest, native_env,
                                              pass_fds, package, library, did_path)
                raw_wasm, wasm_app = wasm_application(cargo, common, manifest, wasm_env,
                                                     pass_fds, package, library, package_config)
                if native_app["features"] != wasm_app["features"]:
                    raise ValueError("native descriptor and Wasm application feature sets differ")
                raw_sha256 = hashlib.sha256(raw_wasm.read_bytes()).hexdigest()
                shutil.copy2(raw_wasm, stage / f"{name}.raw.wasm")
                raw_inventory = validate_inventory(json.loads(run(
                    [wasm_tool, "compatibility", raw_wasm], cwd=manifest.parent, env=native_env,
                    capture=True, pass_fds=pass_fds)), aliases, context=context, target=wasm_target)
                (stage / f"{name}.raw.policies.json").write_bytes(canonical_bytes(raw_inventory))
                prepare_input = raw_wasm
                if debug_artifacts:
                    objcopy = compiler_dir.parent / f"lib/rustlib/{host}/bin/rust-objcopy"
                    prepare_input = stage / f"{name}.stripped.raw.wasm"
                    run([objcopy, "--strip-debug", raw_wasm, prepare_input], cwd=manifest.parent,
                        env=native_env, pass_fds=pass_fds)
                    run([wasm_tool, "check-debug-strip", raw_wasm, prepare_input], cwd=manifest.parent,
                        env=native_env, pass_fds=pass_fds)
                    stripped_inventory = validate_inventory(json.loads(run(
                        [wasm_tool, "compatibility", prepare_input], cwd=manifest.parent, env=native_env,
                        capture=True, pass_fds=pass_fds)), aliases, context=context, target=wasm_target)
                    if stripped_inventory != raw_inventory:
                        raise ValueError("debug stripping changed compatibility inventory")
                # prepare has one production runtime: the compiled typed root.
                prepare_options = ["--keep-names"] if keep_names else []
                run([wasm_tool, "prepare", prepare_input, wasm_path, "--wire-interface", did_path,
                     *prepare_options],
                    cwd=manifest.parent, env=native_env, pass_fds=pass_fds)
                inventory = validate_inventory(json.loads(run(
                    [wasm_tool, "compatibility", wasm_path], cwd=manifest.parent, env=native_env,
                    capture=True, pass_fds=pass_fds)), aliases, context=context, target=wasm_target)
                if inventory != raw_inventory:
                    raise ValueError("SDK preparation changed compatibility inventory")
                (stage / f"{name}.policies.json").write_bytes(canonical_bytes(inventory))
                memory = json.loads(wasm_path.with_suffix(".memory.json").read_text())
                width = 64 if wasm_target == "wasm64-unknown-unknown" else 32
                address_limit = 6 << 30 if width == 64 else (1 << 32) - 65536
                if (memory.get("memory64") is not (width == 64)
                        or memory.get("pointer_width") != width
                        or memory.get("address_limit") != address_limit):
                    raise ValueError("prepared memory profile differs from requested Wasm target")
                run([wasm_tool, "origin-map", raw_wasm, wasm_path, stage / f"{name}.origin.json"],
                    cwd=manifest.parent, env=native_env, pass_fds=pass_fds)
            inspection = run([wasm_tool, "inspect", wasm_path], cwd=manifest.parent, env=native_env,
                             capture=True, pass_fds=destination_fds)
            (stage / f"{name}.inspect.json").write_text(inspection)
            run([wasm_tool, "check-wire", wasm_path, did_path], cwd=manifest.parent, env=native_env,
                pass_fds=destination_fds)
            node = json.loads(run(
                [wasm_tool, "wire-bindings", did_path, stage / f"{name}.wire.ts", "--javascript"],
                cwd=manifest.parent, env=native_env, capture=True, pass_fds=destination_fds))["node"]
            runtime_sources = [stage / f"{name}.wire.{part}.mts" for part in ("runtime", "codec")]
            runtime_javascript = [source.with_suffix(".mjs") for source in runtime_sources]
            (stage / f"{name}.toolchain.txt").write_text(compiler)
            try:
                after = source_snapshot(documents, output=output, target=env["CARGO_TARGET_DIR"],
                                        cargo_home=env["CARGO_HOME"], extra_files=tracked_files,
                                        generated_dirs=generated_dirs,
                                        debug_sources=debug_artifacts, rust_sources=rust_sources)
            except FileNotFoundError as error:
                difference = "removed", error.filename
            else:
                difference = first_source_difference(before, after)
            if difference is not None:
                action, path = difference
                raise ValueError(f"source inputs changed during build ({action} {path!r}). "
                                 "Freeze inputs and rebuild. Keep logs and generated files beside "
                                 "the app or declare their directory with --generated-dir.")
            if alias_inputs() != (aliases, compatibility_inputs):
                raise ValueError("compatibility registry/candidate changed during build")
            if verified_sdk_packages(metadata, tool_metadata, SDK, env["CARGO_HOME"], archives) != package_inputs:
                raise ValueError("compatibility SDK package inputs changed during build")
            if tooling_fingerprint(documents, SDK, excluded=tooling_excluded)[0] != tooling:
                raise ValueError("compatibility tooling inputs changed during build")
            try:
                commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=manifest.parent,
                                                 text=True, stderr=subprocess.DEVNULL).strip()
            except subprocess.CalledProcessError:
                commit = None
            source_archive = stage / f"{name}.source-archive.json.gz"
            debug_sources = stage / f"{name}.debug-sources.json.gz"
            if include_source_archive:
                archive = archive_sources(before)
                archive["commit"] = commit
                write_source_archive(source_archive, archive)
                if debug_artifacts:
                    write_source_archive(debug_sources, debug_source_archive(
                        before, wasm_app["generated_source_directories"], remappings,
                        record(wasm_path)["sha256"]))
            receipt = {
                "manifest_path": str(manifest), "package": package["name"], "library": library["name"],
                "features": wasm_app["features"], "feature_options": feature_options,
                "target": wasm_target, "toolchain": toolchain, "rustflags": profile,
                "compiler_path": rustc, "host": host,
                "profile": {"lto": "thin", "codegen_units": 1, "opt_level": 3, "panic": "abort",
                            "strip": env["CARGO_PROFILE_RELEASE_STRIP"]},
                "raw_wasm": str(raw_wasm), "raw_wasm_sha256": raw_sha256, "wasm_tool_sha256": tool_sha256,
                "cargo_profile": wasm_app["profile"],
                "wire_source": "generated __cdk_rsx_wire_interface symbol from the application's native rlib",
                "wire_runtime_transform": {"implementation": "node:module.stripTypeScriptTypes", **node},
                "cargo_fingerprint": "content",
                "runtime": "typed-root", "source_unchanged_during_build": True,
                "source_files": len(before), "build_seconds": time.monotonic() - started,
                "debug_artifacts": debug_artifacts,
                "source_archive": include_source_archive,
                "names": {"installed": "retained" if keep_names else "external",
                          "raw_artifact": f"{name}.raw.wasm", "origin_map": f"{name}.origin.json",
                          "backtraces": "full function names" if keep_names else
                                        "full function names require the matching raw artifact and origin map"},
                "generated_directories": list(map(str, generated_dirs)),
                "compatibility": {
                    "status": "candidate" if candidate_path is not None else "approved",
                    "context": context, "context_inputs": context_facts,
                    "tooling": {"sha256": tooling, "inputs": tooling_facts},
                    "sdk_packages": package_records,
                    "aliases_sha256": hashlib.sha256(alias_bytes).hexdigest(), "aliases": aliases,
                    "registry": record(registry_path),
                    **({"candidate": record(candidate_path)} if candidate_path is not None else {}),
                },
            }
            if debug_artifacts:
                receipt["debug"] = {"debuginfo": 2, "strip": "none", "deployed_debug": False,
                                    "objcopy": record(objcopy),
                                    "objcopy_version": run([objcopy, "--version"], cwd=SDK, env=native_env,
                                                           capture=True, pass_fds=destination_fds),
                                    "path_remappings": remappings,
                                    "installed_sha256": record(wasm_path)["sha256"]}
            (stage / f"{name}.build.json").write_text(json.dumps(receipt, indent=2) + "\n")
            artifacts = [stage / f"{name}.{suffix}" for suffix in (
                "wasm", "raw.wasm", "wire.json", "wire.ts", "memory.json", "inspect.json", "toolchain.txt", "build.json",
                "metadata.json.gz", "source-before.json", "wasm-tool",
                "raw.policies.json", "policies.json", "origin.json",
            )]
            artifacts.extend([*runtime_sources, *runtime_javascript])
            if debug_artifacts:
                artifacts.append(stage / f"{name}.stripped.raw.wasm")
            source_archives = (source_archive, debug_sources)
            artifacts.extend(path for path in source_archives if path.is_file())
            manifest_path = stage / f"{name}.manifest.json"
            manifest_path.write_text(json.dumps({
                "format": "cdk-rsx-typed-root-artifacts-v1", "implementation": "cdk-rsx",
                "package": package["name"], "commit": commit, "compiler": compiler,
                "wasmSha256": record(wasm_path)["sha256"], "features": wasm_app["features"],
                "sourceUnchangedDuringBuild": True, "buildSeconds": receipt["build_seconds"],
                "canonicalBuild": receipt, "sources": before,
                "outputs": [record(path, published=output / path.name) for path in artifacts],
            }, indent=2) + "\n")
            artifacts.append(manifest_path)
            staged_marker = stage / marker.name
            staged_marker.write_text("".join(
                f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n" for path in artifacts
            ))
            for path in artifacts:
                path.replace(output / path.name)
            # Retire prior private sidecars before marking this build complete.
            for path in source_archives:
                if path not in artifacts:
                    (output / path.name).unlink(missing_ok=True)
            staged_marker.replace(marker)  # The only completion publication, always last.
    print(f"Prepared {output / (name + '.wasm')}\nWire   {output / (name + '.wire.json')}")



def fetch_command(manifest, *, cargo="cargo", target=WASM_TARGET):
    """Fetch the locked target closure, including the canonical rebuilt std.

    Cargo fetch covers locked feature dependencies and accepts no feature flags.
    Actual feature selection remains in metadata/build commands.
    """
    return [str(cargo), "fetch", "--manifest-path", str(manifest), "--locked",
            "--target", target, f"-Zbuild-std={BUILD_STD_CRATES}"]



def dependency_commands(manifest, *, cargo="cargo", target=WASM_TARGET):
    # Descriptor/build-host tools also need native and target-specific packages.
    # Fetch the full lock first; std is a separate workspace selected by -Z.
    return [[str(cargo), "fetch", "--manifest-path", str(manifest), "--locked"],
            fetch_command(manifest, cargo=cargo, target=target)]


def argument_parser():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest-path", required=True, help="application or workspace Cargo.toml")
    parser.add_argument("--package", "-p", help="select an application in a workspace")
    parser.add_argument("--wasm-target", choices=WASM_TARGETS, default=WASM_TARGET,
                        help="canister target (default: wasm64-unknown-unknown); native tools stay on the host")
    parser.add_argument("--features", "-F", action="append", default=[], help="Cargo features; repeat or separate with commas/spaces")
    parser.add_argument("--all-features", action="store_true")
    parser.add_argument("--no-default-features", action="store_true")
    parser.add_argument("--out-dir", required=True, help="directory for checked final artifacts")
    parser.add_argument("--name", help="artifact filename stem (default: Cargo package name)")
    parser.add_argument("--source-file", action="append", default=[],
                        help="explicit build input, including files inside excluded generated directories")
    parser.add_argument("--generated-dir", action="append", default=[],
                        help="exclude a generated output tree from source snapshots; repeat for multiple directories")
    parser.add_argument("--debug-artifacts", action="store_true",
                        help="keep optimized DWARF sidecars; strip DWARF before SDK prepare")
    parser.add_argument("--archive-sources", action="store_true",
                        help="write private exact source archives, including local config and ignored inputs")
    parser.add_argument("--keep-names", action="store_true",
                        help="retain full canister backtrace names; default keeps names in raw host artifact only")
    parser.add_argument("--compatibility-candidate", metavar="FILE",
                        help="merge a proposed exact alias payload; label outputs as a qualification candidate")
    parser.add_argument("--compatibility-package-archives", metavar="DIR",
                        help="verify locked SDK .crate archives for a directory source replacement")
    parser.add_argument("--offline", action="store_true", required=True, help="use only cached Cargo dependencies")
    parser.add_argument("--locked", action="store_true", required=True, help="require existing, unchanged Cargo lockfiles")
    return parser


def main():
    parser = argument_parser()
    args = parser.parse_args()
    try:
        build(args)
    except subprocess.CalledProcessError as error:
        parser.exit(1, f"build-app: {Path(error.cmd[0]).name} failed (exit {error.returncode})\n")
    except KeyboardInterrupt:
        parser.exit(130, "build-app: interrupted\n")
    except (ValueError, OSError) as error:
        parser.exit(1, f"build-app: {error}\n")


if __name__ == "__main__":
    main()
