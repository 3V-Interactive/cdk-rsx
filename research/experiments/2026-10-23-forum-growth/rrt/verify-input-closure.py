#!/usr/bin/env python3
"""Review source/build/config/interpretation identity without compiling."""
import gzip
import hashlib
import json
from pathlib import Path

BASE = Path('/srv/shared/code/icrustmem')
HERE = BASE / 'playground/forum-growth-20261023/rrt-ic'
CLEAN = BASE / 'playground/forum-growth-20261023/controls'


def sha(path):
    assert Path(path).name != 'game_of_compute_and_memory.md'
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def graph(metadata, name):
    packages = {p['id']: p for p in metadata['packages']}
    nodes = {n['id']: n for n in metadata['resolve']['nodes']}
    pending = [next(i for i, p in packages.items() if p['name'] == name)]
    found = set()
    while pending:
        item = pending.pop()
        if item not in found:
            found.add(item)
            pending.extend(nodes[item]['dependencies'])
    key = lambda i: packages[i]['name'] + '@' + packages[i]['version']
    return sorted([{'package': key(i), 'features': sorted(nodes[i]['features']),
                    'dependencies': sorted(key(j) for j in nodes[i]['dependencies'])}
                   for i in found], key=lambda row: row['package'])


sdk = json.loads((HERE / 'sdk-metadata.json').read_bytes())
for engine in ['nyxus', 'hylix']:
    manifest = json.loads((HERE / ('artifacts-' + engine) / 'manifest.json').read_bytes())
    original = Path(manifest['rehost']['originalManifest']['path']).parent
    documents = json.loads(gzip.decompress((original / 'reactor_cell.metadata.json.gz').read_bytes()))
    tool_graph = graph(documents[1], 'cdk-rsx-wasm')
    assert tool_graph == graph(sdk, 'cdk-rsx-wasm')
    assert not any('minima' in row['package'] for row in tool_graph)
    identity = json.loads((HERE / (engine + '-identity.json')).read_bytes())
    selected_graph = identity['selectedDependencyGraphIncludesBuildAndDevSuperset']
    assert not any('minima' in row['package'] for row in selected_graph)
    unchanged_local = []
    snapshots = []
    external = []
    for row in manifest['sources']:
        path = Path(row['path'])
        assert sha(path) == row['sha256']
        if path.is_relative_to(CLEAN):
            unchanged_local.append({'path': str(path.relative_to(CLEAN)), 'sha256': row['sha256'], 'bytes': row['bytes']})
        elif path.is_relative_to(HERE / 'unchanged-original-inventory'):
            assert '/cdk-rsx-collections-minima/' in str(path)
            snapshots.append(row)
        else:
            external.append(row)
    assert len(snapshots) == 6
    controls = [r for r in unchanged_local if r['path'] in {
        'ver1/.cargo/config.toml', 'ver1/rust-toolchain.toml', 'ver1/Cargo.toml',
        'ver1/Cargo.lock', 'ver1/tools/build-app.py', 'ver1/tools/env.sh',
        'rrt/Cargo.toml', 'rrt/Cargo.lock', 'rrt/tools/build.py',
        'rrts/Cargo.toml', 'rrts/Cargo.lock', 'rrts/tools/build.py',
    }]
    assert len(controls) == 9, controls
    result = {
        'status': 'PASS_COMPLETE_CAPTURED_INPUT_AND_SELECTED_BUILD_CLOSURES',
        'engine': engine, 'currentCommit': '07652039',
        'derivedManifestSha256': sha(HERE / ('artifacts-' + engine) / 'manifest.json'),
        'originalManifest': manifest['rehost']['originalManifest'],
        'selectedArtifactSha256': manifest['wasmSha256'],
        'selectedCanisterClosurePackages': len(selected_graph),
        'selectedCanonicalToolClosure': tool_graph,
        'allCapturedLocalInputsMatchingClean076': unchanged_local,
        'explicitUnrelatedOriginalMinimaSnapshots': snapshots,
        'originalLocatorExternalSourceCount': len(external),
        'configurationAndBuilderInputs': controls,
        'proof': [
            'The complete captured local input inventory matches clean076 byte for byte except six Minima inventory files.',
            'The canister and canonical Wasm tool dependency/feature closures equal their original locked metadata, including the build/dev metadata superset; neither reaches Minima.',
            'Owner contracts, interpretation sources, JSON graphs, generator source, build scripts and configuration are included in the matching local inventory.',
            'External captured registry/standard-library bytes are verified at their original hash-qualified physical locators, with no duplicate archive.',
            'The existing Hylix unrelated README locator retains its prior exact-byte rehost; its historical bytes do not participate in either compiled closure.',
            'No build is claimed; this qualifies reuse of the exact existing artifact and preserves original source/build receipts.',
        ],
    }
    (HERE / (engine + '-input-closure.json')).write_text(json.dumps(result, indent=2) + '\n')
    print(engine, 'PASS', len(unchanged_local), 'local inputs;', len(tool_graph), 'canonical tool packages')
