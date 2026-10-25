#!/usr/bin/env python3
"""Build policy: one wasm64 runtime, one Store, no upstream compatibility path."""
import json
from pathlib import Path
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]
FORK_PACKAGES = {
    'cdk-rsx', 'cdk-rsx-macros', 'cdk-rsx-executor',
    'cdk-rsx-sys', 'cdk-rsx-timers', 'cdk-rsx-management',
}
metadata = json.loads(subprocess.check_output([
    'cargo','metadata','--locked','--format-version','1','--all-features',
    '--manifest-path',str(ROOT/'Cargo.toml')],cwd=ROOT))
for package in metadata['packages']:
    name=package['name']
    if name == 'ic0' or name.startswith(('ic-cdk', 'icrustmem')) or name in ('ic-stable-structures','ic-memory'):
        raise SystemExit(f'Forbidden competing/obsolete runtime dependency: {name}')
    for dependency in package['dependencies']:
        assert not (dependency.get('rename') or '').startswith('icrustmem'), package['name']
config=tomllib.loads((ROOT/'.cargo/config.toml').read_text())
assert config['build']['target']=='wasm64-unknown-unknown'
for folder in (ROOT/'crates').iterdir():
    if not folder.is_dir():
        continue
    cargo=tomllib.loads((folder/'Cargo.toml').read_text())
    assert cargo['package']['name'] == folder.name, folder
    assert folder.name.startswith('cdk-rsx'), folder
# Only these six packages carry upstream fork provenance and runtime API rules.
# The Store owns storage APIs; build tools and derives are native programs.
for name in sorted(FORK_PACKAGES):
    folder = ROOT/'crates'/name
    assert (folder/'LICENSE').exists(), folder
    cargo=tomllib.loads((folder/'Cargo.toml').read_text())
    assert cargo['package']['metadata']['docs']['rs']['default-target']=='wasm64-unknown-unknown'
    for path in (folder/'src').rglob('*.rs'):
        source=path.read_text()
        for removed in ('wasm32','spawn_017_compat','pub mod stable;','pub mod storage;','pub fn export_candid','get_candid_pointer'):
            assert removed not in source,(path,removed)
print('PASS: cdk-rsx crate naming, wasm64 default, exclusive Store storage, fork-only runtime dependencies, license provenance')
