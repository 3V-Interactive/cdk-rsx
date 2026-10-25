#!/usr/bin/env python3
"""Freeze reproducibility inputs/outputs; never hashes generated target trees."""
from pathlib import Path
import hashlib
import json
experiment = Path(__file__).resolve().parent
repository = experiment.parents[3]
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
files = []
for sub in ['canister', 'runner']:
    files.extend((experiment / sub / 'src').rglob('*.rs'))
    files.extend(experiment / sub / name for name in ['Cargo.toml', 'Cargo.lock'])
files.extend(experiment / name for name in ['run.sh', 'manifest.py'])
files.extend(experiment / 'artifacts' / name for name in [
    'probe.wasm', 'toolchain.txt', 'rustflags.txt', 'results.json',
    'native-test.log', 'run.log',
])
dependencies = []
for crate in ['cdk-rsx-store', 'cdk-rsx-platform']:
    base = repository / 'ver1' / 'crates' / crate
    dependencies.extend((base / 'src').rglob('*.rs'))
    dependencies.append(base / 'Cargo.toml')
dependencies.extend(repository / 'ver1' / name for name in [
    'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.cargo/config.toml',
    'tools/env.sh', 'tools/wasm-retain/env.sh',
])
manifest = {
    'kind': 'isolated retained compiled field access versus current Store; graph/upgrade integration omitted',
    'artifact_transform': 'none; same-binary install/update/query only, not retained upgrade qualified',
    'files': {str(p.relative_to(experiment)): digest(p) for p in sorted(files)},
    'production_dependencies': {str(p.relative_to(repository)): digest(p) for p in sorted(dependencies)},
    'production_source_snapshot': 'research/artifacts/2026-10-16-store-implementation/final-source.tar.gz',
    'commands': 'run.sh',
    'counter': 'performance_counter(0), scope admission+operation loops; raw request decode, engine lookup and response excluded',
    'native_tests': 3,
}
(experiment / 'artifacts/manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
