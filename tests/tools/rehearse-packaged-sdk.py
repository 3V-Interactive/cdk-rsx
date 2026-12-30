#!/usr/bin/env python3
"""Package an SDK dependency set and run its canister outside the repository."""

import argparse
from contextlib import contextmanager
import gzip
from hashlib import sha256
import importlib.util
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from urllib.parse import urlsplit

import release_docs


ROOT = Path(__file__).resolve().parents[2]
ASHROOT = Path("tests/canisters/ashroot-probe")
CHAT = Path("tests/canisters/rrt-chat")
CHAT_REPLAY = Path("tests/pocketic/verification/replay-chat.mjs")
FIXTURE_WORKSPACE = Path("tests/Cargo.toml")
POCKETIC_PIN = Path("benches/ci/config.json")
QUICKSTART_EXAMPLE = release_docs.QUICKSTART_RELEASE
QUICKSTART_HOST = release_docs.POCKETIC_RELEASE
CLI_PACKAGE = Path("crates/cdk-rsx-cli")
CLI_EXAMPLES = ("quickstart", "ashroot", "takt", "rechain")
HOST_FILES = ("package.json", "package-lock.json", "packaged-quickstart.mjs",
              "ashroot-scenario.mjs",
              "generated-artifact.mjs", "session.mjs", "strict-tick.mjs", "verify-build.mjs",
              "hylix-quickstart/run.mjs", "rrt-chat/run.mjs", "packaged-probes.mjs",
              "dispatch/pause-lifecycle.mjs", "rechain-archive-reader.mjs", "rechain-evolution.mjs",
              "rechain-verification.mjs", "wire-evolution.mjs", "compatibility-suite.py",
              "compatibility-native.py", "compatibility-lifecycle.mjs")
CREATION_SKILL = Path("skills/cdk-rsx-app-create")
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
CRYPTO_VENDOR = Path("crates/crypto/vendor")
COMPARATOR_OUTPUTS = (
    "ed25519-dalek/audit/prepared-comparator/build-serial32.txt",
    "ed25519-dalek/audit/prepared-comparator/build-serial64.txt",
    "ed25519-dalek/audit/prepared-comparator/result-serial32.json",
    "ed25519-dalek/audit/prepared-comparator/result-serial64.json",
    "k256/audit/comparator/original-run-provenance.json",
    "k256/audit/comparator/result.json",
)
SPDX_LICENSE_FILES = {
    "Apache-2.0": ("LICENSE-APACHE", "LICENSE_A2"),
    "Apache-2.0 WITH LLVM-exception": ("MOTOKO-LICENSE", "LICENSE_A2LLVM"),
    "BSD-3-Clause": (),
    "CC0-1.0": ("LICENSE_CC0",),
    "MIT": ("LICENSE-MIT",),
    "Unlicense": ("LICENSE-UPSTREAM",),
}


def run(*command, cwd, env=None, capture=False):
    command = [str(arg) for arg in command]
    print("+ " + shlex.join(command), file=sys.stderr, flush=True)
    result = subprocess.run(command, cwd=cwd, env=env, check=True, text=True,
                            stdout=subprocess.PIPE if capture else None)
    return result.stdout


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def archive_entry(info):
    info.uid = info.gid = info.mtime = 0
    info.uname = info.gname = ""
    # Generated examples and directories inherit the builder's umask.
    info.mode = 0o755 if info.isdir() or info.mode & 0o111 else 0o644
    return info


def release_versions(sdk, workspace):
    versions = {}
    for member in workspace["members"]:
        package = tomllib.loads((sdk / member / "Cargo.toml").read_text())["package"]
        version = package["version"]
        if version == {"workspace": True}:
            version = workspace["package"]["version"]
        versions[package["name"]] = version
    return versions


def notice_files(directory):
    return sorted(path for path in directory.iterdir() if path.is_file()
                  and path.name.startswith(("LICENSE", "NOTICE", "COPYING", "COPYRIGHT",
                                           "MOTOKO-LICENSE", "MOTOKO-NOTICE")))


def package_license(package, workspace, directory, workspace_root):
    expression, license_file = package.get("license"), package.get("license-file")
    if expression == {"workspace": True}:
        expression = workspace["license"]
    if license_file == {"workspace": True}:
        license_file = workspace_root / workspace["license-file"]
    elif license_file:
        license_file = directory / license_file
    return expression, license_file


def materialize_licenses(sdk, directory, workspace):
    """Make standalone crate and example notices available in the staged tree."""
    manifest = tomllib.loads((directory / "Cargo.toml").read_text())["package"]
    expression, license_file = package_license(manifest, workspace, directory, sdk)
    if license_file:
        if not license_file.is_file():
            raise ValueError(f"{directory.name}: missing license file {license_file}")
        local = directory / license_file.name
        if license_file != local:
            if not local.exists():
                shutil.copy2(license_file, local)
            elif digest(local) != digest(license_file):
                raise ValueError(f"{directory.name}: license copy differs from {license_file}")
        return {license_file: local}
    if not expression:
        raise ValueError(f"{directory.name}: no package license")
    terms = re.split(r" OR | AND ", expression.replace("(", "").replace(")", ""))
    for term in terms:
        candidates = SPDX_LICENSE_FILES.get(term)
        if candidates is None:
            raise ValueError(f"{directory.name}: no text mapping for {term}")
        if len(terms) == 1 and (directory / "LICENSE").is_file():
            continue
        if any((directory / path).is_file() for path in candidates):
            continue
        if term not in ("Apache-2.0", "MIT"):
            raise ValueError(f"{directory.name}: missing license text for {term}")
        source = sdk / candidates[0]
        shutil.copy2(source, directory / source.name)
    return {}


def verify_release_tag(repository, commit, tag, git_root):
    ref = f"refs/tags/{tag}"
    run("git", "check-ref-format", ref, cwd=git_root)
    url = urlsplit(repository)
    if url.scheme != "https" or not url.hostname or url.username is not None or url.query or url.fragment:
        raise ValueError("a release tag check requires an HTTPS repository URL without credentials")
    peeled = ref + "^{}"
    advertised = run("git", "ls-remote", "--", repository, ref, peeled, cwd=git_root, capture=True)
    refs = {name: oid for oid, name in (line.split("\t") for line in advertised.splitlines())}
    if refs.get(peeled, refs.get(ref)) != commit:
        raise ValueError(f"release tag {tag} must point to checked-out commit {commit} at {repository}")


def stage_proof_inputs(source_root, destination):
    base = source_root / "verification"
    inventory = Path("contracts/inputs.txt")
    files = [inventory, *(Path(line) for line in (base / inventory).read_text().splitlines())]
    # Older release trees have only the core proof inventory.
    standards = Path("contracts/standards.toml")
    if (base / standards).exists():
        files.append(standards)
        for group in tomllib.loads((base / standards).read_text()).values():
            files.extend(Path(name) for name in [*group["modules"], *group["examples"]])
            for manifest in group["modules"].values():
                if Path(manifest) not in files:
                    files.append(Path(manifest))
    if len(set(files)) != len(files):
        raise ValueError("duplicate proof input")
    for path in files:
        if path.is_absolute() or ".." in path.parts or not path.parts:
            raise ValueError(f"invalid proof input: {path}")
        original = base / path
        if original.resolve() != original or not original.is_file():
            raise ValueError(f"missing regular proof input: {path}")
        target = destination / path
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(original, target)


def archive_tools(source_root, commit, archive_directory, git_root, release_tag):
    output = source_root / "cdk-rsx"
    workspace = tomllib.loads((output / "Cargo.toml").read_text())["workspace"]
    release = workspace["package"]
    if release_tag is not None:
        verify_release_tag(release["repository"], commit, release_tag, git_root)
    vendor = output / CRYPTO_VENDOR
    for workflows in vendor.glob("*/.github"):
        shutil.rmtree(workflows)
    for name in COMPARATOR_OUTPUTS:
        (vendor / name).unlink(missing_ok=True)
    versions = release_versions(output, workspace)
    version = release["version"]
    cli_aliases = output / CLI_PACKAGE / "compat/approved-aliases.json"
    if cli_aliases.is_file():
        if (output / CLI_PACKAGE / "proof_assets.rs").exists():
            stage_proof_inputs(source_root, output / CLI_PACKAGE / "assets/proofs")
        cli_packages = tomllib.loads((cli_aliases.parent / "packages.toml").read_text())
        expected = {tomllib.loads((output / member / "Cargo.toml").read_text())["package"]["name"]: member
                    for member in workspace["members"]}
        if cli_packages != expected:
            raise ValueError("the CLI SDK package scopes differ from the workspace package roster")
        pinned = (output / CLI_PACKAGE / "src/main.rs").read_text()
        channel = tomllib.loads((output / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
        if f'const TOOLCHAIN: &str = "{channel}";' not in pinned:
            raise ValueError("the CLI and workspace compiler pins differ")
        spec = importlib.util.spec_from_file_location("release_compatibility", output / "tools/compatibility.py")
        compatibility = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(compatibility)
        aliases, _ = compatibility.load_registry(output / "compatibility/approved.json")
        cli_aliases.write_bytes(compatibility.canonical_bytes(aliases))
        ashroot_fixture = output / CLI_PACKAGE / "templates/ashroot/fixture"
        shutil.copytree(source_root / ASHROOT / "src", ashroot_fixture / "src")
        # Cargo omits directories that contain their own manifest.
        shutil.copy2(source_root / ASHROOT / "Cargo.toml", ashroot_fixture / "Cargo.toml.in")
        shutil.copy2(source_root / release_docs.POCKETIC_HOST / "ashroot-scenario.mjs",
                     ashroot_fixture / "rehearse.mjs")
        shutil.copy2(source_root / release_docs.POCKETIC_HOST / "strict-tick.mjs",
                     output / CLI_PACKAGE / "assets/strict-tick.mjs")
    license_links = {output / member: materialize_licenses(output, output / member, release)
                     for member in workspace["members"]}
    for source, destination in release_docs.EXAMPLES.items():
        fixture = source_root / source
        name = tomllib.loads((fixture / "Cargo.toml").read_text())["package"]["name"]
        if source == release_docs.QUICKSTART:
            name = "packaged-quickstart"
        example = output / destination
        create_app(example, release, versions, fixture, name,
                   workspace_manifest=source_root / FIXTURE_WORKSPACE)
        materialize_licenses(output, example, release)
        shutil.copy2(output / "rust-toolchain.toml", example)
    host = output / QUICKSTART_HOST
    for name in HOST_FILES:
        destination = host / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source_root / release_docs.POCKETIC_HOST / name, destination)
    # The shared host runner reads its executable pin at the same relative path
    # in the checkout and archive.
    pin = json.loads((source_root / POCKETIC_PIN).read_text())
    archive_pin = output / POCKETIC_PIN
    archive_pin.parent.mkdir(parents=True)
    write_json(archive_pin, {key: pin[key] for key in ("pocketIcSha256", "pocketIcUrl")})
    release_docs.project(source_root, output, release["repository"], commit, workspace["members"],
                         git_root=git_root, license_links=license_links)
    sources = {path.relative_to(output).as_posix(): digest(path)
               for path in output.rglob("*") if path.is_file()}
    write_json(output / "SDK-SOURCE.json", {"commit": commit, "version": version, "files": sources})
    archive = archive_directory / f"cdk-rsx-tools-{version}.tar.gz"
    with archive.open("xb") as file, gzip.GzipFile(fileobj=file, mode="wb", mtime=0, filename="") as stream:
        with tarfile.open(fileobj=stream, mode="w") as bundle:
            bundle.add(output, arcname=f"cdk-rsx-{version}", filter=archive_entry)
    with tempfile.TemporaryDirectory(dir=output.parent) as check, tarfile.open(archive, "r:gz") as bundle:
        bundle.extractall(check, filter="data")
        release_docs.check(Path(check) / f"cdk-rsx-{version}")
    return archive, release, versions


def dependency_sections(manifest):
    """Keep target selectors identical in staged applications and their vendor inputs."""
    groups = [("", manifest)]
    groups.extend((f"target.{json.dumps(target)}.", group)
                  for target, group in manifest.get("target", {}).items())
    for prefix, group in groups:
        for section in ("dependencies", "build-dependencies"):
            if entries := group.get(section):
                yield prefix + section, entries


def create_app(output, release, versions, fixture_directory, name, extra_features=None, *,
               workspace_manifest=None):
    manifest = fixture_directory / "Cargo.toml"
    fixture = tomllib.loads(manifest.read_text())
    if workspace_manifest is None and "workspace" not in fixture:
        workspace_manifest = Path(run("cargo", "locate-project", "--workspace", "--manifest-path",
                                      manifest, "--message-format", "plain", cwd=fixture_directory,
                                      capture=True).strip())
    workspace = fixture if workspace_manifest is None else tomllib.loads(workspace_manifest.read_text())
    shutil.copytree(fixture_directory / "src", output / "src")
    build_script = fixture_directory / "build.rs"
    if build_script.is_file():
        shutil.copy2(build_script, output)
    for notice in notice_files(fixture_directory):
        shutil.copy2(notice, output)
    inheritance = workspace.get("workspace", {}).get("package", {})
    expression, license_file = package_license(fixture["package"], inheritance, fixture_directory,
                                               workspace_manifest.parent if workspace_manifest else fixture_directory)
    license_line = f"license = {json.dumps(expression)}\n" if expression else ""
    if license_file:
        shutil.copy2(license_file, output / license_file.name)
        license_line += f"license-file = {json.dumps(license_file.name)}\n"
    requested = set()

    def registry_dependencies(entries):
        for dependency, options in sorted(entries.items()):
            registry = {"version": options} if isinstance(options, str) else dict(options)
            if registry.pop("workspace", False):
                inherited = workspace["workspace"]["dependencies"][dependency]
                inherited = {"version": inherited} if isinstance(inherited, str) else inherited
                registry = inherited | registry
                if "features" in inherited and "features" in options:
                    registry["features"] = list(dict.fromkeys(inherited["features"] + options["features"]))
            package = registry.get("package", dependency)
            if package in versions:
                pin = f"={versions[package]}"
                requirement = registry.get("version", "")
                if requirement.startswith("=") and requirement[1:].strip() != versions[package]:
                    raise ValueError(f"{name}: {dependency} requires {requirement}, release has {pin}")
                registry.pop("path", None)
                registry["version"] = pin
                requested.add(package)
            if "path" in registry or "version" not in registry:
                raise ValueError(f"{name}: {dependency} cannot be resolved from the registry")
            declaration = ", ".join(f"{key} = {json.dumps(value)}" for key, value in registry.items())
            yield f"{dependency} = {{ {declaration} }}\n"

    dependencies = [f"\n[{section}]\n" + "".join(registry_dependencies(entries))
                    for section, entries in dependency_sections(fixture)]
    binaries = "".join("\n[[bin]]\n" + "".join(f"{key} = {json.dumps(value)}\n" for key, value in entry.items())
                       for entry in fixture.get("bin", []))
    features = fixture.get("features", {}) | (extra_features or {})
    feature_declarations = "".join(f"{key} = {json.dumps(value)}\n" for key, value in features.items())
    profile = workspace.get("profile", {}).get("release", {})
    release_profile = "".join(f"{key} = {json.dumps(value)}\n" for key, value in profile.items())
    (output / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.1.0"\n'
        f'edition = "{release["edition"]}"\nrust-version = "{release["rust-version"]}"\n'
        f'{license_line}'
        'publish = false\n\n[workspace]\n\n[lib]\ncrate-type = ["cdylib", "rlib"]\n'
        + binaries
        + ("\n[features]\n" + feature_declarations if features else "")
        + "".join(dependencies)
        + ("\n[profile.release]\n" + release_profile if profile else "")
    )
    return sorted(requested)


def publish_set(metadata, requested, patches):
    packages = {entry["name"]: entry for entry in metadata["packages"]}
    included = set()
    registry = {}
    pending = list(requested)
    while pending:
        name = pending.pop()
        if name in included:
            continue
        package = packages[name]
        if package["publish"] == []:
            raise ValueError(f"{name} disables publishing")
        included.add(name)
        for dependency in package["dependencies"]:
            if dependency["kind"] == "dev":
                continue
            child = dependency["name"]
            if child in packages and dependency.get("path") is not None:
                if dependency["req"] != f"={packages[child]['version']}":
                    raise ValueError(f"{name}: unpinned release dependency {child}")
                pending.append(child)
            elif dependency.get("path") is not None or child in patches:
                requirement = dependency["req"]
                if child.startswith("cdk-rsx") or not requirement.startswith("="):
                    raise ValueError(f"{name}: unpinned or unbundled release dependency {child}")
                if registry.setdefault(child, requirement) != requirement:
                    raise ValueError(f"{name}: conflicting registry requirement for {child}")
    return [packages[name] for name in sorted(included)], registry


def registry_inputs(cargo, project, requirements, env):
    if not any(requirements.values()):
        return None
    project.mkdir(parents=True)
    (project / "lib.rs").touch()
    manifest = project / "Cargo.toml"
    dependencies = []
    for section, entries in requirements.items():
        if not entries:
            continue
        dependencies.append(f"\n[{section}]\n")
        for name, requirement in sorted(entries.items()):
            if isinstance(requirement, str):
                declaration = json.dumps(requirement)
            else:
                fields = ", ".join(f"{key} = {json.dumps(value)}" for key, value in requirement.items())
                declaration = f"{{ {fields} }}"
            dependencies.append(f"{name} = {declaration}\n")
    manifest.write_text(
        '[package]\nname = "rsx-rehearsal-registry-inputs"\nversion = "0.1.0"\n'
        'edition = "2024"\npublish = false\n\n[lib]\npath = "lib.rs"\n'
        + "".join(dependencies)
    )
    run(cargo, "generate-lockfile", cwd=project, env=env)
    run(cargo, "fetch", "--locked", cwd=project, env=env)
    return manifest


def external_requirements(manifest, versions):
    return {
        section: {
            name: options for name, options in entries.items()
            if (options.get("package", name) if isinstance(options, dict) else name) not in versions
        }
        for section, entries in dependency_sections(manifest)
    }


def verify_vendor_sources(source, archive_files):
    generated = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json"}
    required = {path.relative_to(source).as_posix()
                for directory in ("src", "c")
                for path in (source / directory).rglob("*")
                if path.is_file() and path.name != ".gitignore"}
    required.update(path.name for path in source.glob("LICENSE*") if path.is_file())
    required.add("upstream-source.json")
    if (source / "build.rs").is_file():
        required.add("build.rs")
    for relative in sorted(required | (archive_files.keys() - generated)):
        original = source / relative
        if (relative not in archive_files or not original.is_file()
                or digest(original) != archive_files[relative]):
            raise ValueError(f"{source.name}: published vendor input differs: {relative}")


def previous_package_pins(path):
    """Load the preceding release's immutable crates.io package roster."""
    data = json.loads(path.read_text())
    if isinstance(data, dict):
        data = data.get("sdk_packages")
    if not isinstance(data, list) or not data:
        raise ValueError("previous public packages must be a nonempty package roster")
    pins = {}
    names = set()
    for row in data:
        if not isinstance(row, dict):
            raise ValueError("invalid previous public package record")
        name, version, checksum = (row.get(field) for field in ("name", "version", "sha256"))
        if (not all(isinstance(value, str) for value in (name, version, checksum))
                or not re.fullmatch(r"[a-zA-Z0-9_-]+", name)
                or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9a-zA-Z.+-]+)?", version)
                or not re.fullmatch(r"[0-9a-f]{64}", checksum)
                or name in names):
            raise ValueError(f"invalid or duplicate previous public package pin: {name!r} {version!r}")
        names.add(name)
        pins[name, version] = checksum
    return pins


def retained_archive_inputs(pins, manifest, cargo_home):
    locked = {(row["name"], row["version"]): (row.get("source"), row.get("checksum"))
              for row in tomllib.loads(manifest.with_name("Cargo.lock").read_text())["package"]}
    cache = cargo_home / "registry" / "cache"
    archives = {}
    for (name, version), checksum in sorted(pins.items()):
        filename = f"{name}-{version}.crate"
        if locked.get((name, version)) != (CRATES_IO, checksum):
            raise ValueError(f"crates.io lock checksum differs from the previous release: {filename}")
        matches = [path for path in sorted(cache.glob(f"*/{filename}"))
                   if path.is_file() and digest(path) == checksum]
        if not matches:
            raise ValueError(f"no checksum-verified crates.io archive for retained package {filename}")
        archives[name, version] = matches[0]
    return archives


def verify_retained_source(source, archive_files):
    # Cargo normalizes Cargo.toml, generates the lock and records VCS state.
    # The original manifest and shipped production inputs must still agree.
    # Projected Markdown can link to the original release commit.
    generated = {"Cargo.lock", "Cargo.toml", "Cargo.toml.orig", ".cargo_vcs_info.json"}
    if archive_files.get("Cargo.toml.orig") != digest(source / "Cargo.toml"):
        raise ValueError(f"{source.name}: retained manifest changed without a version bump")
    for relative, checksum in sorted(archive_files.items()):
        if relative in generated or Path(relative).suffix.lower() == ".md":
            continue
        current = source / relative
        if not current.is_file() or digest(current) != checksum:
            raise ValueError(f"{source.name}: retained package input changed without a version bump: {relative}")


def verify_embedded_sdk_locks(packages, checksums, vendor):
    """Check the standalone lockfiles Cargo generated for the new archives."""
    sdk_names = {name for name, _ in checksums}
    for package in packages:
        key = package["name"], package["version"]
        lock = vendor / f"{key[0]}-{key[1]}" / "Cargo.lock"
        for row in tomllib.loads(lock.read_text())["package"]:
            dep = row["name"], row["version"]
            if dep == key and "source" not in row:
                continue
            if dep[0] not in sdk_names and not dep[0].startswith("cdk-rsx"):
                continue
            checksum = checksums.get(dep)
            if checksum is None or row.get("source") != CRATES_IO or row.get("checksum") != checksum:
                raise ValueError(f"{lock.parent.name}: embedded lock does not pin the staged archive for {dep}")


def stage_archives(packages, archives, vendor, sdk, *, retained=None):
    retained = retained or {}
    checksums = {}
    for package in packages:
        name, version = package["name"], package["version"]
        basename = f"{name}-{version}"
        archive = archives / f"{basename}.crate"
        extracted = vendor / basename
        if extracted.exists():
            raise ValueError(f"registry replacement already contains {basename}")
        checksum = digest(archive)
        retained_checksum = retained.get((name, version))
        if retained_checksum is not None and checksum != retained_checksum:
            raise ValueError(f"retained package archive checksum differs: {basename}")
        with tarfile.open(archive, "r:gz") as bundle:
            names = set()
            for member in bundle.getmembers():
                path = Path(member.name)
                if (path.parts[:1] != (basename,) or ".." in path.parts or path in names
                        or path == Path(basename, ".cargo-checksum.json")
                        or not (member.isdir() or member.isfile())):
                    raise ValueError(f"unexpected path in {archive}: {member.name}")
                names.add(path)
            bundle.extractall(vendor, filter="data")
        package_source = Path(package["manifest_path"]).parent
        files = {path.relative_to(extracted).as_posix(): digest(path)
                 for path in extracted.rglob("*") if path.is_file()}
        normalized = tomllib.loads((extracted / "Cargo.toml").read_text())["package"]
        if normalized.get("license") != package.get("license"):
            raise ValueError(f"{basename}: published license expression differs")
        if license_file := package.get("license_file"):
            original = (package_source / license_file).resolve()
            expected = (original.relative_to(package_source).as_posix()
                        if original.is_relative_to(package_source) else original.name)
            if normalized.get("license-file") != expected or files.get(expected) != digest(original):
                raise ValueError(f"{basename}: published license file differs")
        for notice in notice_files(package_source):
            if files.get(notice.name) != digest(notice):
                raise ValueError(f"{basename}: published notice differs: {notice.name}")
        # Vendored upstream documentation is kept at its original source and
        # may link to files in the upstream workspace.
        if retained_checksum is not None:
            verify_retained_source(package_source, files)
        elif "vendor" in package_source.relative_to(sdk).parts:
            verify_vendor_sources(package_source, files)
        else:
            for document in release_docs.documents(package_source):
                relative = document.relative_to(package_source)
                archive_doc = extracted / relative
                if not archive_doc.is_file() or archive_doc.read_bytes() != document.read_bytes():
                    raise ValueError(f"{basename} does not contain the projected {relative}")
            release_docs.check(extracted)
        write_json(extracted / ".cargo-checksum.json", {"files": files, "package": checksum})
        checksums[name, version] = checksum
    return checksums


def check_consumer(metadata, lock, checksums, vendor, *, complete=True):
    selected = set()
    locked = {(p["name"], p["version"]): p for p in lock["package"]}
    for package in metadata["packages"]:
        key = package["name"], package["version"]
        if key not in checksums and not key[0].startswith("cdk-rsx"):
            continue
        if (package["source"] != CRATES_IO or key not in checksums
                or not Path(package["manifest_path"]).is_relative_to(vendor)
                or locked[key].get("checksum") != checksums[key]):
            raise ValueError(f"consumer did not select the packaged source of {key}")
        if key in selected:
            raise ValueError(f"duplicate SDK package {key}")
        selected.add(key)
    if not selected or (complete and selected != checksums.keys()):
        raise ValueError(f"packaged dependencies and selected closure differ: {checksums.keys() - selected}")
    return selected


def smoke_authoring(app, sdk, metadata, version):
    roots = {package["name"]: Path(package["manifest_path"]).parent
             for package in metadata["packages"] if package["version"] == version}
    evidence = {}
    if facade := roots.get("cdk-rsx"):
        bundled = sdk / "crates/cdk-rsx" / CREATION_SKILL
        installed = app / ".agents" / CREATION_SKILL
        shutil.copytree(bundled, installed)
        skill = installed / "SKILL.md"
        if skill.read_bytes() != (facade / CREATION_SKILL / skill.name).read_bytes():
            raise ValueError("installed creation skill differs from the resolved facade package")
        consumer = facade / "docs/consumer.md"
        evidence.update(installed_skill=str(skill.relative_to(app)), skill_sha256=digest(skill),
                        resolved_consumer_guide=str(consumer), resolved_consumer_guide_sha256=digest(consumer))
    if store := roots.get("cdk-rsx-store"):
        guide = store / "docs/authoring.md"
        evidence.update(resolved_store_authoring=str(guide), resolved_store_authoring_sha256=digest(guide))
    return evidence


@contextmanager
def export_tools(output, *, git_root=ROOT, release_tag=None, extra=()):
    if output.is_relative_to(git_root):
        raise ValueError("use a fresh output directory outside the harness checkout")
    output.mkdir()
    commit = run("git", "rev-parse", "--verify", "HEAD^{commit}", cwd=git_root, capture=True).strip()
    paths = ("cdk-rsx", release_docs.LICENSE_MAP, FIXTURE_WORKSPACE, POCKETIC_PIN, *release_docs.EXAMPLES,
             *(Path("docs") / guide for guide in release_docs.SHARED_GUIDES),
             *(release_docs.POCKETIC_HOST / name for name in HOST_FILES), *extra)
    # Historical release fixtures need not have the verification tree.
    if run("git", "ls-tree", "--name-only", commit, "verification", cwd=git_root, capture=True).strip():
        paths += ("verification",)
    with tempfile.TemporaryDirectory(dir=output) as snapshot:
        source = Path(snapshot)
        with tempfile.TemporaryFile(dir=source) as tree:
            subprocess.run(["git", "archive", commit, "--", *paths], cwd=git_root, stdout=tree, check=True)
            tree.seek(0)
            with tarfile.open(fileobj=tree, mode="r:") as bundle:
                for member in bundle.getmembers():
                    if not (member.isdir() or member.isfile()):
                        raise ValueError(f"release input is not a regular file: {member.name}")
                bundle.extractall(source, filter="data")
        yield source, commit, *archive_tools(source, commit, output, git_root, release_tag)


def rehearse(output, pocket_ic, mixed_ashroot=False, orchestration=False, stage_consumers=(), all_packages=False,
             *, release_tag=None, cli=False, previous_public_packages=None, downstream_proofs=None,
             proof_pocket_ic=None):
    if downstream_proofs:
        orchestration = True
    app, vendor = (output / name for name in ("consumer", "vendor"))
    consumers = []
    starter_manifests = {}
    extra = (CHAT_REPLAY,) if proof_pocket_ic else ()
    with export_tools(output, release_tag=release_tag, extra=extra) as (source_root, commit, archive, release, versions):
        with tarfile.open(archive, "r:gz") as bundle:
            bundle.extractall(output, filter="data")
        sdk = output / f'cdk-rsx-{release["version"]}'
        fixture_workspace = source_root / FIXTURE_WORKSPACE
        if stage_consumers:
            requested = set()
            for source in stage_consumers:
                name = tomllib.loads((source / "Cargo.toml").read_text())["package"]["name"]
                consumer = output / "consumers" / name
                requested.update(create_app(consumer, release, versions, source, name))
                consumers.append(consumer)
        elif mixed_ashroot:
            requested = create_app(app, release, versions, source_root / ASHROOT, "ashroot-probe-canister",
                                   workspace_manifest=fixture_workspace)
            artifact_name, features = "ashroot", ["--features", "mixed"]
        elif orchestration:
            requested = create_app(app, release, versions, source_root / CHAT, "rrt-chat-canister",
                                   {"release-tripwire": ["cdk-rsx-reactor/tripwire"]},
                                   workspace_manifest=fixture_workspace)
            if downstream_proofs:
                starters = set(requested) | {"cdk-rsx-cli"}
                for example in ("settlement", "rechain"):
                    template = sdk / CLI_PACKAGE / "templates" / example / "Cargo.toml.in"
                    starter_manifests[example] = manifest = tomllib.loads(template.read_text())
                    for section in ("dependencies", "build-dependencies"):
                        starters.update(manifest.get(section, {}).keys() & versions.keys())
                requested = sorted(starters)
                shutil.copytree(sdk / CLI_PACKAGE / "assets/proofs/contracts/chat", app / "proof")
                if proof_pocket_ic:
                    test = app / "test"
                    test.mkdir()
                    shutil.copy2(source_root / CHAT_REPLAY, test)
                    for filename in ("package.json", "package-lock.json"):
                        shutil.copy2(sdk / CLI_PACKAGE / "templates/quickstart/test" / filename, test)
            artifact_name, features = "rrt-chat", []
        else:
            shutil.copytree(sdk / QUICKSTART_EXAMPLE, app)
            requested = sorted(tomllib.loads((app / "Cargo.toml").read_text())["dependencies"])
            if cli:
                starters = set(requested) | {"cdk-rsx-cli"}
                for example in CLI_EXAMPLES:
                    template = sdk / CLI_PACKAGE / "templates" / example
                    file = "fixture/Cargo.toml.in" if example == "ashroot" else "Cargo.toml.in"
                    manifest = tomllib.loads((template / file).read_text())
                    starter_manifests[example] = manifest
                    for section in ("dependencies", "build-dependencies"):
                        starters.update(manifest.get(section, {}).keys() & versions.keys())
                requested = sorted(starters)
            artifact_name, features = "quickstart", []
    toolchain = tomllib.loads((sdk / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    rustup_home = output / "rustup" if cli else sdk / ".rustup"
    env = dict(os.environ, RUSTUP_HOME=str(rustup_home), RUSTUP_TOOLCHAIN=toolchain,
               CARGO_HOME=str(output / "package-home"), CARGO_TARGET_DIR=str(output / "package-target"),
               TMPDIR=str(output / "temp"))
    (output / "temp").mkdir()
    env.pop("CARGO_ENCODED_RUSTFLAGS", None)
    env.pop("RUSTFLAGS", None)
    env.pop("RUSTC_WRAPPER", None)
    env.pop("RUSTC_WORKSPACE_WRAPPER", None)
    env.setdefault("CARGO_BUILD_JOBS", "4")
    if downstream_proofs:
        # Reuse only the provisioned toolchain. Package and consumer Cargo
        # homes remain independent, including when staging from an offline seed.
        env["RUSTUP_HOME"] = os.environ.get("RUSTUP_HOME", str(ROOT / "cdk-rsx/.rustup"))
        env["RUSTUP_AUTO_INSTALL"] = "0"
        if os.environ.get("CARGO_HOME"):
            seed = Path(os.environ["CARGO_HOME"]) / "registry"
            if seed.is_dir():
                shutil.copytree(seed, Path(env["CARGO_HOME"]) / "registry")
    elif cli:
        run("rustup", "toolchain", "install", toolchain, "--profile", "minimal",
            "--component", "rust-src", "--no-self-update", cwd=output, env=env)
    else:
        run("bash", sdk / "tools/wasm-retain/setup.sh", cwd=sdk, env=env)
    rustc = Path(run("rustup", "which", "--toolchain", toolchain, "rustc",
                     cwd=sdk, env=env, capture=True).strip())
    cargo = rustc.with_name("cargo")
    env.update(RUSTC=str(rustc), RUSTDOC=str(rustc.with_name("rustdoc")),
               PATH=str(cargo.parent) + os.pathsep + env["PATH"])
    compiler = run(rustc, "-Vv", cwd=sdk, env=env, capture=True)
    host = next(line.removeprefix("host: ") for line in compiler.splitlines() if line.startswith("host: "))
    env["CARGO_BUILD_TARGET"] = host
    run(cargo, "fetch", "--locked", cwd=sdk, env=env)
    metadata = json.loads(run(cargo, "metadata", "--no-deps", "--format-version", "1",
                              "--offline", "--locked", cwd=sdk, env=env, capture=True))
    patches = tomllib.loads((sdk / "Cargo.toml").read_text()).get("patch", {}).get("crates-io", {})
    packages, registry = publish_set(metadata, versions if all_packages else requested, patches)
    retained = {}
    if previous_public_packages is not None:
        previous_digest = digest(previous_public_packages)
        prior = previous_package_pins(previous_public_packages)
        package_keys = {(entry["name"], entry["version"]) for entry in packages}
        retained = {key: prior[key] for key in sorted(prior.keys() & package_keys)}
    new_packages = [entry for entry in packages if (entry["name"], entry["version"]) not in retained]
    archive_paths = output / "package-target" / "package"
    sync_manifests = [registry_inputs(cargo, output / "registry-inputs/sdk",
                                      {"dependencies": registry}, env)]
    hosted = {}
    if retained:
        manifest = registry_inputs(cargo, output / "registry-inputs/retained-sdk",
                                   {"dependencies": {name: f"={version}" for name, version in retained}}, env)
        hosted = retained_archive_inputs(retained, manifest, Path(env["CARGO_HOME"]))
        sync_manifests.append(manifest)
    for consumer in consumers:
        manifest = tomllib.loads((consumer / "Cargo.toml").read_text())
        sync_manifests.append(registry_inputs(cargo, output / "registry-inputs/consumers" / consumer.name,
                                              external_requirements(manifest, versions), env))
    for example, manifest in starter_manifests.items():
        sync_manifests.append(registry_inputs(cargo, output / "registry-inputs/starters" / example,
                                              external_requirements(manifest, versions), env))
    if new_packages:
        run(cargo, "package", "--locked", "--offline", "--target", host,
            *[arg for entry in new_packages for arg in ("-p", entry["name"])], cwd=sdk, env=env)
    archive_paths.mkdir(parents=True, exist_ok=True)
    for source in hosted.values():
        target = archive_paths / source.name
        if target.exists():
            raise ValueError(f"attempted to repack a retained crate: {source.name}")
        shutil.copyfile(source, target)
    sync = [arg for manifest in sync_manifests if manifest for arg in ("--sync", manifest)]
    run(cargo, "vendor", "--locked", "--offline", "--versioned-dirs", *sync, vendor, cwd=sdk, env=env)
    sysroot = Path(run(rustc, "--print", "sysroot", cwd=sdk, env=env, capture=True).strip())
    for directory in (sysroot / "lib/rustlib/src/rust/library/vendor").iterdir():
        destination = vendor / directory.name
        if not destination.exists():
            shutil.copytree(directory, destination)
        elif json.loads((directory / ".cargo-checksum.json").read_text()) != json.loads(
            (destination / ".cargo-checksum.json").read_text()
        ):
            raise ValueError(f"conflicting vendor sources for {directory.name}")
    # Cargo vendor supplies the retained crates' external closure, but leave the
    # exact SDK source trees to the same verified archive extraction as new crates.
    for name, version in retained:
        extracted = vendor / f"{name}-{version}"
        if not extracted.is_dir() or extracted.is_symlink():
            raise ValueError(f"retained crates.io source missing from vendor: {name}-{version}")
        shutil.rmtree(extracted)
    checksums = stage_archives(packages, archive_paths, vendor, sdk, retained=retained)
    if previous_public_packages is not None:
        verify_embedded_sdk_locks(new_packages, checksums, vendor)
    consumer_home = output / "consumer-home"
    consumer_home.mkdir()
    (consumer_home / "config.toml").write_text(
        '[source.crates-io]\nreplace-with = "release-archives"\n\n[source.release-archives]\n'
        f'directory = {json.dumps(str(vendor))}\n'
    )
    digest_groups = {
        "source_commit": commit,
        "bundle": {"file": archive.name, "sha256": digest(archive)},
        "sdk_packages": [{"name": name, "version": version, "sha256": checksum}
                         for (name, version), checksum in sorted(checksums.items())],
    }
    if previous_public_packages is not None:
        if digest(previous_public_packages) != previous_digest:
            raise ValueError("previous public package roster changed during staging")
        digest_groups["previous_public_packages_sha256"] = previous_digest
        digest_groups["retained_sdk_packages"] = [
            row for row in digest_groups["sdk_packages"] if (row["name"], row["version"]) in retained
        ]
        digest_groups["new_sdk_packages"] = [
            row for row in digest_groups["sdk_packages"] if (row["name"], row["version"]) not in retained
        ]
    env.update(CARGO_HOME=str(consumer_home), CARGO_TARGET_DIR=str(output / "consumer-target"))
    if stage_consumers:
        closure_features = ["--all-features"]
        digest_groups["consumers"] = {}
    else:
        # Check Chat's optional codec closure and build its IC Wire transport.
        closure_features = ["--features", "release-tripwire"] if orchestration else features
    for consumer in consumers or [app]:
        shutil.copy2(sdk / "rust-toolchain.toml", consumer)
        run(cargo, "generate-lockfile", "--offline", cwd=consumer, env=env)
        lock = consumer / "Cargo.lock"
        locked = tomllib.loads(lock.read_text())
        metadata = json.loads(run(cargo, "metadata", "--format-version", "1", "--offline", "--locked",
                                  *closure_features, cwd=consumer, env=env, capture=True))
        selected = check_consumer(metadata, locked, checksums, vendor,
                                  complete=not (stage_consumers or all_packages or cli or downstream_proofs))
        lock_sha256 = digest(lock)
        authoring = smoke_authoring(consumer, sdk, metadata, release["version"])
        if stage_consumers:
            digest_groups["consumers"][consumer.name] = {
                "lock_sha256": lock_sha256,
                "sdk_packages": [{"name": name, "version": version} for name, version in sorted(selected)],
                "authoring": authoring,
            }
        else:
            digest_groups.update(consumer_lock_sha256=lock_sha256, consumer_authoring=authoring)
    receipt = output / ".release-inputs.json"
    write_json(receipt, digest_groups)
    receipt.replace(output / "release-inputs.json")
    if stage_consumers or (all_packages and pocket_ic is None and not orchestration):
        return
    if downstream_proofs:
        rehearse_proofs(output, release["version"], downstream_proofs, cargo, env, proof_pocket_ic)
        return
    if cli:
        rehearse_cli(output, release["version"], pocket_ic, env)
        return
    artifact = output / "artifacts"
    run(sys.executable, sdk / "tools/build-app.py", "--manifest-path", app / "Cargo.toml",
        "--name", artifact_name, "--out-dir", artifact, "--offline", "--locked",
        "--compatibility-package-archives", output / "package-target/package", *features,
        cwd=app, env=env)
    if mixed_ashroot:
        results = ROOT / "tests/tmp"
        results.mkdir(exist_ok=True)
        result = Path(tempfile.mkdtemp(prefix="packaged-ashroot-", dir=results)) / "installed"
        host_env = dict(os.environ, CDK_RSX_WIRE_RUNTIME=str(artifact / f"{artifact_name}.wire.runtime.mjs"))
        host_env.pop("LD_LIBRARY_PATH", None)
        host_env.pop("LD_PRELOAD", None)
        run("node", ROOT / "tests/pocketic/ashroot-lifecycle.mjs", f"--mixed={artifact / artifact_name}",
            f"--pocket-ic={pocket_ic}", f"--output={result}", cwd=ROOT, env=host_env)
        shutil.copyfile(result / "result.json", output / "result.json")
    elif not orchestration:
        host = sdk / QUICKSTART_HOST
        node_env = dict(os.environ, npm_config_cache=str(output / "npm-cache"))
        run("npm", "ci", "--ignore-scripts", cwd=host, env=node_env)
        run("node", host / "packaged-quickstart.mjs", f"--packaged={artifact / artifact_name}",
            f"--pocket-ic={pocket_ic}", f"--result={output / 'result.json'}", cwd=host)


def stage_retry_variant(app, variant):
    """Change only the Rust safety and evidence declarations, keeping the peer and graph intact."""
    shutil.copytree(app, variant)
    for name in ("rules.rs", "operations.rs"):
        path = variant / "src/workflows/send" / name
        source = path.read_text()
        if (source.count("flow::Safety::Reconcile") != 1
                or source.count("flow::Evidence::Reconcile") != int(name == "rules.rs")):
            raise ValueError(f"{name}: Chat participant declaration changed")
        source = source.replace("flow::Safety::Reconcile", "flow::Safety::Idempotent")
        path.write_text(source.replace("flow::Evidence::Reconcile", "flow::Evidence::Receipt"))

    # Both modules must be present in the source snapshot before building.
    # The policy assumes peer retention. The lifecycle allows a second effect.
    proof = variant / "proof"
    (proof / "ReceiptDelivery.tla").write_text(r"""---- MODULE ReceiptDelivery ----
EXTENDS WorkflowData
ReceiptPolicy == safety = "Idempotent"
OneEffect == effects <= 1
NeverRetried == ~(phase = "Delivered" /\ safety = "Idempotent")
NeverReconciled == ~(phase = "Denied" /\ safety = "Reconcile")
====
""")
    (proof / "ReceiptDelivery.cfg").write_text(
        'SPECIFICATION Spec\nCONSTANT Mode = "Safety"\nINVARIANTS ReceiptPolicy OneEffect\n')
    (proof / "RetryControl.tla").write_text(r"""---- MODULE RetryControl ----
EXTENDS WorkflowLifecycle
IssuedFirst == TaskEffects <= attempt
OneEffect == TaskEffects <= 1
NeverRepeated == ~(phase = "Callback" /\ attempt = 2 /\ TaskEffects = 2)
====
""")
    (proof / "RetryControl.cfg").write_text("SPECIFICATION Spec\nINVARIANTS IssuedFirst OneEffect\n")


def check_chat_proof(result, mode, witness, properties):
    """Check that the policy, graph witnesses and obligations belong to this particular image."""
    [participant] = result["inputs"]["participants"]
    node = participant["node"]
    pointer = "/States/DeliverRemote"
    retry = mode == "Idempotent"
    evidence = "Receipt" if retry else "Reconcile"
    checks = {row["name"]: row for row in result["checks"]}
    if (result["status"] != "conditional" or result["unconditional"] or result["unsupported"]
            or result["implementation"] != "unresolved" or any(row["imported"] for row in result["sdkContracts"])
            or any(row["status"] != "bounded" for row in result["checks"])):
        raise ValueError(f"{mode}: expected a conditional proof with completed model checks")
    if (participant["safety"] != mode or participant["evidence"] != evidence
            or participant["pointer"] != pointer or participant["contractId"] != "chat.deliver.v1"):
        raise ValueError(f"{mode}: compiled participant mismatch")

    control, excluded = ("BoundShortReceipt", "BoundBlindRetry") if retry else ("BoundBlindRetry", "BoundShortReceipt")
    reach = f"ReachRemote{node}"
    follow = f"LifecycleRepeat{node}" if retry else f"LifecycleRecovery{node}"
    witnesses = ("LifecycleSuccess", "LifecycleFailure", reach, follow)
    scopes = {
        "shared-model": ("CallTurns", "DeliveryCluster", "AsyncDelivery"),
        "generic-policy": ("Safety", "BlindRetry", "ShortReceipt"),
        "compiled-policy": ("BoundSafety", control, "Coverage"),
        "workflow": ("Lifecycle", *witnesses),
    }
    for scope, names in scopes.items():
        for name in names:
            if checks[name]["scope"] != scope:
                raise ValueError(f"{mode}: expected {scope} for {name}")
    if (checks["BlindRetry"]["violation"] != "NoBlindRetry" or checks["ShortReceipt"]["violation"] != "SingleEffect"
            or excluded in checks or checks[control]["violation"] != ("SingleEffect" if retry else "NoBlindRetry")
            or checks["Coverage"]["violation"] != witness):
        raise ValueError(f"{mode}: wrong policy control or witness")
    for name in (control, "Coverage"):
        trace = checks[name]["trace"]
        if not trace or any(step["source"]["pointer"] != pointer or step["state"]["safety"] != mode for step in trace):
            raise ValueError(f"{mode}: {name} did not use the installed participant")
    for name in witnesses:
        row = checks[name]
        if (row["violation"] != "Never" + name or row["trace"][0]["source"]["pointer"] != "/States/Route"
                or (name in (reach, follow) and row["trace"][-1]["state"]["safety"] != mode)):
            raise ValueError(f"{mode}: missing workflow coverage for {name}")

    claims = result["claims"]
    assumptions = result["assumptions"]
    if ([c["name"] for c in claims] != properties or len({c["check"] for c in claims}) != len(properties)
            or any(c["status"] != "conditional" or c["modelStatus"] != "bounded" or not c["witnessReached"]
                   or c["witnesses"] != [{"name": witness, "check": "Coverage", "claims": properties}]
                   or checks[c["check"]]["scope"] != "compiled-policy" for c in claims)
            or any(not a["owner"] or not a["justification"] or not a["claims"] for a in assumptions)):
        raise ValueError(f"{mode}: missing named claims or assumption ownership")
    bindings = [r["obligation"] for r in assumptions if "obligation" in r]
    if not any(b["kind"] == "operation" and b["pointer"] == pointer + "/Operation"
               and b["binding"].endswith("::SendView::remote") and b["bindingKind"] == "declared"
               and b["implementation"] == "unresolved" for b in bindings):
        raise ValueError(f"{mode}: missing declared Chat operation")
    for kind in ("participant", "receipt-retention"):
        rows = [a for a in assumptions if a.get("obligation", {}).get("kind") == kind]
        if kind == "receipt-retention" and not retry:
            if rows:
                raise ValueError("Reconcile must not require idempotent receipt retention")
            continue
        [row] = rows
        if (row["owner"] != "peer" or row["participant"] != participant or row["status"] != "unresolved"
                or any(c["id"] not in row["claims"] or row["id"] not in c["assumptions"] for c in claims)):
            raise ValueError(f"{mode}: {kind} dependency is missing from a named claim")


def rehearse_design(cli, output, jar, env):
    """A first conversation starts with no Rust, Cargo manifest or application."""
    app = output / "idea"
    app.mkdir()
    run(cli, "proof", "init", cwd=app, env=env)
    run(cli, "proof", "doctor", "--design-only", "--tlc-jar", jar, cwd=app, env=env)
    evidence = output / "idea-design"
    run(cli, "proof", "check", "--design-only", "--tlc-jar", jar, "--out-dir", evidence,
        cwd=app, env=env)
    report = json.loads((evidence / "report.json").read_bytes())
    model = report["claims"][0]["model"]
    if (report["status"] != "design-checked" or report["qualified"]
            or model["target"] != "ic" or "ICRules" not in model["loadedModules"]
            or [row["status"] for row in report["checks"]] != ["bounded", "fault-detected"]
            or set(model["witnesses"]) != {"NeverSold", "NeverUncertain", "NeverTrapped", "NeverRecovered"}):
        raise ValueError("the packaged default needs a checked IC design, recovery and a fault control")
    return digest(evidence / "report.json")


def qualified_workspace(cli, output, app, directory, jar, env, pocket_ic, claim, expected, kinds):
    """Require the packaged app's exact evidence, including both sides of step checking."""
    run("npm", "ci", "--ignore-scripts", "--prefix", "test", cwd=app, env=env)
    tools = ("--tlc-jar", jar, "--pocket-ic", pocket_ic)
    run(cli, "proof", "doctor", *tools, cwd=app, env=env)
    run(cli, "proof", "check", "--qualify", *tools, "--offline",
        "--compatibility-package-archives", output / "package-target/package",
        "--out-dir", directory, cwd=app, env=env)
    report = json.loads((directory / "report.json").read_bytes())
    if (report["status"] != "checks-passed" or report["implementation"] != "unresolved"
            or report["skipped"] or not report["qualificationRequested"] or not report["qualified"]
            or [r["id"] for r in report["claims"]] != [claim]):
        raise ValueError(f"{app.name}: expected a qualified plan with limited scope")
    result = report["claims"][0]
    if (not result["qualified"] or result["implementation"] != "unresolved"
            or set(result["qualifiedEvidence"]) != expected or set(result["evidenceKinds"]) != kinds):
        raise ValueError(f"{app.name}: incomplete or overstated claim evidence")
    steps = next(row for row in report["checks"] if row["kind"] == "steps")
    evidence = json.loads((directory / steps["name"] / "result.json").read_bytes())
    phases = evidence["phases"]
    if (evidence["status"] != "bounded" or set(phases) != {"native", "installed"}
            or any(not p["selectedCommits"] or p["exclusions"] for p in phases.values())):
        raise ValueError(f"{app.name}: the packaged example must check all observed steps")
    return phases


def reject_extra_credit(cli, output, app, jar, env):
    """Keep the original evidence intact and challenge its check on real Rust."""
    broken = output / "extra-credit"
    broken.mkdir()
    for path in ("src", "proof"):
        shutil.copytree(app / path, broken / path)
    for path in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "build.rs"):
        shutil.copyfile(app / path, broken / path)
    book = broken / "src/book/mod.rs"
    original = book.read_text()
    if original.count("self.credited += amount;") != 1:
        raise ValueError("the extra-credit control must change exactly one Rust credit")
    book.write_text(original.replace("self.credited += amount;", "self.credited += amount + 1;"))
    directory = output / "credit-control"
    result = subprocess.run([
        cli, "model", "compare", "--target", "portable", "--model", "proof/BookRules.tla",
        "--tlc-jar", jar, "--input", "proof/book.rs", "--input", "src/book/mod.rs",
        "--input", "Cargo.lock", "--min-states", "24", "--require-outcome", "commit",
        "--require-outcome", "refusal", "--out-dir", directory, "--",
        "cargo", "test", "--offline", "--locked", "--lib", "settlement_graph",
    ], cwd=broken, env=env)
    report = json.loads((directory / "report.json").read_bytes())
    row = report["counterexample"]
    expected = [63, 37, 0, 0, 7, 37, 1, 37, 7, 37, 1, 1]
    if (result.returncode != 1 or report["status"] != "refuted" or report["phase"] != "native"
            or report["final"] is not True or row["prefix"] != [[0, 0, 0, 0]]
            or row["action"] != [1, 7, 37, 1] or row["expected"]["after"] != expected
            or row["observed"]["after"] != [*expected[:7], 38, *expected[8:]]
            or any(row[side]["kind"] != "commit" or row[side]["reply"] != [1]
                   for side in ("expected", "observed"))):
        raise ValueError("expected a committed credit of 38 instead of 37 in the faulty Rust owner")
    return digest(directory / "report.json")


def rehearse_workspace(cli, output, jar, env, pocket_ic):
    """Run the same editable designs before and after building the packaged starters."""
    idea = rehearse_design(cli, output, jar, env)
    app = output / "settlement"
    run(cli, "new", app, "--example", "settlement", "--agent", "codex", cwd=output, env=env)
    guide = Path(run(cli, "docs", "cdk-rsx", "docs/migrating-0.1.5.md", "--offline",
                     cwd=app, env=env, capture=True).strip())
    if "Prepare<ClosureNotice, CommitToken>" not in guide.read_text():
        raise ValueError("the resolved SDK must ship the direct Rechain port")
    run(cli, "proof", "check", "--design-only", "--tlc-jar", jar,
        "--out-dir", output / "design", cwd=app, env=env)
    design = json.loads((output / "design/report.json").read_bytes())
    if (design["status"] != "design-checked"
            or [(r["name"], r["status"]) for r in design["checks"]] !=
            [("design", "bounded"), ("refund", "fault-detected"), ("missing", "fault-detected")]
            or set(design["checks"][0]["witnesses"]) !=
            {"NeverHeldAfterCredit", "NeverPaid", "NeverRecovered", "NeverStale"}):
        raise ValueError("the settlement design must exercise recovery and detect both unsafe policies")
    result = {"design": digest(output / "design/report.json")}
    rechain = {}
    if pocket_ic:
        common = {"model", "control", "build", "installed", "induction", "steps"}
        steps = qualified_workspace(cli, output, app, output / "workspace", jar, env, pocket_ic,
                                    "ExactSettlement", {"workflow-trace", "installed-steps"},
                                    common | {"contracts", "custom", "workflow"})
        if steps["native"]["rows"] != 192 or steps["installed"]["rows"] != 12:
            raise ValueError("the Settlement relation must cover 192 native and 12 installed rows")
        result["extra_credit_control"] = reject_extra_credit(cli, output, app, jar, env)
        delivery = json.loads((output / "workspace/workflow/report.json").read_bytes())
        trace = delivery["workflowTrace"]
        if (trace["status"] != "matched" or
                [match["step"] for match in trace["matches"]] != ["Blocked", "Denied", "Paid"]):
            raise ValueError("the installed payment did not match one compiled Takt execution")
        view = output / "settlement.html"
        run(cli, "takt", "view", "src/workflows/payout/payout.takt.json",
            "--guide", "workflow-guide.json",
            "--focus", "Credit", "--report", output / "workspace/workflow/report.json",
            "--output", view, cwd=app, env=env)
        payload = view.read_text().split('id="snapshot">', 1)[1].split("</script>", 1)[0]
        if [c["step"] for c in json.loads(payload)["checkpoints"]] != ["Blocked", "Denied", "Paid"]:
            raise ValueError("the workflow view lost a matched checkpoint")
        result["workspace"] = digest(output / "workspace/report.json")
        notices = output / "notices"
        run(cli, "new", notices, "--example", "rechain", "--agent", "codex", cwd=output, env=env)
        directory = output / "notice-workspace"
        rows = qualified_workspace(cli, output, notices, directory, jar, env, pocket_ic,
                                   "Monotone", {"installed-steps"}, common)
        if rows["native"]["rows"] != 168 or rows["installed"]["rows"] != 6:
            raise ValueError("the Rechain relation must cover 168 native transitions and six installed calls")
        rechain["workspace"] = digest(directory / "report.json")
    return {"idea": idea, "settlement": result, "rechain": rechain}


def rehearse_proofs(output, version, jar, cargo, env, pocket_ic=None):
    """Run the public commands from new registry-only applications."""
    app, variant = output / "consumer", output / "idempotent"
    stage_retry_variant(app, variant)
    if pocket_ic:
        # A false application policy, independent of the two SDK mutants.
        (app / "proof/AlwaysRetry.tla").write_text(r"""---- MODULE AlwaysRetry ----
EXTENDS WorkflowData
RequireRetry == ~(phase = "Denied" /\ ~pending /\ ~hasExpiry)
NeverRefused == ~(phase = "Denied" /\ ~pending)
====
""")
        (app / "proof/AlwaysRetry.cfg").write_text(
            'SPECIFICATION Spec\nCONSTANT Mode = "Safety"\nINVARIANT RequireRetry\n')
    install = output / "installed"
    run(cargo, "install", "--locked", "--offline", "--root", install,
        "--version", f"={version}", "cdk-rsx-cli", cwd=output,
        env=dict(env, CARGO_TARGET_DIR=str(output / "cli-target")))
    cli = install / "bin/cdk-rsx"
    if pocket_ic:
        env = dict(env, POCKET_IC_BIN=str(pocket_ic), npm_config_cache=str(output / "npm-cache"))
        for consumer in (app, variant):
            run("npm", "ci", "--ignore-scripts", "--prefix", "test", cwd=consumer, env=env)
    workspaces = rehearse_workspace(cli, output, jar, env, pocket_ic)

    def build(consumer, name, directory, *flags):
        run(cli, "build", "--name", name, "--features", "delivery-pilot", "--locked", "--offline",
            "--out-dir", directory, "--compatibility-package-archives", output / "package-target/package",
            *flags, cwd=consumer, env=env)
        return directory / f"{name}.manifest.json"

    def prove(manifest, module="ChatDelivery", witness="NeverRefusedDelivery"):
        claims = {"ChatDelivery": "MatchingOperation,NoSecondDelivery",
                  "ReceiptDelivery": "ReceiptPolicy,OneEffect",
                  "RetryControl": "IssuedFirst,OneEffect",
                  "AlwaysRetry": "RequireRetry"}[module]
        return [cli, "prove", "--build-manifest", manifest, "--workflow", "src/workflows/send/send.takt.json",
                "--invariants", f"proof/{module}.tla", "--witness", f"{claims}={witness}", "--offline", "--tlc-jar", jar]

    def check(consumer, args, folder, status, code):
        directory = output / folder
        attempt = subprocess.run([*args, "--bounded", "--explain", "--out-dir", directory], cwd=consumer, env=env)
        path = directory / "report.json"
        if attempt.returncode != code or not path.is_file():
            raise ValueError(f"{folder}: expected exit {code} and a proof report, got exit {attempt.returncode}")
        result = json.loads(path.read_bytes())
        if result["status"] != status:
            raise ValueError(f"{folder}: expected {status}, got {result['status']}")
        return result

    manifest = build(app, "chat", output / "artifacts")
    workflow = app / "src/workflows/send/send.takt.json"
    command = prove(manifest)
    first = output / "proof"
    result = check(app, command, "proof", "conditional", 0)
    report = first / "report.json"
    properties = ["MatchingOperation", "NoSecondDelivery"]
    check_chat_proof(result, "Reconcile", "NeverRefusedDelivery", properties)
    sdk = first / "verification"
    run(sys.executable, "-B", sdk / "tools/sdk_contracts.py", "installed",
        "--manifest-path", app / "Cargo.toml", "--output", output / "contracts",
        "--contract", "takt", "--contract", "reactor", "--contract", "store", cwd=app, env=env)
    installed = json.loads((output / "contracts/summary.json").read_bytes())
    if (installed["importable"] or "ic-certification" not in installed["dependencyDifferences"]
            or not all(installed["contracts"][name]["status"] == "matched-source-only"
                       for name in ("takt", "reactor", "store"))):
        raise ValueError("the packaged app failed to match the required orchestration sources")
    run(*command, "--check", report, "--bounded", "--out-dir", output / "rechecked", cwd=app, env=env)

    # A conditional report must remain a failure in normal qualification mode.
    strict = subprocess.run([*command, "--check", report, "--out-dir", output / "strict"], cwd=app, env=env)
    if strict.returncode != 1 or json.loads((output / "strict/report.json").read_bytes()) != result:
        raise ValueError("strict recheck unexpectedly qualified the application or drifted")
    controls = []

    def reject(name, path, replacement, expected):
        before = path.read_bytes()
        if before == replacement:
            raise ValueError(f"{name} control did not change its subject")
        try:
            path.write_bytes(replacement)
            attempt = subprocess.run([*command, "--check", report, "--bounded", "--out-dir", output / name],
                                     cwd=app, env=env, text=True, capture_output=True)
            if attempt.returncode == 0 or expected not in attempt.stderr:
                raise ValueError(f"{name}: expected {expected}, got {attempt.stderr[-1000:]}")
            controls.append(name)
        finally:
            path.write_bytes(before)

    for name, path in (("workflow", workflow), ("lock", app / "Cargo.lock"),
                       ("invariant", app / "proof/ChatDelivery.tla"),
                       ("sdk", output / f"vendor/cdk-rsx-takt-{version}/src/lib.rs"),
                       ("binding", app / "src/workflows/send/rules.rs")):
        reject(name, path, path.read_bytes() + b"\n", "build source changed")
    rules = sdk / "proofs/ic-protocol/ICRules.tla"
    reject("ic-model", rules, rules.read_bytes().replace(b"returns /\\ fits", b"returns"), "stale proof inputs")
    wrong = json.loads(report.read_bytes())
    wrong["checks"][0]["distinct"] += 1
    reject("modified-result", report, json.dumps(wrong).encode(), "claims or results differ")

    # Rebuild a second real artifact. A different target must invalidate the
    # first report even though its graph, property and source versions agree.
    def stale(name, consumer, other):
        changed = subprocess.run([*prove(other), "--check", report, "--bounded", "--out-dir", output / f"{name}-check"],
                                 cwd=consumer, env=env, text=True, capture_output=True)
        if changed.returncode == 0 or "stale proof inputs" not in changed.stderr:
            raise ValueError(f"{name} change did not invalidate the proof: {changed.stderr[-1000:]}")
        controls.append(name)

    stale("target", app, build(app, "chat32", output / "alternate", "--wasm-target", "wasm32-unknown-unknown"))
    second = build(variant, "chat", output / "idempotent-artifacts")
    stale("participant", variant, second)
    missing = check(variant, prove(second), "wrong-witness", "unresolved", 1)
    coverage = next(row for row in missing["checks"] if row["name"] == "Coverage")
    if (coverage["status"] != "unresolved" or "unreachable: NeverRefusedDelivery" not in coverage["reason"]
            or [c["name"] for c in missing["claims"]] != properties
            or any(c["status"] != "unresolved" or c["modelStatus"] != "bounded" or c["witnessReached"]
                   for c in missing["claims"])):
        raise ValueError("the Idempotent build did not reject the Reconcile witness")
    controls.append("wrong-witness")
    retried = prove(second, "ReceiptDelivery", "NeverRetried")
    policy = check(variant, retried, "idempotent-proof", "conditional", 0)
    check_chat_proof(policy, "Idempotent", "NeverRetried", ["ReceiptPolicy", "OneEffect"])
    separate = retried.copy()
    separate[separate.index("--witness") + 1] = "ReceiptPolicy=NeverRetried"
    separate.extend(["--witness", "OneEffect=NeverReconciled"])
    partial = check(variant, separate, "separate-witnesses", "unresolved", 1)
    reached, missing = partial["claims"]
    if (reached["status"] != "conditional" or not reached["witnessReached"]
            or missing["status"] != "unresolved" or missing["witnessReached"]
            or [w["name"] for w in reached["witnesses"]] != ["NeverRetried"]
            or [w["name"] for w in missing["witnesses"]] != ["NeverReconciled"]
            or any(c["modelStatus"] != "bounded" for c in partial["claims"])):
        raise ValueError("a reachable delivery must not cover an unreachable reconciliation")
    controls.append("separate-witnesses")
    windows = {r["name"]: r for r in policy["checks"]}
    ident = policy["inputs"]["participants"][0]["node"]
    for case, phase, now in (("DeliveryBefore", "Delivered", 1), ("DeliveryAt", "Delivered", 2),
                             ("DeliveryAfter", "Delivered", 3), ("RefuseAt", "Denied", 2), ("RefuseAfter", "Denied", 3)):
        window = windows[f"{case}{ident}"]
        last = window["trace"][-1]["state"]
        if (window["scope"] != "compiled-policy" or not last["hasExpiry"] or last["now"] != now
                or last["node"] != ident or last["phase"] != phase or last["effects"] != 1):
            raise ValueError(f"{case}: missing compiled receipt boundary")
    if (policy["workflow"] != result["workflow"]
            or policy["inputs"]["build"]["wasmSha256"] == result["inputs"]["build"]["wasmSha256"]):
        raise ValueError("the variant must exercise the same workflow under a different Wasm policy")

    # The lifecycle deliberately makes no peer deduplication assumption.
    mixed = check(variant, prove(second, "RetryControl", "NeverRepeated"), "mixed-claims", "refuted", 1)
    checks = {row["name"]: row for row in mixed["checks"]}
    good, bad = mixed["claims"]
    counterexample = checks[bad["check"]]
    if (good["name"] != "IssuedFirst" or good["status"] != "conditional"
            or bad["name"] != "OneEffect" or bad["status"] != "refuted"
            or checks["Coverage"]["violation"] != "NeverRepeated" or counterexample["violation"] != "OneEffect"
            or counterexample["trace"][-1]["state"]["effects"] != 2
            or counterexample["trace"][-1]["source"]["pointer"] != "/States/DeliverRemote"
            or any(row["status"] != "bounded" for row in mixed["checks"] if row is not counterexample)):
        raise ValueError("the missing receipt did not refute precisely the lifecycle OneEffect property")
    controls.append("mixed-claims")
    replays = {}
    if pocket_ic:
        for label, consumer, args, status, code, outcome, effects in (
                ("reconcile", app, command, "conditional", 0, "observed", 1),
                ("idempotent", variant, retried, "refuted", 1, "refuted", 2)):
            replay_report = check(consumer, [*args, "--replay-scenario", "test/replay-chat.mjs"],
                                  f"replay-{label}", status, code)
            replay = replay_report["replay"]
            request = replay["nativeRequest"]
            if (request["status"] != "outside-fixture" or request["fixtureBytes"] != 8
                    or request["observedBytes"] != len(bytes.fromhex(replay["operation"]["requestHex"]))
                    or request["observedBytes"] != 37):
                raise ValueError(f"{label}: expected the full 37-byte Chat request outside the native fixture")
            if effects == 2 and (replay["failedProperty"] != "SingleEffect" or
                    any(c["status"] != "unresolved" or not c["refutedAssumptions"]
                        for c in replay_report["claims"])):
                raise ValueError("the refuted receipt guarantee still supports a claim")
            if (replay["status"] != outcome or len(replay["operation"]["key"]) != 5
                    or replay["observations"][-1]["effects"] != effects
                    or replay["retention"][-2:] != [{"messages": 300, "receipt": "1"}, {"messages": 301, "receipt": None}]):
                raise ValueError(f"{label}: wrong installed replay result")
            replays[label] = {"status": outcome, "effects": effects,
                              "report": digest(output / f"replay-{label}/report.json")}
        own = check(app, [*prove(manifest, "AlwaysRetry", "NeverRefused"), "--replay-scenario",
                          "test/replay-chat.mjs", "--replay-case", "Application"], "replay-property", "refuted", 1)
        if (own["claims"][0]["status"] != "refuted" or own["replay"]["status"] != "observed"
                or own["replay"]["violation"] != "RequireRetry"
                or not all(row["matchesCounterexample"] for row in own["replay"]["comparison"])):
            raise ValueError("failed to reproduce the app's refusal counterexample")
        controls.append("application-replay")
    write_json(output / "result.json", {"status": "PASS", "scope": "packaged downstream rehearsal",
               **workspaces,
               "manifest": digest(manifest), "report": digest(report),
               "idempotent": {"manifest": digest(second), "report": digest(output / "idempotent-proof/report.json")},
               "replay": replays, "rejected": controls, "implementation": result["implementation"]})


def check_starter_guidance(executable, demo, vendor, version, example, env):
    skills = {f"cdk-rsx-app-{name}": "cdk-rsx"
              for name in ("create", "build", "test", "evolution", "deploy")}
    skills["cdk-rsx-profile"] = "cdk-rsx"
    if example != "quickstart":
        skills[f"cdk-rsx-{example}-evolution"] = f"cdk-rsx-{example}"
    for name, package in skills.items():
        relative = Path("skills") / name / "SKILL.md"
        installed = demo / ".agents" / relative
        bundled = vendor / f"{package}-{version}" / relative
        if installed.read_bytes() != bundled.read_bytes():
            raise ValueError(f"{example}: installed {name} differs from {bundled}")

    if example == "takt":
        for package, guide in (("cdk-rsx", "docs/consumer.md"),
                               ("cdk-rsx-takt", "docs/authoring.md"),
                               ("cdk-rsx-takt", "docs/evolution.md")):
            located = run(executable, "docs", package, guide, cwd=demo, env=env, capture=True).strip()
            expected = vendor / f"{package}-{version}" / guide
            if Path(located) != expected.resolve(strict=True):
                raise ValueError(f"unexpected {package} guide: {located}")


def check_mixed_minima_policies(results, images):
    # All mixed images use SlotArena. ThinLTO can otherwise make its library's
    # policy inventory depend on unrelated code linked by a particular image.
    prefix = "sdk/crates/cdk-rsx-collections-minima/src/"
    expected = None
    for name in images:
        path = results / name / f"{name}.policies.json"
        rows = json.loads(path.read_bytes())["entries"]
        policies = {r["scope"]: r["raw"] for r in rows if r["scope"].startswith(prefix)}
        if not any(scope.startswith(prefix + "slot_arena.rs:") for scope in policies):
            raise ValueError(f"{path}: missing Minima SlotArena policy")
        if expected is not None and policies != expected:
            raise ValueError(f"{path}: mixed Ashroot images disagree on Minima collection policies")
        expected = policies


def rehearse_cli(output, version, pocket_ic, env):
    install = output / "installed"
    archives = output / "package-target/package"
    # Start with a separate Rustup home so the CLI installation exercises stable
    # alone. The installed CLI brings in the pinned app compiler on first use.
    install_env = dict(env, RUSTUP_HOME=str(output / "cli-rustup"), RUSTUP_TOOLCHAIN="stable",
                       CARGO_TARGET_DIR=str(output / "cli-target"), PATH=os.environ["PATH"])
    install_env.pop("RUSTC_BOOTSTRAP", None)
    run("rustup", "toolchain", "install", "stable", "--profile", "minimal", "--no-self-update",
        cwd=output, env=install_env)
    rustc = Path(run("rustup", "which", "--toolchain", "stable", "rustc",
                     cwd=output, env=install_env, capture=True).strip())
    cargo = rustc.with_name("cargo")
    install_env.update(RUSTC=str(rustc), RUSTDOC=str(rustc.with_name("rustdoc")),
                       PATH=str(cargo.parent) + os.pathsep + install_env["PATH"])
    compiler = run(rustc, "--version", cwd=output, env=install_env, capture=True).strip()
    run(cargo, "install", "--locked", "--offline", "--root", install,
        "--version", f"={version}", "cdk-rsx-cli", cwd=output, env=install_env)
    executable = install / "bin/cdk-rsx"
    # Keep compiler/linker and Node entry points available to the product
    # commands. Python is only the outer test driver.
    host_bin = output / "host-bin"
    host_bin.mkdir()
    commands = ("rustup", "node", "npm", "git", "cc", "c++", "clang", "clang++", "ld", "as", "ar",
                "ranlib", "xcrun", "xcode-select", "dsymutil", "install_name_tool", "strip",
                "env", "sh", "bash", "uname", "basename", "dirname", "readlink", "sed", "grep",
                "cut", "tr", "awk", "sort", "head", "tail", "cat", "mkdir", "rm")
    for name in commands:
        if path := shutil.which(name, path=install_env["PATH"]):
            (host_bin / name).symlink_to(path)
    app_env = dict(install_env, PATH=os.pathsep.join(map(str, (install / "bin", host_bin))),
                   CARGO_TARGET_DIR=str(output / "app-target"),
                   POCKET_IC_BIN=str(pocket_ic), npm_config_cache=str(output / "npm-cache"))
    for setting in ("RUSTUP_TOOLCHAIN", "RUSTC", "RUSTDOC", "CARGO_BUILD_TARGET"):
        app_env.pop(setting, None)
    assert shutil.which("python3", path=app_env["PATH"]) is None
    def checked_report(path):
        data = json.loads(path.read_text())
        ticks = data["ticks"]
        if not (data["status"] == "PASS" and ticks["submitted"] > 0
                and ticks["completed"] == ticks["asynchronous"] <= ticks["submitted"]):
            raise ValueError(f"incomplete local PocketIC run: {path}")
        return data

    examples = {}
    guide = None
    for example in CLI_EXAMPLES:
        quickstart = example == "quickstart"
        demo = output / ("counter-app" if quickstart else f"{example}-demo")
        results = output / f"{example}-results"
        results.mkdir()
        selector = () if quickstart else ("--example", example)
        run(executable, "new", demo, *selector, "--agent", "codex", cwd=output, env=app_env)
        check_starter_guidance(executable, demo, output / "vendor", version, example, app_env)
        run("npm", "ci", "--ignore-scripts", "--prefix", "test", cwd=demo, env=app_env)
        if quickstart:
            run(executable, "lock", "--offline", cwd=demo, env=app_env)
            lock = demo / "Cargo.lock"
            original_lock = lock.read_bytes()
            cargo_manifest = demo / "Cargo.toml"
            cargo_manifest.write_text(cargo_manifest.read_text() + f'cdk-rsx-wire = "={version}"\n')
            stale = subprocess.run([executable, "build", "--offline", "--locked"], cwd=demo, env=app_env,
                                   capture_output=True, text=True)
            if stale.returncode == 0 or "cdk-rsx lock" not in stale.stderr or lock.read_bytes() != original_lock:
                raise ValueError(f"CLI failed to diagnose the stale lockfile: {stale.stderr}")
            run(executable, "lock", "--offline", cwd=demo, env=app_env)
            if lock.read_bytes() == original_lock:
                raise ValueError("CLI did not update the stale lockfile")
            guide = run(executable, "docs", "cdk-rsx-store", "docs/authoring.md", cwd=demo,
                        env=app_env, capture=True).strip()
            if not Path(guide).is_relative_to(output / "vendor"):
                raise ValueError(f"CLI found a Store guide outside the resolved Cargo package: {guide}")
            run(executable, "skills", "install", "cdk-rsx-profile", "--agent", "claude", cwd=demo, env=app_env)
            if not (demo / ".claude/skills/cdk-rsx-profile/SKILL.md").is_file():
                raise ValueError("CLI did not install the individual profiling skill")
        companion = {"ashroot": "examples/leaderboard.rs", "rechain": "docs/verify-history.mjs"}.get(example)
        if companion:
            package = f"cdk-rsx-{example}"
            located = run(executable, "docs", package, companion, cwd=demo, env=app_env, capture=True).strip()
            expected = output / "vendor" / f"{package}-{version}" / companion
            if Path(located) != expected.resolve(strict=True):
                raise ValueError(f"unexpected {example} companion file: {located}")
        if example == "takt":
            patch = run(executable, "docs", "cdk-rsx-takt", "docs/timed-wait.patch",
                        cwd=demo, env=app_env, capture=True).strip()
            run("git", "apply", "--check", "-p1", patch, cwd=demo, env=app_env)
            run(executable, "takt", "check", "src/workflows/permit/permit.takt.json", cwd=demo, env=app_env)
            run(executable, "takt", "check-project", cwd=demo, env=app_env)
        images = [("v1", "mixed"), ("v2", "mixed,v2"), ("v3", "mixed,v3"),
                  ("bad", "mixed,v2-unique-age")] if example == "ashroot" else [("v1", None)]
        manifests = {}
        for name, features in images:
            flags = ("--features", features) if features else ()
            run(executable, "build", "--offline", "--locked", "--compatibility-package-archives", archives,
                "--name", name, "--out-dir", results / name, *flags, cwd=demo, env=app_env)
            manifests[name] = results / name / f"{name}.manifest.json"
        if example == "ashroot":
            check_mixed_minima_policies(results, manifests)
        rehearsal_env = app_env
        if quickstart and os.name == "posix":
            # Both CLI paths must work with a caller TMPDIR deeper than a
            # Unix socket allows. PocketIC needs its own short state root.
            deep_temp = results / ("long-temp-" + "x" * 100)
            deep_temp.mkdir()
            rehearsal_env = dict(app_env, TMPDIR=str(deep_temp))
        if quickstart:
            run(executable, "verify", manifests["v1"], cwd=demo, env=app_env)
            fresh = results / "fresh.json"
            run(executable, "test", "--artifact", manifests["v1"], "--scenario", "test/rehearse.mjs",
                "--output", fresh, cwd=demo, env=rehearsal_env)
            fresh_result = checked_report(fresh)
            if (not fresh_result["assertionsPassed"]
                    or fresh_result["installedWasmSha256"] != digest(results / "v1/v1.wasm")):
                raise ValueError(f"Quickstart fresh-install report did not verify the installed test: {fresh}")
        rehearse = (executable, "upgrade", "rehearse", "--baseline", manifests["v1"],
                    "--scenario", "test/rehearse.mjs")
        report = results / "keep.json"
        # The second Quickstart hop must retain the first hop's fresh write.
        targets = {"quickstart": ("v1", "v1"), "ashroot": ("v2", "v3")}.get(example, ("v1",))
        run(*rehearse, *[arg for name in targets for arg in ("--candidate", manifests[name])],
            "--output", report, cwd=demo, env=rehearsal_env)
        examples[example] = {"keep": checked_report(report)}
        if quickstart:
            examples[example]["fresh"] = fresh_result
        if example == "ashroot":
            report = results / "rollback.json"
            run(*rehearse, "--candidate", manifests["bad"], "--expect-rejection", "Unique { index: 3 }",
                "--output", report, cwd=demo, env=app_env)
            examples[example]["rollback"] = checked_report(report)
    write_json(output / "result.json", {"status": "PASS", "cli": str(executable), "cli_compiler": compiler,
                                      "guide": guide, "examples": examples})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path, help="new directory outside the checkout")
    parser.add_argument("--pocket-ic", type=Path, help="compatible local PocketIC executable")
    parser.add_argument("--proof-pocket-ic", type=Path, metavar="BINARY",
                        help="also replay both downstream Chat policies on local PocketIC")
    parser.add_argument("--all-packages", action="store_true", help="verify every SDK workspace crate archive")
    parser.add_argument("--previous-public-packages", type=Path, metavar="JSON",
                        help="reuse exact crates.io archives for unchanged packages from the previous public release")
    parser.add_argument("--release-tag", metavar="TAG",
                        help="require the manifest repository to advertise TAG at the checked-out commit")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--downstream-proofs", type=Path, metavar="TLC_JAR",
                       help="install the CLI and check a separate Chat app against the staged registry")
    modes.add_argument("--cli", action="store_true", help="install the staged Rust CLI and rehearse its examples")
    modes.add_argument("--mixed-ashroot", action="store_true", help="rehearse the mixed-engine Ashroot probe")
    modes.add_argument("--orchestration", action="store_true", help="package and build the Chat canister")
    modes.add_argument("--bundle-only", action="store_true", help="export matching tools and runnable examples")
    modes.add_argument("--stage-consumers", type=Path, action="append", metavar="APP",
                       help="stage archives and normalize an external app manifest; repeat for a shared archive set")
    args = parser.parse_args()
    if args.proof_pocket_ic and not args.downstream_proofs:
        parser.error("--proof-pocket-ic requires --downstream-proofs")
    if args.previous_public_packages and not args.all_packages:
        parser.error("--previous-public-packages requires --all-packages")
    if args.bundle_only:
        if args.all_packages:
            parser.error("--bundle-only cannot verify crate archives")
        with export_tools(args.output.resolve(), release_tag=args.release_tag) as (_, _, archive, _, _):
            print(archive)
    else:
        if args.pocket_ic is None and (args.mixed_ashroot or args.cli or not (
            args.orchestration or args.stage_consumers or args.all_packages or args.downstream_proofs
        )):
            parser.error("--pocket-ic is required for installed rehearsals")
        pocket_ic = args.pocket_ic.resolve(strict=True) if args.pocket_ic else None
        consumers = [path.resolve(strict=True) for path in args.stage_consumers or ()]
        rehearse(args.output.resolve(), pocket_ic, args.mixed_ashroot, args.orchestration, consumers,
                 args.all_packages, release_tag=args.release_tag, cli=args.cli,
                 downstream_proofs=args.downstream_proofs.resolve(strict=True) if args.downstream_proofs else None,
                 proof_pocket_ic=args.proof_pocket_ic.resolve(strict=True) if args.proof_pocket_ic else None,
                 previous_public_packages=(args.previous_public_packages.resolve(strict=True)
                                           if args.previous_public_packages else None))


if __name__ == "__main__":
    main()
