#!/usr/bin/env python3
"""Reuse exact controls; change source locators only, with original bytes pinned."""
import copy
import gzip
import hashlib
import json
from pathlib import Path

BASE = Path('/srv/shared/code/icrustmem')
HERE = BASE / 'playground/forum-growth-20261023/rrt-ic'
CLEAN = BASE / 'playground/forum-growth-20261023/controls'
CONTROLS = {
    'nyxus': BASE / 'playground/rrt-engine-20261022/hylix-rounds/main-selected/artifact',
    'hylix': BASE / 'playground/rrt-engine-20261022/hylix-rounds/artifact-baseline',
}


def digest(path):
    assert Path(path).name != 'game_of_compute_and_memory.md'
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def save(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')


def selected_graph(metadata, package):
    packages = {p['id']: p for p in metadata['packages']}
    nodes = {n['id']: n for n in metadata['resolve']['nodes']}
    selected = next(p['id'] for p in packages.values() if p['name'] == package)
    found, pending = set(), [selected]
    while pending:
        item = pending.pop()
        if item in found:
            continue
        found.add(item)
        pending.extend(nodes[item]['dependencies'])
    def key(item):
        p = packages[item]
        return p['name'] + '@' + p['version']
    return sorted([
        {'package': key(i), 'features': sorted(nodes[i]['features']),
         'dependencies': sorted(key(j) for j in nodes[i]['dependencies'])}
        for i in found
    ], key=lambda row: row['package']), [packages[i] for i in found]


for engine, original in CONTROLS.items():
    original_manifest = original / 'manifest.json'
    original_bytes = original_manifest.read_bytes()
    manifest = json.loads(original_bytes)
    capsule = json.loads(gzip.decompress((original / 'reactor_cell.source-archive.json.gz').read_bytes()))
    capsule_files = {row['path'].lstrip('/'): row for row in capsule['files']}
    target = HERE / ('artifacts-' + engine)
    target.mkdir(exist_ok=True)
    # Every output stays byte-identical and remains in its original owned cache.
    for row in manifest['outputs']:
        source = Path(row['path'])
        assert source.is_file() and digest(source) == row['sha256'], source
        link = target / source.name
        if not link.exists():
            link.symlink_to(source)
    original_metadata = json.loads(gzip.decompress((original / 'reactor_cell.metadata.json.gz').read_bytes()))[0]
    current_metadata = json.loads((HERE / ('rrts-metadata.json' if engine == 'hylix' else 'rrt-metadata.json')).read_bytes())
    old_graph, _ = selected_graph(original_metadata, manifest['package'])
    new_graph, packages = selected_graph(current_metadata, manifest['package'])
    assert old_graph == new_graph, engine + ': selected dependency graph/features changed'
    assert not any('minima' in p['name'] for p in packages)
    local_roots = [Path(p['manifest_path']).parent for p in packages if p['source'] is None]
    derived = copy.deepcopy(manifest)
    remapped, snapshots, closure_rows = [], [], []
    for row in derived['sources']:
        old_path = Path(row['path'])
        assert old_path.name != 'game_of_compute_and_memory.md'
        try:
            relative = old_path.relative_to(BASE)
        except ValueError:
            relative = None
        candidate = CLEAN / relative if relative else None
        if candidate and candidate.is_file() and digest(candidate) == row['sha256']:
            row['path'] = str(candidate)
            remapped.append({'original': str(old_path), 'guard': str(candidate), 'sha256': row['sha256'], 'bytes': row['bytes']})
        elif digest(old_path) != row['sha256']:
            assert relative is not None
            saved = capsule_files[str(relative)]
            assert saved['sha256'] == row['sha256'] and saved['bytes'] == row['bytes']
            import base64
            snapshot = HERE / 'unchanged-original-inventory' / engine / relative
            snapshot.parent.mkdir(parents=True, exist_ok=True)
            snapshot.write_bytes(base64.b64decode(saved['contents_base64']))
            assert digest(snapshot) == row['sha256']
            row['path'] = str(snapshot)
            snapshots.append({'original': str(old_path), 'guard': str(snapshot), 'sha256': row['sha256'], 'bytes': row['bytes']})
        assert digest(row['path']) == row['sha256']
        if candidate and any(candidate.is_relative_to(root) for root in local_roots):
            assert candidate.is_file() and digest(candidate) == row['sha256'], candidate
            closure_rows.append({'path': str(candidate.relative_to(CLEAN)), 'sha256': row['sha256'], 'bytes': row['bytes']})
    derived['rehost'] = {
        'kind': 'exact-byte-source-locator-rehost-v1',
        'originalManifest': {'path': str(original_manifest), 'sha256': hashlib.sha256(original_bytes).hexdigest(), 'bytes': len(original_bytes)},
        'currentSourceRoot': str(CLEAN),
        'currentCommit': '07652039',
        'artifactRebuilt': False,
        'scope': 'Only sources[].path changes. Original canonical receipt, source-before, source capsule and all executable/output bytes remain unchanged.',
    }
    save(target / 'manifest.json', derived)
    save(HERE / (engine + '-identity.json'), {
        'engine': engine, 'status': 'PASS_EXACT_CONTROL_SOURCE_AND_ARTIFACT_IDENTITY',
        'originalManifest': derived['rehost']['originalManifest'],
        'derivedManifest': {'path': str(target / 'manifest.json'), 'sha256': digest(target / 'manifest.json')},
        'sourceCommit': manifest['commit'], 'currentCommit': '07652039',
        'wasmSha256': manifest['wasmSha256'], 'artifactRebuilt': False,
        'sourceRows': len(derived['sources']), 'currentSourceLocators': len(remapped),
        'immutableOriginalSnapshots': snapshots,
        'selectedDependencyGraphIncludesBuildAndDevSuperset': new_graph,
        'selectedLocalSourceRows': sorted(closure_rows, key=lambda row: row['path']),
        'minimaInSelectedDependencyClosure': False,
        'notes': [
            'Metadata is complete --offline --locked metadata, not --no-deps.',
            'The original builder inventory is broader than this selected package closure.',
            'Unchanged clean source replaces dirty Main locators; stale unrelated Minima inventory bytes are extracted exactly from the immutable original source capsule.',
            'The existing Hylix control already rehosted one historical unrelated README before this round.',
        ],
    })
    print(engine, manifest['wasmSha256'], 'sources', len(derived['sources']), 'closure', len(closure_rows), 'snapshots', len(snapshots))

# Extend the unchanged maintained auditor only to validate the explicit locator
# receipt. No assertion about workload, ledger, pages, blocks or results changes.
audit = (CLEAN / 'rrt/tools/audit-heavy.mjs').read_text()
old = 'assert.deepEqual(sourceRows,manifest.sources);'
new = '''if (manifest.rehost) {
  assert.equal(manifest.rehost.kind,'exact-byte-source-locator-rehost-v1');
  const originalBytes=await readFile(manifest.rehost.originalManifest.path);
  assert.equal(sha(originalBytes),manifest.rehost.originalManifest.sha256);
  assert.equal(originalBytes.length,manifest.rehost.originalManifest.bytes);
  const original=JSON.parse(originalBytes);
  const {rehost,sources,...rest}=manifest;
  const {sources:originalSources,...originalRest}=original;
  assert.deepEqual(rest,originalRest,'only source locators may change');
  assert.deepEqual(sourceRows,originalSources,'original canonical source inventory stays exact');
  assert.equal(sources.length,originalSources.length);
  for(let i=0;i<sources.length;i++) {
    const {path,...record}=sources[i],{path:oldPath,...oldRecord}=originalSources[i];
    assert.deepEqual(record,oldRecord,'all original source bytes remain pinned');
    const bytes=await readFile(path);
    assert.equal(bytes.length,record.bytes);assert.equal(sha(bytes),record.sha256);
    assert.equal(launch.source_before[path],record.sha256,'rehost source was guarded throughout run');
  }
} else assert.deepEqual(sourceRows,manifest.sources);'''
assert audit.count(old) == 1
(HERE / 'audit-heavy-rehost.mjs').write_text(audit.replace(old, new))
runner = (CLEAN / 'rrt/tools/run-heavy.py').read_text()
old = 'audit = source / "rrt/tools/audit-heavy.mjs"'
new = 'audit = Path(__file__).resolve().with_name("audit-heavy-rehost.mjs")'
assert runner.count(old) == 1
runner = runner.replace(old, new)
old = 'pinned[str(Path(__file__).resolve())] = digest(Path(__file__))'
new = old + '\n    pinned[str(Path(__file__).resolve().with_name("audit-heavy-rehost.mjs"))] = digest(Path(__file__).resolve().with_name("audit-heavy-rehost.mjs"))'
assert runner.count(old) == 1
(HERE / 'run-heavy-rehost.py').write_text(runner.replace(old, new))
