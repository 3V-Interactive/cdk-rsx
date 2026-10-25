#!/usr/bin/env python3
"""Recheck inherited qualified RRT dependency trees; no build or IC work."""
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path('/srv/shared/code/icrustmem')
HERE = Path(__file__).resolve().parent
SELECTED = '2512e70ea26cf466d612e3302151fc38eafeec0d'
PREVIOUS = ROOT / 'playground/minima-r4-20261022/results/ic-review/main-runtime-protection.json'
sha = lambda data: hashlib.sha256(data).hexdigest()


def read(path):
    assert Path(path).name != 'game_of_compute_and_memory.md'
    return Path(path).read_bytes()


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT).decode().strip()


def pin(path):
    data = read(path)
    return {'path': str(path.relative_to(ROOT)), 'bytes': len(data), 'sha256': sha(data)}


def main():
    previous = json.loads(read(PREVIOUS))
    assert previous['status'] == 'PASS_SELECTED_MAIN_SOURCE_ONLY_RRT_QUALIFICATION_REUSE'
    base = previous['mainCommit']
    assert git('rev-parse', 'HEAD') == SELECTED
    assert git('diff', '--name-only') == ''
    assert git('diff', '--cached', '--name-only') == ''
    inherited_path = ROOT / previous['inheritedSourceClosureProof']['path']
    assert sha(read(inherited_path)) == previous['inheritedSourceClosureProof']['sha256']
    rrt = {}
    roots = set()
    for name, old in previous['rrt'].items():
        manifest_path = ROOT / old['qualifiedManifest']
        manifest_pin = pin(manifest_path)
        assert manifest_pin['sha256'] == old['qualifiedManifestSha256']
        manifest = json.loads(read(manifest_path))
        assert manifest['wasmSha256'] == old['qualifiedInstalledWasmSha256']
        output = next(row for row in manifest['outputs'] if row['path'].endswith('/reactor_cell.wasm'))
        wasm = read(output['path'])
        assert (len(wasm), sha(wasm)) == (output['bytes'], output['sha256'])
        trees = []
        for row in old['dependencyRootsAndTrees']:
            root = row['root']
            assert not root.startswith(('ver1/crates/cdk-rsx-engine-minima', 'ver1/crates/cdk-rsx-collections-minima'))
            before = git('rev-parse', base + ':' + root)
            after = git('rev-parse', SELECTED + ':' + root)
            assert before == after == row['qualifiedAndMainTree'], root
            trees.append({'root': root, 'qualifiedAndSelectedTree': after})
            roots.add(root)
        assert len(trees) == 25
        paths = [row['root'] for row in trees]
        changed = git('diff', '--name-only', base, SELECTED, '--', *paths).splitlines()
        working = git('status', '--porcelain', '--untracked-files=all', '--', *paths).splitlines()
        assert changed == working == [], (changed, working)
        rrt[name] = {
            'qualifiedManifest': manifest_pin,
            'qualifiedInstalledWasm': {'path': output['path'], 'bytes': len(wasm), 'sha256': sha(wasm)},
            'savedRootGraphPackageCount': old['savedRootGraphPackageCount'],
            'previouslyVerifiedProjectSourceRecords': old['previouslyVerifiedProjectSourceRecords'],
            'dependencyRootsAndTrees': trees,
            'allDependencyTreesEqualQualifiedMain': True,
            'workingDependencyChangesIncludingUntracked': working,
            'changedDependencyIntersection': changed,
        }
    controls = []
    for path in previous['workspaceRuntimeAndBuilderControlsUnchanged']:
        before = git('rev-parse', base + ':' + path)
        after = git('rev-parse', SELECTED + ':' + path)
        assert before == after, path
        assert git('status', '--porcelain', '--untracked-files=all', '--', path) == '', path
        controls.append({'path': path, 'qualifiedAndSelectedGitObject': after})
    proof = {
        'status': 'PASS_SELECTED_MAIN_SOURCE_ONLY_RRT_QUALIFICATION_REUSE',
        'mainCommit': SELECTED, 'qualifiedRoundFourMainCommit': base,
        'scope': 'Exact committed and working source proof. No build, IC call, new RRT artifact or Heavy run.',
        'inheritedRoundFourProof': pin(PREVIOUS), 'inheritedSourceClosureProof': pin(inherited_path),
        'method': 'Reuse independently verified actual root dependency closures; compare all25 complete dependency Git trees per artifact, workspace/runtime/builder controls and clean tracked/untracked dependency paths.',
        'rrt': rrt, 'workspaceRuntimeAndBuilderControlsUnchanged': controls,
        'minimaCratesInActualRrtDependencyClosure': False,
        'trackedWorkingChanges': [], 'proofTool': pin(Path(__file__).resolve()),
        'limitations': [
            'Old qualified artifacts and their historical Heavy measurements are reused; this is not a new runtime performance result.',
            'The inherited proof verified431/451 exact source records. This recheck proves their complete dependency trees still match selected Main.',
            'Flat archival source lists can include inactive Minima files; the actual root dependency closure is the authority.',
            'Final Minima artifact/runtime correctness and performance qualification are separate fresh suites.'
        ]
    }
    out = HERE.parent / 'final-main-v3-runtime-protection.json'
    out.write_text(json.dumps(proof, indent=2) + '\n')
    print(json.dumps({'status': proof['status'], 'commit': SELECTED, 'artifacts': len(rrt), 'rootsPerArtifact': 25, 'uniqueRoots': len(roots), 'output': str(out)}))


if __name__ == '__main__':
    main()
