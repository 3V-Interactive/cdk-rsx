#!/usr/bin/env python3
"""Freeze this round's explicit source/protocol plan; no actor/build operations."""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = next(parent for parent in HERE.parents if (parent / 'ver1').is_dir() and (parent / 'research').is_dir())
BEFORE = 'b20da386'
AFTER = 'adbbacc8'
BASELINE = ROOT / 'playground/minima-all-20261022/results/main'
TARGET = ROOT / 'playground/minima-next-20261022/results/candidate'
HELPER = ROOT / 'research/experiments/2026-10-22-minima-all-collections/tooling/compare-matched.py'


def git(*arguments):
    return subprocess.check_output(['git', *arguments], cwd=ROOT)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def blob(commit, path):
    assert Path(path).name != 'game_of_compute_and_memory.md'
    return git('show', commit + ':' + path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--candidate-commit', default=AFTER, help='Reviewed complete source commit')
    parser.add_argument('--recorded-build-commit', help='Manifest HEAD if it differs from the complete source commit')
    parser.add_argument('--candidate-root', type=Path, default=TARGET)
    parser.add_argument('--out', type=Path, default=HERE / 'comparison-plan.json')
    args = parser.parse_args()
    before, after = [git('rev-parse', commit).decode().strip() for commit in [BEFORE, args.candidate_commit]]
    recorded = git('rev-parse', args.recorded_build_commit or after).decode().strip()
    fixture = {}
    for name, commit in [('before', before), ('after', after)]:
        paths = git('ls-tree', '-r', '--name-only', commit, '--', 'bench/minima', 'bench/minima-papers').decode().splitlines()
        fixture[name] = {path: sha(blob(commit, path)) for path in paths if path.endswith(('.rs', '.toml', '.lock'))}
    changes = []
    names = git('diff', '--name-only', before, after, '--', 'bench/minima', 'bench/minima-papers',
                'ver1/crates/cdk-rsx-engine-minima', 'ver1/crates/cdk-rsx-collections-minima').decode().splitlines()
    before_names = set(git('ls-tree', '-r', '--name-only', before, '--', *names).decode().splitlines())
    after_names = set(git('ls-tree', '-r', '--name-only', after, '--', *names).decode().splitlines())
    for path in names:
        changes.append({'path': path, 'beforeSha256': sha(blob(before, path)) if path in before_names else None,
                        'afterSha256': sha(blob(after, path)) if path in after_names else None})
    fixture_changes = ['bench/minima/src/tables/operations.rs', 'bench/minima-papers/src/lab/mod.rs']
    assert {row['path'] for row in changes if row['path'].startswith('bench/')} == set(fixture_changes)
    for path, digest in fixture['after'].items():
        assert digest == sha(blob(AFTER, path)), ('Unreviewed fixture difference from frozen adbb', path)
    patch = git('diff', '--no-ext-diff', '--binary', before, after, '--', *fixture_changes)
    patch_path = HERE / 'fixture-changes.patch'
    if patch_path.exists():
        assert patch_path.read_bytes() == patch, 'The frozen fixture diff must stay exact'
    else:
        patch_path.write_bytes(patch)
    results, hosts = {}, {}
    for lane, filename in [('core', 'results.json'), ('sketches', 'results.json'),
                           ('papers', 'result.json'), ('operations', 'results.json')]:
        path = BASELINE / (lane + '-run') / filename
        raw = path.read_bytes()
        result = json.loads(raw)
        results[lane] = {'path': str(path), 'bytes': len(raw), 'sha256': sha(raw)}
        records = result['provenance']
        records = records if isinstance(records, list) else [dict(value, path=value.get('path', key))
                                                            for key, value in records.items()]
        host = {record['path'][len(str(ROOT)) + 1:]: record['sha256'] for record in records
                if record['path'].endswith(('.mjs', '.json'))}
        assert all(record['path'].startswith(str(ROOT) + '/') for record in records)
        for path, digest in host.items():
            assert digest == sha(blob(before, path)), (lane, path, 'baseline Git/protocol mismatch')
        candidate = {path: sha(blob(after, path)) for path in host}
        assert candidate == host, (lane, 'host protocol changed')
        hosts[lane] = {'before': host, 'after': candidate}
    equivalent = {
        **{'operations/frozen-sorted-build-verify-drop-' + str(count): {
            'before': 'build sorted map; verify every input using scalar get; drop owner',
            'after': 'build same map; allocate output and sort/group in get_many; verify every input/value in original order; drop owner',
            'preparationInsideEndpoint': True} for count in [128, 2048, 8192]},
        **{'papers/graph-cutset-cut-' + str(count): {
            'before': 'scalar sample_cut for each original prefix request',
            'after': 'prepare and sort same prefixes, sample_prefixes, restore original output order before folding',
            'preparationInsideEndpoint': True} for count in [8, 32]},
        **{'papers/' + name + '-duplicate-32': {
            'before': 'scalar observe for each of the32 original duplicate keys',
            'after': 'prepare same32 keys and bounded scratch; observe_many, retaining duplicate registers-increased sum and found count',
            'preparationInsideEndpoint': True} for name in ['set-sketch', 'qsketch']},
    }
    assert len(equivalent) == 7
    plan = {'format': 'minima-next-comparison-plan-v1', 'baselineCommit': before, 'candidateCommit': recorded,
            'candidateSourceCommit': after, 'baselineRoot': str(BASELINE),
            'candidateRoot': str(args.candidate_root.absolute()), 'helperSha256': sha(HELPER.read_bytes()),
            'picSha256': '2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f',
            'baselineResults': results, 'hostInputs': hosts, 'fixtureInputs': fixture,
            'sourceChanges': changes, 'fixtureChanges': fixture_changes,
            'fixtureDiff': {'file': 'fixture-changes.patch', 'bytes': len(patch), 'sha256': sha(patch)},
            'equivalentWorkRows': equivalent,
            'scope': '378 primary rows:159core+150sketch+32paper+37operations; all26families plus explicit controls. Existing b20 Main control artifacts are reused by exact receipts, not rebuilt. Seven fixture API substitutions retain equivalent business work and are separately labelled.'}
    path = args.out.absolute()
    with path.open('x') as stream:
        json.dump(plan, stream, indent=2)
        stream.write('\n')
    print(json.dumps({'plan': str(path), 'sha256': sha(path.read_bytes()), 'baselineCommit': before,
                      'candidateCommit': recorded, 'candidateSourceCommit': after,
                      'sourceChanges': len(changes), 'equivalentWorkRows': len(equivalent)}))


if __name__ == '__main__':
    main()
