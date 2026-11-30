"""Exact build-time compatibility payloads and actual-Wasm inventory checks.

These helpers never qualify an implementation or authorize a runtime catalog.
The approved registry contains immutable, reviewed qualification references.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import tarfile
import tomllib


ALIASES_FORMAT = "cdk-rsx-compat-aliases-v1"
INVENTORY_FORMAT = "cdk-rsx-policy-inputs-v1"
REGISTRY_FORMAT = "cdk-rsx-compat-registry-v1"
APPROVAL_FORMAT = "cdk-rsx-compat-approval-v1"
MAX_ENTRIES = 16_384
MAX_DOCUMENT_BYTES = 8 * 1024 * 1024
TARGETS = ("wasm32-unknown-unknown", "wasm64-unknown-unknown")
HEX = re.compile(r"[0-9a-f]{64}\Z")
FIELDS = {"context", "scope", "raw", "identity"}
PACKAGE_ROOTS_ENV = "CDK_RSX_COMPAT_PACKAGE_ROOTS"
CRATES_IO = {"registry+https://github.com/rust-lang/crates.io-index",
             "sparse+https://index.crates.io/"}
PACKAGE_RECIPES = {"cdk-rsx-engine-hylix-derive", "cdk-rsx-engine-nyxus-derive",
                   "cdk-rsx-store-derive", "cdk-rsx-wire"}


def canonical_bytes(document):
    return (json.dumps(document, sort_keys=True, separators=(",", ":"), ensure_ascii=True) + "\n").encode()


def sha256_file(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def verify_package_source(directory, archive):
    """Bind the exact source Cargo selected to the checksum-verified archive."""
    inputs = set()
    with tarfile.open(archive, "r:gz") as bundle:
        for member in bundle:
            parts = member.name.split("/")
            if (parts[0] != archive.stem or any(part in ("", ".", "..") for part in parts)
                    or not (member.isfile() or member.isdir())):
                raise ValueError(f"invalid SDK package archive entry: {member.name}")
            if member.isdir():
                continue
            if len(parts) == 1:
                raise ValueError(f"invalid SDK package archive file: {member.name}")
            path = directory.joinpath(*parts[1:])
            if path in inputs or path.resolve(strict=True) != path or not path.is_file():
                raise ValueError(f"invalid SDK package source file: {path}")
            with bundle.extractfile(member) as source:
                expected = hashlib.file_digest(source, "sha256").hexdigest()
            if sha256_file(path) != expected:
                raise ValueError(f"SDK package source differs from its locked archive: {path}")
            inputs.add(path)
    if directory / "Cargo.toml" not in inputs:
        raise ValueError(f"SDK package archive lacks Cargo.toml: {archive}")
    actual = set()
    for current, children, names in os.walk(directory):
        current = Path(current)
        for child in [*children, *names]:
            path = current / child
            if path.is_symlink():
                raise ValueError(f"SDK package source contains a symlink: {path}")
        actual.update(current / name for name in names)
    actual.difference_update({directory / ".cargo-ok", directory / ".cargo-checksum.json"})
    if actual != inputs:
        raise ValueError(f"SDK package files differ from its locked archive: {directory}")
    return inputs


def verified_sdk_packages(metadata, tool_metadata, sdk, cargo_home, archives=None):
    """Find Cargo's SDK package owners; path and foreign registry sources are ineligible."""
    sdk = Path(sdk).resolve()
    members = set(tool_metadata.get("workspace_members", ()))
    names = {}
    for package in tool_metadata["packages"]:
        if package["id"] not in members or package.get("source") is not None:
            continue
        directory = Path(package["manifest_path"]).resolve().parent
        if directory.is_relative_to(sdk / "crates") and package.get("repository"):
            names[package["name"]] = (package["repository"], directory.relative_to(sdk).as_posix())
    lock = Path(metadata["workspace_root"]) / "Cargo.lock"
    checksums = {(package["name"], package["version"], package.get("source")): package.get("checksum")
                 for package in tomllib.loads(lock.read_text()).get("package", [])}
    resolved = {node["id"] for node in metadata["resolve"]["nodes"]}
    roots, records, inputs = {}, [], set()
    for package in metadata["packages"]:
        name, version, source = package["name"], package["version"], package.get("source")
        if (package["id"] not in resolved or source not in CRATES_IO or name not in names
                or package.get("repository") != names[name][0]):
            continue
        checksum = _hash(checksums.get((name, version, source)), "locked SDK package checksum")
        filename = f"{name}-{version}.crate"
        if archives is not None:
            candidates = [archives / filename]
            if not candidates[0].is_file():
                raise ValueError(f"locked SDK package archive is missing: {candidates[0]}")
        else:
            candidates = sorted((Path(cargo_home) / "registry/cache").glob(f"*/{filename}"))
        archive = next((path for path in candidates if path.is_file() and sha256_file(path) == checksum), None)
        if archive is None:
            if candidates:
                raise ValueError(f"SDK package archive checksum differs from Cargo.lock: {candidates[0]}")
            # A source replacement can support ordinary builds without an
            # archive. Its leaves remain raw until the archive is supplied.
            continue
        manifest = Path(package["manifest_path"])
        directory = manifest.resolve(strict=True).parent
        if manifest != directory / "Cargo.toml":
            raise ValueError(f"SDK package manifest is not canonical: {manifest}. "
                             "Use a physical copy of the verified archive sources for the Cargo directory source.")
        owned = verify_package_source(directory, archive.resolve())
        scope = names[name][1]
        roots[str(directory)] = scope
        inputs.add(archive.resolve())
        inputs.update(owned)
        archive_record = {"path": str(archive.resolve()), "bytes": archive.stat().st_size, "sha256": checksum}
        records.append({"name": name, "version": version, "source": source,
                        "archive": archive_record, "root": str(directory), "scope": scope})
    return roots, sorted(records, key=canonical_bytes), sorted(inputs)


def _pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON field: {key}")
        result[key] = value
    return result


def load_document(path):
    raw = Path(path).read_bytes()
    if len(raw) > MAX_DOCUMENT_BYTES:
        raise ValueError(f"compatibility document exceeds byte bound: {path}")
    def invalid_constant(value):
        raise ValueError(f"non-JSON numeric constant: {value}")
    return json.loads(raw, object_pairs_hook=_pairs, parse_constant=invalid_constant)


def _fields(document, expected, label):
    if not isinstance(document, dict) or set(document) != set(expected):
        raise ValueError(f"invalid {label} fields")


def _hash(value, label):
    if not isinstance(value, str) or not HEX.fullmatch(value):
        raise ValueError(f"invalid {label}: expected lowercase SHA-256 hex")
    return value


def eligible_scope(scope):
    if not isinstance(scope, str) or len(scope.encode()) > 2048:
        return False
    if scope == "recipe/cdk-rsx-source-policy":
        return True
    if scope.startswith("recipe/package/") and scope.removeprefix("recipe/package/") in PACKAGE_RECIPES:
        return True
    if scope in {f"compiler/{target}" for target in TARGETS}:
        return True
    if not scope.startswith("sdk/crates/") or ":" not in scope:
        return False
    caller, names = scope.removeprefix("sdk/").split(":", 1)
    parts = caller.split("/")
    if (len(parts) < 4 or any(part in ("", ".", "..") for part in parts)
            or not caller.endswith(".rs")
            or not (parts[1] == "cdk-rsx" or parts[1].startswith("cdk-rsx-"))
            or not re.fullmatch(r"[A-Za-z0-9_./-]+", caller)):
        return False
    return bool(names and re.fullmatch(r"[A-Za-z0-9_./,-]+", names)
                and all(name and not name.startswith("/") for name in names.split(",")))


def _entries(document, format):
    _fields(document, ("format", "entries"), format)
    if document["format"] != format or not isinstance(document["entries"], list):
        raise ValueError(f"invalid {format} document")
    if len(document["entries"]) > MAX_ENTRIES:
        raise ValueError("compatibility entry bound exceeded")
    found = {}
    for row in document["entries"]:
        _fields(row, FIELDS, "compatibility entry")
        if not eligible_scope(row["scope"]):
            raise ValueError(f"ineligible compatibility scope: {row['scope']}")
        for key in ("context", "raw", "identity"):
            _hash(row[key], key)
        key = (row["context"], row["scope"], row["raw"])
        if key in found and found[key] != row:
            raise ValueError(f"conflicting compatibility identity: {key}")
        found[key] = dict(row)
    return [found[key] for key in sorted(found)]


def validate_aliases(document):
    rows = _entries(document, ALIASES_FORMAT)
    by_key = {(row["context"], row["scope"], row["raw"]): row["identity"] for row in rows}
    for row in rows:
        if row["context"] == "0" * 64:
            raise ValueError("alias context cannot be the unqualified zero sentinel")
        target = (row["context"], row["scope"], row["identity"])
        if target in by_key and by_key[target] != row["identity"]:
            raise ValueError("compatibility aliases cannot form chains or cycles")
    return {"format": ALIASES_FORMAT, "entries": rows}


def merge_aliases(*documents):
    rows = []
    for document in documents:
        rows.extend(validate_aliases(document)["entries"])
    return validate_aliases({"format": ALIASES_FORMAT, "entries": rows})


def validate_inventory(document, aliases, *, context=None, target=None):
    rows = _entries(document, INVENTORY_FORMAT)
    approved = validate_aliases(aliases)
    mapping = {(row["context"], row["scope"], row["raw"]): row["identity"]
               for row in approved["entries"]}
    if context is not None:
        _hash(context, "inventory context")
        if context == "0" * 64 or any(row["context"] != context for row in rows):
            raise ValueError("actual Wasm compatibility context differs from canonical build")
    for row in rows:
        expected = mapping.get((row["context"], row["scope"], row["raw"]), row["raw"])
        if row["identity"] != expected:
            raise ValueError(f"actual Wasm identity differs from exact alias payload: {row['scope']}")
    if target is not None:
        if target not in TARGETS:
            raise ValueError(f"unsupported compatibility target: {target}")
        scopes = {row["scope"] for row in rows}
        if f"compiler/{target}" not in scopes or "recipe/cdk-rsx-source-policy" not in scopes:
            raise ValueError("rooted artifact lacks compiler or source-policy producer inventory")
        if any(scope.startswith("compiler/") and scope != f"compiler/{target}" for scope in scopes):
            raise ValueError("actual Wasm inventory contains a different compiler target")
    return {"format": INVENTORY_FORMAT, "entries": rows}


def _relative_file(base, value):
    if not isinstance(value, str) or not value or Path(value).is_absolute():
        raise ValueError("registry record paths must be relative")
    path = (base / value).resolve(strict=True)
    if not path.is_relative_to(base.resolve()):
        raise ValueError("registry record escapes its directory")
    return path


def _checked_file(path, expected, inputs):
    _hash(expected, "referenced file hash")
    if sha256_file(path) != expected:
        raise ValueError(f"compatibility evidence hash differs: {path}")
    inputs.add(Path(path).resolve())
    return load_document(path)


def _evidence(record, base, inputs):
    if not isinstance(record, dict) or not {"path", "sha256"} <= record.keys():
        raise ValueError("invalid compatibility evidence reference")
    path = _relative_file(base, record["path"])
    document = _checked_file(path, record["sha256"], inputs)
    if "bytes" in record and record["bytes"] != path.stat().st_size:
        raise ValueError(f"compatibility evidence size differs: {path}")
    return document


def load_registry(path):
    """Return the merged semantic payload and compact original tracked inputs.

    Approval pins are checked here; qualification execution/review belongs to
    qualify-compat.py. Large evidence binaries are not copied into build sources.
    """
    path = Path(path).resolve(strict=True)
    registry = load_document(path)
    _fields(registry, ("format", "qualifications"), "compatibility registry")
    if registry["format"] != REGISTRY_FORMAT or not isinstance(registry["qualifications"], list):
        raise ValueError("invalid compatibility registry")
    if len(registry["qualifications"]) > MAX_ENTRIES:
        raise ValueError("compatibility qualification bound exceeded")
    inputs, documents = {path}, []
    for row in registry["qualifications"]:
        _fields(row, ("aliases", "sha256", "approval", "approval_sha256"), "registry row")
        aliases_path = _relative_file(path.parent, row["aliases"])
        aliases = _checked_file(aliases_path, row["sha256"], inputs)
        validate_aliases(aliases)
        approval_path = _relative_file(path.parent, row["approval"])
        approval = _checked_file(approval_path, row["approval_sha256"], inputs)
        required = {"format", "status", "aliases_sha256", "qualification", "review", "artifacts", "evidence"}
        if (not isinstance(approval, dict) or not required <= approval.keys()
                or approval["format"] != APPROVAL_FORMAT or approval["status"] != "approved"
                or approval["aliases_sha256"] != row["sha256"]):
            raise ValueError(f"unapproved or mismatched compatibility qualification: {approval_path}")
        pins = approval["artifacts"]
        if not isinstance(pins, dict) or pins.get("target") not in TARGETS:
            raise ValueError("invalid compatibility artifact target pins")
        for name in ("baseline_sha256", "candidate_sha256"):
            _hash(pins.get(name), name)
        if not isinstance(approval["evidence"], list) or not approval["evidence"]:
            raise ValueError("compatibility approval lacks evidence references")
        report = _evidence(approval["qualification"], approval_path.parent, inputs)
        review = _evidence(approval["review"], approval_path.parent, inputs)
        if (not isinstance(report, dict) or report.get("format") != "cdk-rsx-compat-qualification-v1"
                or report.get("status") != "passed"
                or not isinstance(report.get("aliases"), dict)
                or report["aliases"].get("sha256") != row["sha256"]):
            raise ValueError("compatibility qualification report did not pass")
        changes = report.get("changes")
        changed = validate_aliases({"format": ALIASES_FORMAT, "entries": changes})["entries"]
        allowed = {canonical_bytes(entry) for entry in aliases["entries"]}
        if any(canonical_bytes(entry) not in allowed for entry in changed):
            raise ValueError("qualification changes differ from approved aliases")
        artifacts = report.get("artifacts", {})
        if (any(not isinstance(artifacts.get(role), dict)
                or artifacts[role].get("sha256") != pins[role + "_sha256"]
                for role in ("baseline", "candidate"))
                or report.get("candidate", {}).get("configuration", {}).get("target") != pins["target"]):
            raise ValueError("qualification artifact pins differ from approval")
        if (not isinstance(review, dict) or review.get("format") != "cdk-rsx-compat-review-v1"
                or not isinstance(review.get("reviewer"), str) or not review["reviewer"].strip()
                or review.get("common_class_invariant") is not True
                or not isinstance(review.get("scopes"), list) or len(review["scopes"]) != len(changes)):
            raise ValueError("compatibility approval lacks explicit interpretation review")
        for reviewed, entry in zip(review["scopes"], changes):
            if (not isinstance(reviewed, dict) or any(reviewed.get(key) != value for key, value in entry.items())
                    or any(not isinstance(reviewed.get(key), str) or not reviewed[key].strip()
                           for key in ("unchanged_read_interpretation", "unchanged_write_interpretation"))):
                raise ValueError("compatibility interpretation review scope differs")
        documents.append(aliases)
    return merge_aliases(*documents), sorted(inputs)


def build_context(metadata, target, rustflags, compiler, tooling):
    """Hash target, effective flags/compiler facts and resolved feature closure.

    Cargo package IDs resolve nodes only; physical paths/IDs never enter the
    context. Keep the complete (unfiltered) metadata closure conservative.
    """
    if target not in TARGETS:
        raise ValueError(f"unsupported compatibility target: {target}")
    _hash(tooling, "tooling fingerprint")
    packages = {package["id"]: package for package in metadata["packages"]}
    if not isinstance(metadata.get("resolve"), dict) or "nodes" not in metadata["resolve"]:
        raise ValueError("compatibility context requires resolved Cargo feature metadata")
    closure = []
    for node in metadata["resolve"]["nodes"]:
        package = packages[node["id"]]
        closure.append({"name": package["name"], "version": package["version"],
                        "features": sorted(node["features"])})
    # A remap's physical origin is deliberately absent from this portable
    # context; its logical destination and all other effective flags remain.
    flags = ["--remap-path-prefix=<source>=" + flag.rsplit("=", 1)[1]
             if flag.startswith("--remap-path-prefix=") else flag for flag in rustflags]
    facts = {"format": "cdk-rsx-compat-context-v1", "target": target,
             "rustflags": flags, "compiler": compiler, "tooling": tooling,
             "packages": sorted(closure, key=canonical_bytes)}
    return hashlib.sha256(canonical_bytes(facts)).hexdigest(), facts


def tooling_fingerprint(documents, sdk, *, excluded=()):
    """Conservative producer/build/startup closure, independent of alias data.

    Registry packages retain lock checksums/source/features/dependency edges.
    Local proc macros and SDK ABI/startup tools retain exact production file
    bytes and their local helper closure. No application implementation or its
    local feature list, registry approval data or output path enters this hash.
    """
    sdk = Path(sdk).resolve()
    excluded = [Path(path).resolve() for path in
                (*excluded, sdk / "target", sdk / "tmp", sdk / ".rustup", sdk / ".cargo-home")]
    inputs, lock_packages = set(), {}
    for document in documents:
        lock = Path(document["workspace_root"]) / "Cargo.lock"
        inputs.add(lock.resolve(strict=True))
        for package in tomllib.loads(lock.read_text()).get("package", []):
            if "source" in package:
                key = (package["name"], package["version"], package["source"])
                checksum = package.get("checksum")
                if key in lock_packages and lock_packages[key] != checksum:
                    raise ValueError(f"conflicting locked tooling dependency: {key}")
                lock_packages[key] = checksum

    registry, local_files, local_edges, local_packages = {}, {}, set(), {}
    for document in documents:
        packages = {package["id"]: package for package in document["packages"]}
        nodes = {node["id"]: node for node in document["resolve"]["nodes"]}

        def identity(package):
            return {"name": package["name"], "version": package["version"], "source": package.get("source")}

        for key, node in nodes.items():
            package = packages[key]
            if package.get("source") is None:
                continue
            record = identity(package)
            lock_key = (package["name"], package["version"], package["source"])
            if lock_key not in lock_packages:
                raise ValueError(f"resolved tooling dependency absent from lock: {lock_key}")
            checksum = lock_packages[lock_key]
            if package["source"].startswith("registry+"):
                _hash(checksum, "locked dependency checksum")
            record.update(checksum=checksum, features=sorted(node["features"]),
                          dependencies=sorted([identity(packages[dep]) for dep in node["dependencies"]], key=canonical_bytes))
            registry[canonical_bytes(record)] = record

        roots = [key for key, package in packages.items() if package.get("source") is None
                 and (any("proc-macro" in target["kind"] for target in package["targets"])
                      or package["name"] in ("cdk-rsx-memory-abi", "cdk-rsx-wasm"))]
        visited, pending = set(), roots
        while pending:
            key = pending.pop()
            if key in visited:
                continue
            visited.add(key)
            package = packages[key]
            if package.get("source") is not None:
                continue
            directory = Path(package["manifest_path"]).resolve().parent
            selected_package = dict(identity(package), features=sorted(nodes[key]["features"]))
            local_packages[canonical_bytes(selected_package)] = selected_package
            origin = (directory.relative_to(sdk).as_posix() if directory.is_relative_to(sdk)
                      else "path-package/" + package["name"] + "/" + package["version"])
            # Conservative package inputs, including future include!/template
            # assets. Keep the same cache exclusions as canonical snapshots;
            # tests/docs also enter this tooling qualification, intentionally.
            paths = set()
            for current, directories, names in os.walk(directory):
                current = Path(current)
                directories[:] = sorted(name for name in directories if name not in
                    (".git", ".rustup", ".cargo-home", "node_modules", "__pycache__", "target", "tmp")
                    and not any((current / name).resolve().is_relative_to(path) for path in excluded))
                if any((current / name).is_symlink() for name in directories):
                    raise ValueError(f"unqualified tooling source directory symlink: {current}")
                paths.update(current / name for name in names
                             if not name.endswith((".pyc", ".pyo")) and (current / name).is_file()
                             and not any((current / name).resolve().is_relative_to(path) for path in excluded))
            for path in sorted(paths):
                if path.is_symlink():
                    raise ValueError(f"unqualified tooling source symlink: {path}")
                raw = path.read_bytes()
                label = origin + "/" + path.relative_to(directory).as_posix()
                record = {"name": label, "bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}
                if label in local_files and local_files[label] != record:
                    raise ValueError(f"ambiguous local tooling package identity: {label}")
                local_files[label] = record
                inputs.add(path)
            for dependency in nodes[key]["dependencies"]:
                child = packages[dependency]
                local_edges.add(canonical_bytes({"from": identity(package), "to": identity(child)}))
                if child.get("source") is None:
                    pending.append(dependency)

    for relative in ("tools/build-app.py", "tools/wire_runtime.py", "tools/compatibility.py", "tools/env.sh"):
        path = sdk / relative
        raw = path.read_bytes()
        local_files[relative] = {"name": relative, "bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}
        inputs.add(path)
    facts = {"format": "cdk-rsx-compat-tooling-v1",
             "scope": "Conservative registry closure and complete local producer/ABI/startup package inputs, including tests/docs/assets; not inferred semantic equivalence",
             "registry_packages": [registry[key] for key in sorted(registry)],
             "local_packages": [local_packages[key] for key in sorted(local_packages)],
             "local_files": [local_files[key] for key in sorted(local_files)],
             "local_edges": [json.loads(raw) for raw in sorted(local_edges)]}
    return hashlib.sha256(canonical_bytes(facts)).hexdigest(), facts, sorted(inputs)
