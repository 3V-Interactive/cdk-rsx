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


ROOT = Path(__file__).resolve().parents[2]
QUICKSTART = ROOT / "tests/canisters/quickstart"
ASHROOT = ROOT / "tests/canisters/ashroot-probe"
CHAT = ROOT / "tests/canisters/rrt-chat"
QUICKSTART_EXAMPLE = Path("examples/quickstart")
QUICKSTART_HOST = Path("tools/pocketic-quickstart")
HOST_FILES = ("package.json", "package-lock.json", "packaged-quickstart.mjs",
              "session.mjs", "strict-tick.mjs", "verify-build.mjs")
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


def archive_tools(output, archive_directory):
    paths = set(run("git", "ls-files", "-z", "--cached", "--others", "--exclude-standard",
                    "--", "cdk-rsx/", cwd=ROOT, capture=True).split("\0"))
    sources = {}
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
        sources[name.as_posix()] = digest(target)
    commit = run("git", "rev-parse", "HEAD", cwd=ROOT, capture=True).strip()
    manifest = tomllib.loads((output / "Cargo.toml").read_text())
    release = manifest["workspace"]["package"]
    version = release["version"]
    example = output / QUICKSTART_EXAMPLE
    create_app(example, release, QUICKSTART, "packaged-quickstart")
    shutil.copy2(output / "rust-toolchain.toml", example)
    host = output / QUICKSTART_HOST
    host.mkdir()
    for name in HOST_FILES:
        shutil.copy2(ROOT / "tests/pocketic" / name, host)
    # The shared host runner reads its executable pin at the same relative path
    # in the checkout and archive.
    pin_path = Path("benches/ci/config.json")
    pin = json.loads((ROOT / pin_path).read_text())
    archive_pin = output / pin_path
    archive_pin.parent.mkdir(parents=True)
    write_json(archive_pin, {key: pin[key] for key in ("pocketIcSha256", "pocketIcUrl")})
    sources[pin_path.as_posix()] = digest(archive_pin)
    for directory in (example, host):
        for path in sorted(directory.rglob("*")):
            if path.is_file():
                sources[path.relative_to(output).as_posix()] = digest(path)
    write_json(output / "SDK-SOURCE.json", {"commit": commit, "version": version, "files": sources})
    archive = archive_directory / f"cdk-rsx-tools-{version}.tar.gz"
    with archive.open("xb") as file, gzip.GzipFile(fileobj=file, mode="wb", mtime=0, filename="") as stream:
        with tarfile.open(fileobj=stream, mode="w") as bundle:
            bundle.add(output, arcname=f"cdk-rsx-{version}", filter=archive_entry)
    return archive, release


def create_app(output, release, fixture_directory, name, extra_features=None):
    fixture = tomllib.loads((fixture_directory / "Cargo.toml").read_text())
    workspace = tomllib.loads((ROOT / "tests/Cargo.toml").read_text())["workspace"]["dependencies"]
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
                inherited = workspace[dependency]
                inherited = {"version": inherited} if isinstance(inherited, str) else inherited
                registry = inherited | registry
            if dependency.startswith("cdk-rsx"):
                registry.pop("path", None)
                registry["version"] = f'={release["version"]}'
                requested.add(dependency)
            if "path" in registry or "version" not in registry:
                raise ValueError(f"{name}: {dependency} cannot be resolved from the registry")
            declaration = ", ".join(f"{key} = {json.dumps(value)}" for key, value in registry.items())
            lines.append(f"{dependency} = {{ {declaration} }}\n")
        dependencies[section] = "".join(lines)
    features = fixture.get("features", {}) | (extra_features or {})
    feature_declarations = "".join(f"{key} = {json.dumps(value)}\n" for key, value in features.items())
    (output / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.1.0"\n'
        f'edition = "{release["edition"]}"\nrust-version = "{release["rust-version"]}"\n'
        'publish = false\n\n[workspace]\n\n[lib]\ncrate-type = ["cdylib", "rlib"]\n'
        + ("\n[features]\n" + feature_declarations if features else "")
        + "".join(f"\n[{section}]\n{entries}" for section, entries in dependencies.items())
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


def registry_inputs(cargo, output, requirements, env):
    if not requirements:
        return None
    project = output / "registry-inputs"
    project.mkdir()
    (project / "lib.rs").touch()
    manifest = project / "Cargo.toml"
    manifest.write_text(
        '[package]\nname = "rsx-rehearsal-registry-inputs"\nversion = "0.1.0"\n'
        'edition = "2024"\npublish = false\n\n[lib]\npath = "lib.rs"\n\n[dependencies]\n'
        + "".join(f"{name} = {json.dumps(req)}\n" for name, req in sorted(requirements.items()))
    )
    run(cargo, "generate-lockfile", cwd=project, env=env)
    run(cargo, "fetch", "--locked", cwd=project, env=env)
    return manifest


def stage_archives(packages, archives, vendor):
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
            bundle.extractall(vendor)
        files = {path.relative_to(extracted).as_posix(): digest(path)
                 for path in extracted.rglob("*") if path.is_file()}
        write_json(extracted / ".cargo-checksum.json", {"files": files, "package": checksum})
        checksums[name, version] = checksum
    return checksums


def check_consumer(metadata, lock, checksums, vendor):
    selected = set()
    locked = {(p["name"], p["version"]): p for p in lock["package"]}
    for package in metadata["packages"]:
        key = package["name"], package["version"]
        if not key[0].startswith("cdk-rsx"):
            continue
        if (package["source"] != CRATES_IO or key not in checksums
                or not Path(package["manifest_path"]).is_relative_to(vendor)
                or locked[key].get("checksum") != checksums[key]):
            raise ValueError(f"consumer did not select the packaged source of {key}")
        if key in selected:
            raise ValueError(f"duplicate SDK package {key}")
        selected.add(key)
    if selected != checksums.keys():
        raise ValueError(f"packaged dependencies and selected closure differ: {checksums.keys() - selected}")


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
        archive, release = archive_tools(Path(snapshot) / "sdk-tools", output)
    return archive, release


def rehearse(output, pocket_ic, mixed_ashroot=False, orchestration=False):
    archive, release = export_tools(output)
    app, vendor = (output / name for name in ("consumer", "vendor"))
    with tarfile.open(archive, "r:gz") as bundle:
        bundle.extractall(output)
    sdk = output / f'cdk-rsx-{release["version"]}'
    if mixed_ashroot:
        requested = create_app(app, release, ASHROOT, "ashroot-probe-canister")
        artifact_name, features = "ashroot", ["--features", "mixed"]
    elif orchestration:
        requested = create_app(app, release, CHAT, "rrt-chat-canister",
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
    packages, registry = publish_set(metadata, requested, patches)
    sync_manifest = registry_inputs(cargo, output, registry, env)
    run(cargo, "package", "--locked", "--offline", "--target", host,
        *[arg for entry in packages for arg in ("-p", entry["name"])], cwd=sdk, env=env)
    sync = ["--sync", sync_manifest] if sync_manifest else []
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
    checksums = stage_archives(packages, output / "package-target/package", vendor)
    consumer_home = output / "consumer-home"
    consumer_home.mkdir()
    (consumer_home / "config.toml").write_text(
        '[source.crates-io]\nreplace-with = "release-archives"\n\n[source.release-archives]\n'
        f'directory = {json.dumps(str(vendor))}\n'
    )
    (app / "rust-toolchain.toml").write_bytes((sdk / "rust-toolchain.toml").read_bytes())
    env.update(CARGO_HOME=str(consumer_home), CARGO_TARGET_DIR=str(output / "consumer-target"))
    run(cargo, "generate-lockfile", "--offline", cwd=app, env=env)
    locked = tomllib.loads((app / "Cargo.lock").read_text())
    # Check the archive closure with the optional codec selected. Build Chat
    # with IC Wire because the codec feature selects a different transport.
    closure_features = ["--features", "release-tripwire"] if orchestration else features
    metadata = json.loads(run(cargo, "metadata", "--format-version", "1", "--offline", "--locked",
                              *closure_features, cwd=app, env=env, capture=True))
    check_consumer(metadata, locked, checksums, vendor)
    write_json(output / "release-inputs.json", {
        "bundle": {"file": archive.name, "sha256": digest(archive)},
        "consumer_lock_sha256": digest(app / "Cargo.lock"),
        "consumer_authoring": smoke_authoring(app, sdk, metadata, release["version"]),
        "sdk_packages": [{"name": name, "version": version, "sha256": checksum}
                         for (name, version), checksum in sorted(checksums.items())],
    })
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
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--mixed-ashroot", action="store_true", help="rehearse the mixed-engine Ashroot probe")
    modes.add_argument("--orchestration", action="store_true", help="package and build the Chat canister")
    modes.add_argument("--bundle-only", action="store_true", help="export matching tools and Quickstart")
    args = parser.parse_args()
    if args.bundle_only:
        archive, _ = export_tools(args.output.resolve())
        print(archive)
    else:
        if not args.orchestration and args.pocket_ic is None:
            parser.error("--pocket-ic is required for installed rehearsals")
        pocket_ic = args.pocket_ic.resolve(strict=True) if args.pocket_ic else None
        rehearse(args.output.resolve(), pocket_ic, args.mixed_ashroot, args.orchestration)


if __name__ == "__main__":
    main()
