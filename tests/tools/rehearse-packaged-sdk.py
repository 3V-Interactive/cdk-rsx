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
    write_json(output / "SDK-SOURCE.json", {"commit": commit, "version": version, "files": sources})
    archive = archive_directory / f"cdk-rsx-tools-{version}.tar.gz"
    with archive.open("xb") as file, gzip.GzipFile(fileobj=file, mtime=0, filename="") as stream:
        with tarfile.open(fileobj=stream, mode="w") as bundle:
            bundle.add(output, arcname=f"cdk-rsx-{version}", filter=archive_entry)
    return archive, release


def create_app(output, release, fixture_directory, name):
    fixture = tomllib.loads((fixture_directory / "Cargo.toml").read_text())
    shutil.copytree(fixture_directory / "src", output / "src")
    dependencies = []
    for dependency, options in sorted(fixture["dependencies"].items()):
        registry = {"version": f'={release["version"]}'}
        registry.update({key: value for key, value in options.items() if key != "path"})
        declaration = ", ".join(f"{key} = {json.dumps(value)}" for key, value in registry.items())
        dependencies.append(f"{dependency} = {{ {declaration} }}\n")
    features = fixture.get("features", {})
    feature_declarations = "".join(f"{key} = {json.dumps(value)}\n" for key, value in features.items())
    (output / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.1.0"\n'
        f'edition = "{release["edition"]}"\nrust-version = "{release["rust-version"]}"\n'
        'publish = false\n\n[lib]\ncrate-type = ["cdylib", "rlib"]\n'
        + ("\n[features]\n" + feature_declarations if features else "")
        + "\n[dependencies]\n" + "".join(dependencies)
    )
    return sorted(fixture["dependencies"])


def publish_set(metadata, requested):
    packages = {entry["name"]: entry for entry in metadata["packages"]}
    included = set()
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
            if dependency["kind"] == "dev" or dependency.get("path") is None:
                continue
            child = dependency["name"]
            if child not in packages or dependency["req"] != f"={packages[child]['version']}":
                raise ValueError(f"{name}: unpinned or unbundled release dependency {child}")
            pending.append(child)
    return [packages[name] for name in sorted(included)]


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


def rehearse(output, pocket_ic, mixed_ashroot=False):
    if output.is_relative_to(ROOT):
        raise ValueError("use a fresh output directory outside the harness checkout")
    output.mkdir()
    app, vendor = (output / name for name in ("consumer", "vendor"))
    with tempfile.TemporaryDirectory(dir=output) as snapshot:
        archive, release = archive_tools(Path(snapshot) / "sdk-tools", output)
        with tarfile.open(archive, "r:gz") as bundle:
            bundle.extractall(output)
    sdk = output / f'cdk-rsx-{release["version"]}'
    if mixed_ashroot:
        requested = create_app(app, release, ASHROOT, "ashroot-probe-canister")
        artifact_name, features = "ashroot", ["--features", "mixed"]
    else:
        requested = create_app(app, release, QUICKSTART, "packaged-quickstart")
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
    packages = publish_set(metadata, requested)
    run(cargo, "package", "--locked", "--offline", "--target", host,
        *[arg for entry in packages for arg in ("-p", entry["name"])], cwd=sdk, env=env)
    run(cargo, "vendor", "--locked", "--offline", "--versioned-dirs", vendor, cwd=sdk, env=env)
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
    metadata = json.loads(run(cargo, "metadata", "--format-version", "1", "--offline", "--locked",
                              *features, cwd=app, env=env, capture=True))
    check_consumer(metadata, locked, checksums, vendor)
    write_json(output / "release-inputs.json", {
        "bundle": {"file": archive.name, "sha256": digest(archive)},
        "consumer_lock_sha256": digest(app / "Cargo.lock"),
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
    else:
        run("node", ROOT / "tests/pocketic/packaged-quickstart.mjs", f"--packaged={artifact / artifact_name}",
            f"--pocket-ic={pocket_ic}", f"--result={output / 'result.json'}", cwd=ROOT)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path, help="new directory outside the checkout")
    parser.add_argument("--pocket-ic", required=True, type=Path, help="qualified local PocketIC binary")
    parser.add_argument("--mixed-ashroot", action="store_true", help="rehearse the mixed-engine Ashroot probe")
    args = parser.parse_args()
    rehearse(args.output.resolve(), args.pocket_ic.resolve(strict=True), args.mixed_ashroot)


if __name__ == "__main__":
    main()
