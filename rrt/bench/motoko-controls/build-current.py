#!/usr/bin/env python3
"""Freeze and build current Motoko controls without writing neighboring projects."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

repo = Path(__file__).resolve().parents[3]
sdk = repo / "cdk-rsx/ver1"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--output", type=Path, default=repo / "rrt/tmp/current-motoko")
parser.add_argument("--toolchain", type=Path, default=Path.home() / ".local/lib/motoko-compute")
args = parser.parse_args()
stage = args.output.resolve()
if not stage.is_relative_to(repo / "rrt/tmp"):
    parser.error("output must be inside this repository's rrt/tmp")
if stage.exists():
    parser.error("output already exists; choose a new directory to preserve provenance")
stage.mkdir(parents=True)
neighbors = repo.parent
records = []


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def copy_file(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, target)
    records.append({"source": str(source), "copy": str(target.relative_to(stage)),
                    "bytes": source.stat().st_size, "sha256": digest(source)})


def copy_tree(source, target, extensions=None):
    excluded = {"node_modules", "__pycache__", "results", "captures", "build", ".git"}
    for path in sorted(source.rglob("*")):
        relative = path.relative_to(source)
        if path.is_file() and not excluded.intersection(relative.parts):
            if extensions is None or path.suffix in extensions:
                copy_file(path, target / relative)


def save(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n")


for name in ("src", "generator", "helpers", "examples/reactor/fourcans"):
    copy_tree(neighbors / "takt" / name, stage / "takt" / name)
for name in ("src", "scripts"):
    copy_tree(neighbors / "fkinchat" / name, stage / "fkinchat" / name)
for project in ("takt", "fkinchat"):
    for name in ("package.json", "package-lock.json", "mops.toml"):
        copy_file(neighbors / project / name, stage / project / name)
copy_file(neighbors / "fkinchat/build.mjs", stage / "fkinchat/build.mjs")

# Only use the existing manifest to locate resolved dependency directories.
# Capture today's bytes; do not claim that the old manifest identifies them.
source_manifest = neighbors / "fkinchat/build/manifest.json"
packages = []
for package in json.loads(source_manifest.read_text())["packages"]:
    target = stage / ("takt/src" if package["name"] == "n-takt" else "packages/" + package["name"])
    if package["name"] != "n-takt":
        copy_tree(Path(package["path"]), target, {".mo"})
    packages.append({"name": package["name"], "path": str(target)})
copy_tree(args.toolchain.resolve(), stage / "toolchain")
copy_tree(neighbors / "dcid/typescript/dist", stage / "dcid/typescript/dist")
copy_file(neighbors / "dcid/typescript/package.json", stage / "dcid/typescript/package.json")
save(stage / "source-inputs.json", records)
save(stage / "packages.json", packages)
save(stage / "package.json", {"private": True, "type": "module", "dependencies": {
    "ajv": "8.20.0", "jsonc-parser": "3.3.1", "@dfinity/pic": "0.16.1",
    "@icp-sdk/core": "6.1.0", "dcid": "file:dcid/typescript"}})
(stage / "bin").mkdir()
(stage / "state").mkdir()
original_mops = shutil.which("mops")
assert original_mops, "mops is required for version provenance"
(stage / "bin/mops").write_text(
    "#!/usr/bin/env python3\nimport json,sys,subprocess\nfrom pathlib import Path\n"
    'if sys.argv[1:]==["sources"]:\n'
    ' print(" ".join(v for p in json.loads((Path(__file__).resolve().parents[1]/"packages.json").read_text()) '
    'for v in ("--package",p["name"],p["path"])))\n'
    f"else: sys.exit(subprocess.call([{original_mops!r},*sys.argv[1:]]))\n")
(stage / "bin/mops").chmod(0o755)
environment = dict(os.environ, PATH=str(stage / "bin") + os.pathsep + os.environ["PATH"],
                   TMPDIR=str(stage / "state"), PYTHONDONTWRITEBYTECODE="1",
                   npm_config_cache=str(stage / "npm-cache"),
                   FKINCHAT_TOOLCHAIN_DIR=str(stage / "toolchain"),
                   FKINCHAT_PACKAGES_FILE=str(stage / "packages.json"),
                   FKINCHAT_POCKET_IC_BINARY=str(sdk / "tmp/pocketic16/pocket-ic"),
                   TAKT_MOC=str(stage / "fkinchat/scripts/moc.py"))
for command, directory in [
    (["npm", "install", "--ignore-scripts", "--no-audit", "--no-fund"], stage),
    (["node", "examples/reactor/fourcans/test/build.mjs"], stage / "takt"),
    (["node", "build.mjs"], stage / "fkinchat"),
]:
    subprocess.run(command, cwd=directory, env=environment, check=True)

changed = [{**record, "after_sha256": digest(stage / record["copy"])} for record in records
           if digest(stage / record["copy"]) != record["sha256"]]
wasm = stage / "takt/checks/build/reactor_cell.wasm"
heads = {name: subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=neighbors / name,
                                      text=True).strip() for name in ("takt", "reactor", "rechain")}
compiler = subprocess.check_output([environment["TAKT_MOC"], "--version"], env=environment, text=True).strip()
save(stage / "fourcans-build.json", {
    "format": 1, "createdAt": datetime.now(timezone.utc).isoformat(),
    "source": "fresh current source and regenerated JSON workflows", "heads": heads,
    "compiler": compiler, "sourceInputsSha256": digest(stage / "source-inputs.json"),
    "inputsChangedByRegeneration": changed, "wasmSha256": digest(wasm), "wasmBytes": wasm.stat().st_size})
print(f"Built controls in {stage}; {len(changed)} captured source files changed during generation.")
