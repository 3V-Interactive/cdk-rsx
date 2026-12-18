#!/usr/bin/env python3
"""Required populated KEEP rehearsal for a staged SDK release and its predecessors."""

import argparse
from hashlib import file_digest
import json
from pathlib import Path
import re
import shutil
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[2]
FORMAT = "cdk-rsx-release-upgrade-chain-v1"
BASELINE = "0.1.2"
LANES = ("quickstart", "ashroot", "takt", "rechain")
# The direct reducer edit in docs/migrating-0.1.5.md, applied to the frozen
# 0.1.2 notices starter. No memory, action or business logic changes.
NOTICE_MODULE = "src/notices/mod.rs"
NOTICE_BEFORE = "b046a6ddba2d2f32f0aab700653d783f1720cb971993ece01e5dd87501f2bcc6"
NOTICE_AFTER = "c5fa19b9d36ddfb5296d385d01baa055058c9ea2266568a485e86408d595cec8"
SEMVER = re.compile(r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)")
STEM = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.+-]*")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"duplicate JSON key {key!r}")
        result[key] = value
    return result


def read_json(path):
    return json.loads(path.read_bytes(), object_pairs_hook=unique)


def record(path):
    path = Path(path).resolve(strict=True)
    if not path.is_file():
        raise ValueError(f"not a regular input file: {path}")
    with path.open("rb") as stream:
        checksum = file_digest(stream, "sha256").hexdigest()
    return {"path": str(path), "sha256": checksum, "bytes": path.stat().st_size}


def pinned(base, row):
    actual = record(base / row["path"])
    require(actual["sha256"] == row["sha256"], f"input checksum changed: {actual['path']}")
    return actual


def version(value):
    require(isinstance(value, str) and SEMVER.fullmatch(value), f"invalid SDK release {value!r}")
    return tuple(map(int, value.split(".")))


def git(*args):
    return subprocess.check_output(["git", "-C", str(ROOT), *args], text=True).strip()


def release_history(current, tags):
    first, last = version(BASELINE), version(current)
    require(first < last, f"candidate must follow {BASELINE}")
    published = {tag[1:] for tag in tags if tag.startswith("v") and SEMVER.fullmatch(tag[1:])}
    require(BASELINE in published, f"fetch the original v{BASELINE} release tag")
    return sorted({v for v in published if first <= version(v) < last}, key=version) + [current]


def sdk_versions(commit):
    workspace = tomllib.loads(git("show", f"{commit}:cdk-rsx/Cargo.toml"))["workspace"]
    release_version = workspace["package"]["version"]
    roster = {}
    for member in workspace["members"]:
        package = tomllib.loads(git("show", f"{commit}:cdk-rsx/{member}/Cargo.toml"))["package"]
        name, pkg_version = package["name"], package["version"]
        require(name not in roster, f"{commit}: repeated SDK workspace package {name}")
        roster[name] = release_version if pkg_version == {"workspace": True} else pkg_version
    return release_version, roster


def read_release(base, row, commit):
    release = row["version"]
    receipt = pinned(base, row["inputs"])
    inputs = read_json(Path(receipt["path"]))
    require(inputs["source_commit"] == commit, f"{release}: archives do not belong to {commit}")
    expected_version, expected_roster = sdk_versions(commit)
    require(release == expected_version, f"{release}: SDK workspace version at {commit} is {expected_version}")
    packages = {}
    archives = (base / row["archives"]).resolve(strict=True)
    for entry in inputs["sdk_packages"]:
        name, pkg_version = entry["name"], entry["version"]
        require(STEM.fullmatch(name) and STEM.fullmatch(pkg_version), "invalid archive filename")
        require(name not in packages, f"{release}: duplicate release package {name}")
        crate = pinned(archives, {"path": f"{name}-{pkg_version}.crate", "sha256": entry["sha256"]})
        packages[name] = {"version": pkg_version, "archive": crate}
    require({name: row["version"] for name, row in packages.items()} == expected_roster,
            f"{release}: staged receipt must cover the exact committed SDK workspace package roster")
    for key in ("cdk-rsx", "cdk-rsx-cli", "cdk-rsx-store"):
        require(packages[key]["version"] == release, f"{release}: incorrect archive version for {key}")
    builders = [pinned(base, row) for row in row["builders"]]
    require(builders, f"{release}: no installed CLI")
    for tool in builders:
        reported = subprocess.check_output([tool["path"], "--version"], text=True).strip()
        require(reported == f"cdk-rsx-cli {release}", f"{tool['path']}: wrong CLI version: {reported}")
    tree = git("rev-parse", f"{commit}:cdk-rsx")
    return {"version": release, "source_commit": commit, "sdk_tree": tree, "inputs": receipt, "builders": builders,
            "packages": packages}


def verify_archive_history(archived):
    seen = {}
    for release in archived:
        for name, package in release["packages"].items():
            key = (name, package["version"])
            digest = package["archive"]["sha256"]
            original, expected = seen.setdefault(key, (release["version"], digest))
            require(digest == expected,
                    f"{release['version']}: {name} {package['version']} archive SHA-256 differs from {original}")


def read_image(base, release, spec, predecessor=None, *, lane=None, rejected=False, fresh=False):
    artifact = pinned(base, spec)
    manifest = read_json(Path(artifact["path"]))
    build = manifest["canonicalBuild"]
    compatibility = build["compatibility"]
    name = release["version"]
    require(compatibility["status"] == "approved" and "candidate" not in compatibility,
            f"{artifact['path']}: provisional aliases do not qualify a release")
    require(compatibility["tooling"]["inputs"]["cli_version"] == name,
            f"{artifact['path']}: was not built by release CLI {name}")
    tool = build["wasm_tool_sha256"]
    require(any(builder["sha256"] == tool for builder in release["builders"]),
            f"{artifact['path']}: CLI archive does not match the recorded builder")
    builders = [out for out in manifest["outputs"] if out["path"].endswith(".wasm-tool")]
    require(len(builders) == 1 and builders[0]["sha256"] == tool,
            f"{artifact['path']}: missing exact archived CLI")
    packages = release["packages"]
    selected = {}
    for package in compatibility["sdk_packages"]:
        pkg = package["name"]
        require(pkg in packages and pkg not in selected, f"{artifact['path']}: unexpected package {pkg}")
        expected = packages[pkg]
        require(package["version"] == expected["version"]
                and package["archive"]["sha256"] == expected["archive"]["sha256"],
                f"{artifact['path']}: {pkg} does not match the released archive set")
        selected[pkg] = package["version"]
    members = [(p["name"], p["version"]) for p in compatibility["context_inputs"]["packages"]
               if p["name"] in packages]
    require(len(members) == len(selected) and selected == dict(members) and selected.get("cdk-rsx") == name
            and selected.get("cdk-rsx-store") == name,
            f"{artifact['path']}: incomplete or wrong SDK archive closure")

    if predecessor is not None and not rejected:
        require(compatibility.get("upgrade_from") == predecessor["manifest"],
                f"{artifact['path']}: build is not bound to the exact previous image")
    if fresh:
        require("upgrade_from" not in compatibility and "local_registry" not in compatibility,
                f"{artifact['path']}: fresh predecessor must be a normal build, not an upgrade build")
    app_dir = Path(build["manifest_path"]).parent
    # These four frozen starter apps own their retained schema in src/. Their
    # Freeze all source differences except the reviewed reducer signature port.
    code = {}
    for source in manifest["sources"]:
        file = Path(source["path"])
        if file.is_relative_to(app_dir):
            relative = file.relative_to(app_dir)
            if relative.parts[0] == "src" or str(relative) == "build.rs":
                key = relative.as_posix()
                require(key not in code, f"{artifact['path']}: duplicate app source {key}")
                code[key] = source["sha256"]
    require(any(path.startswith("src/") for path in code), f"{artifact['path']}: missing frozen app source")
    app = (build["package"], build["target"], sorted(build["features"]))
    if predecessor is not None and not rejected:
        old_app, old_code = predecessor["app_source"]
        if (lane, predecessor["version"], name) == ("rechain", "0.1.4", "0.1.5"):
            require(old_code.get(NOTICE_MODULE) == NOTICE_BEFORE,
                    f"{artifact['path']}: expected the frozen Rechain notices reducer")
            old_code = {**old_code, NOTICE_MODULE: NOTICE_AFTER}
        require((app, code) == (old_app, old_code),
                f"{artifact['path']}: app code, layout profile or feature set differs from predecessor")
    return {"version": name, "manifest": artifact, "wasm_sha256": manifest["wasmSha256"],
            "app_source": (app, code)}


def fresh_predecessors(base, lane, archived, chain, config):
    successors = [release["version"] for release in archived[2:]]
    require(set(config) == set(successors),
            f"{lane}: a fresh predecessor pair is required for each later hop: {', '.join(successors)}")
    pairs = {}
    for i, successor in enumerate(successors, 2):
        pair = config[successor]
        old = read_image(base, archived[i - 1], pair["baseline"], fresh=True)
        require(old["manifest"] != chain[i - 1]["manifest"]
                and old["app_source"] == chain[i - 1]["app_source"],
                f"{lane}: fresh predecessor must use the same frozen app without inheriting the chain")
        new = read_image(base, archived[i], pair["candidate"], old, lane=lane)
        pairs[successor] = [old, new]
    return pairs


def stage_counts(check, prior_total):
    counts = json.loads(check, object_pairs_hook=unique)
    require(isinstance(counts, dict) and set(counts) == {"retained", "added", "total", "clients"},
            "upgrade scenario did not report retained, added, total and clients counts")
    require(all(type(value) is int and value > 0 for value in counts.values()),
            "upgrade scenario must prove populated state and new writes")
    require(counts["total"] == counts["retained"] + counts["added"] and counts["clients"] >= 2,
            "upgrade scenario did not check both clients and all old/new data")
    require(prior_total is None or prior_total == counts["retained"],
            "upgrade scenario did not preserve the previous step's newly written data")
    return counts


def checked_run(command, log, **kwargs):
    with log.open("x") as stream:
        try:
            subprocess.run(command, stdout=stream, stderr=subprocess.STDOUT, check=True, **kwargs)
        except subprocess.CalledProcessError as error:
            raise ValueError(f"{command[0]} failed with status {error.returncode}, see {log}") from error


def run_lane(cli, binary, work, name, scenario, images, *, expect=None):
    report_file = work / f"{name}.json"
    command = [cli["path"], "upgrade", "rehearse", "--pocket-ic", binary["path"],
               "--baseline", images[0]["manifest"]["path"], "--scenario", scenario["path"],
               "--output", str(report_file)]
    for image in images[1:]:
        command.extend(("--candidate", image["manifest"]["path"]))
    if expect is not None:
        command.extend(("--expect-rejection", expect))
    checked_run(command, work / f"{name}.log")
    report = read_json(report_file)
    require(report["status"] == "PASS" and report["baseline"] == images[0]["manifest"]
            and report["pocketIc"] == binary and report["scenario"] == scenario,
            f"{name}: lifecycle report does not match the qualified inputs")
    stages = report["stages"]
    require(len(stages) == len(images) - 1, f"{name}: omitted a release upgrade")
    counts, previous = [], images[0]
    for index, (stage, image) in enumerate(zip(stages, images[1:]), 1):
        require(stage["step"] == index and stage["candidate"] == image["manifest"]
                and stage["verified"] is True, f"{name}: unverified step {index}")
        flight = stage["preflight"]
        require(flight["baseline"]["wasm_sha256"] == previous["wasm_sha256"]
                and flight["candidate"]["wasm_sha256"] == image["wasm_sha256"],
                f"{name}: step {index} did not continue from the previous Wasm")
        if expect is None:
            require(flight["status"] == "compiler-policy-match", f"{name}: incompatible compiler at step {index}")
            counts.append(stage_counts(stage["check"], counts[-1]["total"] if counts else None))
        else:
            require(stage["stableUnchanged"] is True and expect in stage["rejection"]
                    and bool(stage["check"].strip()), f"{name}: rejection rollback assertions missed")
        previous = image
    return {"report": record(report_file), "counts": counts}


def rehearsal(spec_file, pocket_ic, output):
    spec_pin = record(spec_file)
    spec = read_json(spec_file)
    require(spec["format"] == FORMAT, "unrecognized release upgrade chain configuration")
    require(git("rev-parse", "--is-shallow-repository") == "false",
            "release gate needs a complete checkout with the published SDK tags")
    current = tomllib.loads((ROOT / "cdk-rsx/Cargo.toml").read_text())["workspace"]["package"]["version"]
    tags = git("tag", "--list", "v*").splitlines()
    releases = release_history(current, tags)
    require([row["version"] for row in spec["releases"]] == releases,
            f"release chain must cover all published releases through the candidate: {', '.join(releases)}")
    require(set(spec["lanes"]) == set(LANES), f"release chain must cover {', '.join(LANES)}")
    base = spec_file.parent
    head = git("rev-parse", "HEAD")
    if f"v{current}" in tags:
        require(git("rev-parse", f"refs/tags/v{current}^{{commit}}") == head,
                f"v{current} already identifies a different SDK release commit")
    archived = [read_release(base, row, head if row["version"] == current
                  else git("rev-parse", f"refs/tags/v{row['version']}^{{commit}}")) for row in spec["releases"]]
    verify_archive_history(archived)
    binary = record(pocket_ic)
    require(binary["sha256"] == read_json(ROOT / "benches/ci/config.json")["pocketIcSha256"],
            "PocketIC executable differs from the repository pin")
    all_images, fresh, negative, rollback_coverage = {}, {}, {}, set()
    for lane in LANES:
        config = spec["lanes"][lane]
        require(set(config["images"]) == set(releases), f"{lane}: exactly one image per release is required")
        images = all_images[lane] = []
        for release in archived:
            images.append(read_image(base, release, config["images"][release["version"]],
                                     images[-1] if images else None, lane=lane, fresh=not images))
        for successor, pair in fresh_predecessors(base, lane, archived, images,
                                                  config.get("fresh_predecessors", {})).items():
            fresh[lane, successor] = pair
        for successor, control in config.get("rejections", {}).items():
            require(successor in releases[1:], f"{lane}: invalid rejection hop {successor}")
            i = releases.index(successor)
            image = read_image(base, archived[i], control["image"], rejected=True)
            require(image["wasm_sha256"] != images[i]["wasm_sha256"],
                    f"{lane}: rejection control duplicates the positive successor")
            expect = control["expect"]
            require(isinstance(expect, str) and bool(expect.strip()), f"{lane}: expected trap text missing")
            negative[lane, successor] = ([images[i - 1], image], expect)
            rollback_coverage.add(successor)
    require(rollback_coverage == set(releases[1:]), "every release hop requires a rejection and rollback control")

    output.mkdir()
    host = output / "host"
    host.mkdir()
    scenario_dir = ROOT / "tests/pocketic/upgrade-chain"
    for path in scenario_dir.glob("*.mjs"):
        shutil.copyfile(path, host / path.name)
    for name in ("package.json", "package-lock.json"):
        shutil.copyfile(ROOT / "tests/pocketic" / name, host / name)
    scenarios = {lane: record(host / f"{lane}.mjs") for lane in LANES}
    host_files = {path.name: record(path) for path in sorted(host.iterdir())}
    checked_run(["npm", "ci", "--ignore-scripts", "--no-audit", "--no-fund"], output / "npm.log",
                cwd=host)
    cli = archived[-1]["builders"][0]
    results = {lane: run_lane(cli, binary, output, lane, scenarios[lane], images)
               for lane, images in all_images.items()}
    fresh_results = {f"{lane}-{successor}": run_lane(cli, binary, output, f"{lane}-{successor}-fresh-predecessor",
                    scenarios[lane], pair) for (lane, successor), pair in fresh.items()}
    controls = {f"{lane}-{successor}": run_lane(cli, binary, output, f"{lane}-{successor}-rejected",
                    scenarios[lane], images, expect=expect)
                for (lane, successor), (images, expect) in negative.items()}
    pinned_inputs = [binary, spec_pin, *host_files.values()]
    for release in archived:
        pinned_inputs.extend((release["inputs"], *release["builders"]))
        pinned_inputs.extend(item["archive"] for item in release["packages"].values())
    pinned_inputs.extend(image["manifest"] for images in all_images.values() for image in images)
    pinned_inputs.extend(image["manifest"] for pair in fresh.values() for image in pair)
    pinned_inputs.extend(images[-1]["manifest"] for images, _ in negative.values())
    require(all(record(row["path"]) == row for row in pinned_inputs),
            "release upgrade-chain input changed during qualification")
    return {"format": FORMAT, "status": "PASS", "spec": spec_pin, "source_commit": head,
            "releases": archived, "pocket_ic": binary, "host_inputs": host_files,
            "lanes": results, "fresh_predecessors": fresh_results, "rollback": controls}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--spec", required=True, type=Path, help="pinned release chains and app artifact manifests")
    parser.add_argument("--pocket-ic", required=True, type=Path, help="repository-pinned local PocketIC executable")
    parser.add_argument("--output", required=True, type=Path, help="new directory for local qualification results")
    args = parser.parse_args()
    try:
        output = args.output.resolve()
        result = rehearsal(args.spec.resolve(strict=True), args.pocket_ic, output)
        report = output / "release-keep-chain.json"
        report.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
        print(f"Release upgrade chain passed. Report {report}")
    except (OSError, KeyError, TypeError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(1, f"release upgrade chain failed: {error}\n")


if __name__ == "__main__":
    main()
