#!/usr/bin/env python3
"""Package an SDK dependency set and run its canister outside the repository."""

import argparse
import gzip
from hashlib import sha256
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib

import release_docs


ROOT = Path(__file__).resolve().parents[2]
QUICKSTART = ROOT / release_docs.QUICKSTART
ASHROOT = ROOT / "tests/canisters/ashroot-probe"
CHAT = ROOT / "tests/canisters/rrt-chat"
QUICKSTART_EXAMPLE = release_docs.QUICKSTART_RELEASE
QUICKSTART_HOST = release_docs.POCKETIC_RELEASE
HOST_FILES = ("package.json", "package-lock.json", "packaged-quickstart.mjs",
              "session.mjs", "strict-tick.mjs", "verify-build.mjs",
              "hylix-quickstart/run.mjs", "rrt-chat/run.mjs")
CREATION_SKILL = Path("skills/cdk-rsx-app-create")
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"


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


def archive_tools(output, archive_directory):
    paths = set(run("git", "ls-files", "-z", "--cached", "--others", "--exclude-standard",
                    "--", "cdk-rsx/", cwd=ROOT, capture=True).split("\0"))
    for path in sorted(paths - {""}):
        source = ROOT / path
        if not source.exists():
            continue
        if source.is_symlink() or not source.is_file():
            raise ValueError(f"SDK bundle source is not a regular file: {path}")
        name = source.relative_to(ROOT / "cdk-rsx")
        target = output / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target)
    commit = run("git", "rev-parse", "HEAD", cwd=ROOT, capture=True).strip()
    workspace = tomllib.loads((output / "Cargo.toml").read_text())["workspace"]
    release = workspace["package"]
    versions = release_versions(output, workspace)
    version = release["version"]
    for source, destination in release_docs.EXAMPLES.items():
        fixture = ROOT / source
        name = tomllib.loads((fixture / "Cargo.toml").read_text())["package"]["name"]
        if fixture == QUICKSTART:
            name = "packaged-quickstart"
        example = output / destination
        create_app(example, release, versions, fixture, name)
        shutil.copy2(output / "rust-toolchain.toml", example)
    host = output / QUICKSTART_HOST
    for name in HOST_FILES:
        destination = host / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / release_docs.POCKETIC_HOST / name, destination)
    # The shared host runner reads its executable pin at the same relative path
    # in the checkout and archive.
    pin_path = Path("benches/ci/config.json")
    pin = json.loads((ROOT / pin_path).read_text())
    archive_pin = output / pin_path
    archive_pin.parent.mkdir(parents=True)
    write_json(archive_pin, {key: pin[key] for key in ("pocketIcSha256", "pocketIcUrl")})
    release_docs.project(ROOT, output, release["repository"], commit, workspace["members"])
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


def create_app(output, release, versions, fixture_directory, name, extra_features=None):
    fixture = tomllib.loads((fixture_directory / "Cargo.toml").read_text())
    workspace = fixture.get("workspace")
    if workspace is None:
        workspace = tomllib.loads((ROOT / "tests/Cargo.toml").read_text())["workspace"]
    shutil.copytree(fixture_directory / "src", output / "src")
    build_script = fixture_directory / "build.rs"
    if build_script.is_file():
        shutil.copy2(build_script, output)
    dependencies = {}
    requested = set()
    for section in ("dependencies", "build-dependencies"):
        entries = fixture.get(section, {})
        if not entries:
            continue
        lines = []
        for dependency, options in sorted(entries.items()):
            registry = {"version": options} if isinstance(options, str) else dict(options)
            if registry.pop("workspace", False):
                inherited = workspace["dependencies"][dependency]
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
            lines.append(f"{dependency} = {{ {declaration} }}\n")
        dependencies[section] = "".join(lines)
    features = fixture.get("features", {}) | (extra_features or {})
    feature_declarations = "".join(f"{key} = {json.dumps(value)}\n" for key, value in features.items())
    profile = fixture.get("profile", {}).get("release", {})
    release_profile = "".join(f"{key} = {json.dumps(value)}\n" for key, value in profile.items())
    (output / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.1.0"\n'
        f'edition = "{release["edition"]}"\nrust-version = "{release["rust-version"]}"\n'
        'publish = false\n\n[workspace]\n\n[lib]\ncrate-type = ["cdylib", "rlib"]\n'
        + ("\n[features]\n" + feature_declarations if features else "")
        + "".join(f"\n[{section}]\n{entries}" for section, entries in dependencies.items())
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


def stage_archives(packages, archives, vendor, sdk):
    checksums = {}
    for package in packages:
        name, version = package["name"], package["version"]
        basename = f"{name}-{version}"
        archive = archives / f"{basename}.crate"
        extracted = vendor / basename
        if extracted.exists():
            raise ValueError(f"registry replacement already contains {basename}")
        checksum = digest(archive)
        with tarfile.open(archive, "r:gz") as bundle:
            for member in bundle.getmembers():
                path = Path(member.name)
                if (path.parts[:1] != (basename,) or ".." in path.parts
                        or not (member.isdir() or member.isfile())):
                    raise ValueError(f"unexpected path in {archive}: {member.name}")
            bundle.extractall(vendor, filter="data")
        package_source = Path(package["manifest_path"]).parent
        files = {path.relative_to(extracted).as_posix(): digest(path)
                 for path in extracted.rglob("*") if path.is_file()}
        # Vendored upstream documentation is kept at its original source and
        # may link to files in the upstream workspace.
        if "vendor" in package_source.relative_to(sdk).parts:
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
    bundled = sdk / "crates/cdk-rsx" / CREATION_SKILL
    packaged = roots["cdk-rsx"] / CREATION_SKILL
    installed = app / ".agents" / CREATION_SKILL
    shutil.copytree(bundled, installed)
    skill = "SKILL.md"
    if (installed / skill).read_bytes() != (packaged / skill).read_bytes():
        raise ValueError("installed creation skill differs from the resolved facade package")
    consumer = roots["cdk-rsx"] / "docs/consumer.md"
    guide = roots["cdk-rsx-store"] / "docs/authoring.md"
    if "Bind services once, borrow access per call" not in guide.read_text():
        raise ValueError("resolved Store package is missing its authoring guide")
    return {
        "installed_skill": str(installed.relative_to(app) / skill),
        "skill_sha256": digest(installed / skill),
        "resolved_consumer_guide": str(consumer),
        "resolved_consumer_guide_sha256": digest(consumer),
        "resolved_store_authoring": str(guide),
        "resolved_store_authoring_sha256": digest(guide),
    }


def export_tools(output):
    if output.is_relative_to(ROOT):
        raise ValueError("use a fresh output directory outside the harness checkout")
    output.mkdir()
    with tempfile.TemporaryDirectory(dir=output) as snapshot:
        return archive_tools(Path(snapshot) / "sdk-tools", output)


def rehearse(output, pocket_ic, mixed_ashroot=False, orchestration=False, stage_consumers=(), all_packages=False):
    archive, release, versions = export_tools(output)
    app, vendor = (output / name for name in ("consumer", "vendor"))
    with tarfile.open(archive, "r:gz") as bundle:
        bundle.extractall(output, filter="data")
    sdk = output / f'cdk-rsx-{release["version"]}'
    consumers = []
    if stage_consumers:
        requested = set()
        for source in stage_consumers:
            name = tomllib.loads((source / "Cargo.toml").read_text())["package"]["name"]
            consumer = output / "consumers" / name
            requested.update(create_app(consumer, release, versions, source, name))
            consumers.append(consumer)
    elif mixed_ashroot:
        requested = create_app(app, release, versions, ASHROOT, "ashroot-probe-canister")
        artifact_name, features = "ashroot", ["--features", "mixed"]
    elif orchestration:
        requested = create_app(app, release, versions, CHAT, "rrt-chat-canister",
                               {"release-tripwire": ["cdk-rsx-reactor/tripwire"]})
        artifact_name, features = "rrt-chat", []
    else:
        shutil.copytree(sdk / QUICKSTART_EXAMPLE, app)
        requested = sorted(tomllib.loads((app / "Cargo.toml").read_text())["dependencies"])
        artifact_name, features = "quickstart", []
    toolchain = tomllib.loads((sdk / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    env = dict(os.environ, RUSTUP_HOME=str(sdk / ".rustup"), RUSTUP_TOOLCHAIN=toolchain,
               CARGO_HOME=str(output / "package-home"), CARGO_TARGET_DIR=str(output / "package-target"),
               TMPDIR=str(output / "temp"))
    (output / "temp").mkdir()
    env.pop("CARGO_ENCODED_RUSTFLAGS", None)
    env.pop("RUSTFLAGS", None)
    env.pop("RUSTC_WRAPPER", None)
    env.pop("RUSTC_WORKSPACE_WRAPPER", None)
    env.setdefault("CARGO_BUILD_JOBS", "4")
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
    sync_manifests = [registry_inputs(cargo, output / "registry-inputs/sdk",
                                      {"dependencies": registry}, env)]
    for consumer in consumers:
        manifest = tomllib.loads((consumer / "Cargo.toml").read_text())
        requirements = {section: {name: options for name, options in manifest.get(section, {}).items()
                                  if options.get("package", name) not in versions}
                        for section in ("dependencies", "build-dependencies")}
        sync_manifests.append(registry_inputs(cargo, output / "registry-inputs/consumers" / consumer.name,
                                              requirements, env))
    run(cargo, "package", "--locked", "--offline", "--target", host,
        *[arg for entry in packages for arg in ("-p", entry["name"])], cwd=sdk, env=env)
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
    checksums = stage_archives(packages, output / "package-target/package", vendor, sdk)
    consumer_home = output / "consumer-home"
    consumer_home.mkdir()
    (consumer_home / "config.toml").write_text(
        '[source.crates-io]\nreplace-with = "release-archives"\n\n[source.release-archives]\n'
        f'directory = {json.dumps(str(vendor))}\n'
    )
    digest_groups = {
        "bundle": {"file": archive.name, "sha256": digest(archive)},
        "sdk_packages": [{"name": name, "version": version, "sha256": checksum}
                         for (name, version), checksum in sorted(checksums.items())],
    }
    env.update(CARGO_HOME=str(consumer_home), CARGO_TARGET_DIR=str(output / "consumer-target"))
    if stage_consumers:
        digest_groups["consumers"] = {}
        for consumer in consumers:
            shutil.copy2(sdk / "rust-toolchain.toml", consumer)
            run(cargo, "generate-lockfile", "--offline", cwd=consumer, env=env)
            locked = tomllib.loads((consumer / "Cargo.lock").read_text())
            metadata = json.loads(run(cargo, "metadata", "--format-version", "1", "--offline", "--locked",
                                      "--all-features", cwd=consumer, env=env, capture=True))
            selected = check_consumer(metadata, locked, checksums, vendor, complete=False)
            digest_groups["consumers"][consumer.name] = {
                "lock_sha256": digest(consumer / "Cargo.lock"),
                "sdk_packages": [{"name": name, "version": version} for name, version in sorted(selected)],
                "authoring": smoke_authoring(consumer, sdk, metadata, release["version"]),
            }
        receipt = output / ".release-inputs.json"
        write_json(receipt, digest_groups)
        receipt.replace(output / "release-inputs.json")
        return
    (app / "rust-toolchain.toml").write_bytes((sdk / "rust-toolchain.toml").read_bytes())
    run(cargo, "generate-lockfile", "--offline", cwd=app, env=env)
    locked = tomllib.loads((app / "Cargo.lock").read_text())
    # Check the archive closure with the optional codec selected. Build Chat
    # with IC Wire because the codec feature selects a different transport.
    closure_features = ["--features", "release-tripwire"] if orchestration else features
    metadata = json.loads(run(cargo, "metadata", "--format-version", "1", "--offline", "--locked",
                              *closure_features, cwd=app, env=env, capture=True))
    check_consumer(metadata, locked, checksums, vendor, complete=not all_packages)
    write_json(output / "release-inputs.json", {
        **digest_groups,
        "consumer_lock_sha256": digest(app / "Cargo.lock"),
        "consumer_authoring": smoke_authoring(app, sdk, metadata, release["version"]),
    })
    if all_packages and pocket_ic is None and not orchestration:
        return
    artifact = output / "artifacts"
    run(sys.executable, sdk / "tools/build-app.py", "--manifest-path", app / "Cargo.toml",
        "--name", artifact_name, "--out-dir", artifact, "--offline", "--locked", *features,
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path, help="new directory outside the checkout")
    parser.add_argument("--pocket-ic", type=Path, help="qualified local PocketIC binary")
    parser.add_argument("--all-packages", action="store_true", help="verify every SDK workspace crate archive")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--mixed-ashroot", action="store_true", help="rehearse the mixed-engine Ashroot probe")
    modes.add_argument("--orchestration", action="store_true", help="package and build the Chat canister")
    modes.add_argument("--bundle-only", action="store_true", help="export matching tools and Quickstart")
    modes.add_argument("--stage-consumers", type=Path, action="append", metavar="APP",
                       help="stage archives and normalize an external app manifest; repeat for a shared archive set")
    args = parser.parse_args()
    if args.bundle_only:
        if args.all_packages:
            parser.error("--bundle-only cannot verify crate archives")
        archive, _, _ = export_tools(args.output.resolve())
        print(archive)
    else:
        if args.pocket_ic is None and (args.mixed_ashroot or not (
            args.orchestration or args.stage_consumers or args.all_packages
        )):
            parser.error("--pocket-ic is required for installed rehearsals")
        pocket_ic = args.pocket_ic.resolve(strict=True) if args.pocket_ic else None
        consumers = [path.resolve(strict=True) for path in args.stage_consumers or ()]
        rehearse(args.output.resolve(), pocket_ic, args.mixed_ashroot, args.orchestration, consumers,
                 args.all_packages)


if __name__ == "__main__":
    main()
