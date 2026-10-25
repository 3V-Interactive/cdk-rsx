#!/usr/bin/env python3
"""Preserve selected/candidate patches and exact changed source, not old controls."""
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path('/srv/shared/code/icrustmem')
HERE = Path(__file__).resolve().parent
OUT = HERE.parent / 'final-v3-source'
SELECTED = '2512e70ea26cf466d612e3302151fc38eafeec0d'
CONTROL = '53f7b15fbd617505874a3da03934a8a99f634f1c'
INITIAL = 'd524ceb03290fb0e37ea5fc68683cbce39b6d966'
ROUND_BASE = 'e1fae3b6e10043a7f62d105a847e17b4ad858197'
SCOPES = ['ver1/crates/cdk-rsx-engine-minima', 'ver1/crates/cdk-rsx-collections-minima',
          'bench/minima', 'bench/minima-papers', 'bench/minima-writes', 'docs/minima.md']
sha = lambda data: hashlib.sha256(data).hexdigest()


def read(path):
    assert Path(path).name != 'game_of_compute_and_memory.md'
    return Path(path).read_bytes()


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT)


def main():
    assert git('rev-parse', 'HEAD').decode().strip() == SELECTED
    OUT.mkdir(exist_ok=False)
    records = []
    changed = git('diff', '--name-only', CONTROL, SELECTED, '--', *SCOPES).decode().splitlines()
    host_inputs = json.loads(read(HERE.parent / 'main-v3-existing-tools/comparison-plan.json'))['hostInputs']
    extra = sorted({path for sides in host_inputs.values() for path in sides['after']})
    extra += git('ls-tree', '-r', '--name-only', SELECTED, '--', 'bench/minima-writes').decode().splitlines()
    for path in sorted(set(changed + extra)):
        assert Path(path).name != 'game_of_compute_and_memory.md'
        data = git('show', SELECTED + ':' + path)
        assert read(ROOT / path) == data, path
        target = OUT / 'selected' / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        records.append({'sourcePath': path, 'commit': SELECTED, 'bytes': len(data),
                        'sha256': sha(data), 'storedPath': str(target.relative_to(HERE.parent))})
    for name, base, target in [('selected-vs-qualified.patch', CONTROL, SELECTED),
                               ('initial-c-vs-round-base.patch', ROUND_BASE, INITIAL),
                               ('fixture-compile-fix.patch', '54bff30747112b7b3c2888fdf9220b65d2db3c04', 'f8c8d2fae2af4942bc8f41e5f56525824dde388c'),
                               ('main-v3-no-growth.patch', 'f8c8d2fae2af4942bc8f41e5f56525824dde388c', SELECTED)]:
        data = git('diff', '--binary', base, target, '--', *SCOPES)
        path = OUT / name
        path.write_bytes(data)
        records.append({'sourcePath': None, 'baseCommit': base, 'commit': target,
                        'bytes': len(data), 'sha256': sha(data), 'storedPath': str(path.relative_to(HERE.parent))})
    manifest_path = ROOT / 'playground/minima-writes-20261022/results/baseline/writes/minima-writes-canister.manifest.json'
    manifest_data = read(manifest_path)
    manifest = json.loads(manifest_data)
    base_root = ROOT / 'playground/minima-writes-20261022/worktrees/base'
    base_fixture = []
    for row in manifest['sources']:
        path = Path(row['path'])
        if not str(path).startswith(str(base_root / 'bench/minima-writes') + '/'):
            continue
        data = read(path)
        assert (len(data), sha(data)) == (row['bytes'], row['sha256']), path
        relative = path.relative_to(base_root)
        target = OUT / 'baseline-fixture' / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        base_fixture.append({'sourcePath': str(relative), 'commit': manifest['commit'],
                             'bytes': len(data), 'sha256': sha(data),
                             'storedPath': str(target.relative_to(HERE.parent))})
    assert len(base_fixture) == 16
    proof = {'status': 'PASS_SELECTED_SOURCE_CAPSULE', 'selectedCommit': SELECTED,
             'qualifiedControlCommit': CONTROL, 'initialCandidateCommit': INITIAL,
             'roundBaseCommit': ROUND_BASE, 'records': records,
             'baselineFixture': {'manifest': str(manifest_path), 'manifestSha256': sha(manifest_data),
                                 'records': base_fixture},
             'scope': 'Exact selected changed code/fixture/host files and explicit selected/initial/compile-fix patches. Exact baseline fixture bytes copied from canonical manifest inputs. Unchanged old control source/runtime evidence is referenced separately; no worktree cleanup or full compiler/environment reconstruction.'}
    path = HERE.parent / 'final-v3-source-freeze.json'
    path.write_text(json.dumps(proof, indent=2) + '\n')
    print(json.dumps({'status': proof['status'], 'selectedSourceAndPatchRecords': len(records), 'baselineFixtureRecords': len(base_fixture), 'output': str(path)}))


if __name__ == '__main__':
    main()
