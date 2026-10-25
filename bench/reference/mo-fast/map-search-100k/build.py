#!/usr/bin/env python3
"""Build the pinned mo:fast comparator; write only in this directory."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
BUNDLE = Path('/home/devbox/.local/lib/motoko-compute')
REFERENCE = REPO / 'research/experiments/next/matched-mofast/sources'


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def files(path):
    return sorted(p for p in path.rglob('*') if p.is_file())


stage = HERE / 'inputs'
if stage.exists():
    shutil.rmtree(stage)
stage.mkdir()
for name in ['core', 'fast']:
    shutil.copytree(REFERENCE / name, stage / name, dirs_exist_ok=True)
shutil.copytree(BUNDLE / 'plugins/mutable-map', stage / 'mutable-map', dirs_exist_ok=True)
compiler_files = [BUNDLE / name for name in ['moc', 'mo-rts.wasm', 'mo-rts-debug.wasm']]
compiler_hashes = {str(path): sha256(path) for path in compiler_files}
plugin_manifest = json.loads((stage / 'mutable-map/build.json').read_text())
assert compiler_hashes[str(BUNDLE / 'moc')] == plugin_manifest['moc_sha256']
assert sha256(stage / 'mutable-map/plugin.cmxs') == plugin_manifest['sha256']['plugin.cmxs']
source_paths = [HERE / 'main.mo', Path(__file__).resolve(), *files(stage)]
source_hashes = {str(path.relative_to(HERE)): sha256(path) for path in source_paths}

artifacts = HERE / 'artifacts'
artifacts.mkdir(exist_ok=True)
environment = dict(os.environ,
    MOC_RELEASE_RTS=str(BUNDLE / 'mo-rts.wasm'),
    MOC_DEBUG_RTS=str(BUNDLE / 'mo-rts-debug.wasm'))
command = [str(BUNDLE / 'moc'), '--enhanced-orthogonal-persistence',
    '--plugin', str(stage / 'mutable-map'),
    '--package', 'fast', str(stage / 'fast'),
    '--package', 'core', str(stage / 'core'),
    str(HERE / 'main.mo'), '-o', str(artifacts / 'mofast-map-search.wasm')]
subprocess.run(command, env=environment, check=True)
assert all(sha256(Path(path)) == digest for path, digest in compiler_hashes.items())
assert all(sha256(HERE / path) == digest for path, digest in source_hashes.items())
report = {
    'command': command,
    'compiler_version': subprocess.check_output([str(BUNDLE / 'moc'), '--version'], text=True).strip(),
    'compiler_hashes': compiler_hashes,
    'rts_environment': {key: environment[key] for key in ['MOC_RELEASE_RTS', 'MOC_DEBUG_RTS']},
    'library_source': str(REFERENCE),
    'source_hashes': source_hashes,
    'artifact_hashes': {str(path.relative_to(HERE)): sha256(path) for path in files(artifacts)},
}
(HERE / 'build.json').write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps({'wasm': str(artifacts / 'mofast-map-search.wasm'),
    'sha256': sha256(artifacts / 'mofast-map-search.wasm')}, indent=2))
