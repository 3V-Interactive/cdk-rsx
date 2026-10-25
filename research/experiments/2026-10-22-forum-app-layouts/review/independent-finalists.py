#!/usr/bin/env python3
"""Independent read-only finalist arithmetic and identity review.

Only this review directory receives output. No SDK/build/server tool is invoked.
"""
import csv
import hashlib
import json
import math
from pathlib import Path

LAB = Path('/srv/shared/code/icrustmem/playground/forum-lab-20261022')
OUT = LAB / 'publication-review'
FINALS = LAB / 'measurement/reports/finalists-64'
SERVER = '2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f'


def data(path):
    path = Path(path)
    assert 'game_of_compute_and_memory.md' not in path.parts
    return path.read_bytes()


def digest(path):
    return hashlib.sha256(data(path)).hexdigest()


def load(path):
    return json.loads(data(path))


def close(a, b, label):
    assert math.isclose(float(a), float(b), rel_tol=1e-12, abs_tol=1e-7), (label, a, b)


def rows(result):
    out = {x['name']: x for suite in ['ordinary', 'heavy']
           for x in result[suite]['benchmark']['phases']}
    out['mixed-discussion'] = result['ordinary']['benchmark']['mixed']
    return out


def heap(row):
    if 'groups' in row:
        return sum(int(v['pageAccessInstructions']) for k, v in row['groups'].items()
                   if k in ['replicated', 'query']) / int(row['samples'])
    return int(row['pageAccessInstructions']) / int(row['samples'])


selection = load(FINALS / 'selection.json')
inputs = {name: digest(FINALS / name) for name in
          ['selection.json', 'report.md', 'same-api-exact.csv', 'counts-only-pair.csv']}
assert selection['serverSha256'] == SERVER
results = {}
identities = {}
sdk_sets = []
for arm, evidence in {'baseline': selection['baseline'], **selection['evidence']}.items():
    result = load(evidence['result'])
    expected = evidence.get('resultSha256', evidence.get('sha256'))
    assert digest(evidence['result']) == expected
    assert result['wasmSha256'] == evidence['wasmSha256']
    assert result['status'] == 'PASS'
    assert result['session']['binarySha256'] == SERVER
    assert result['config'] == {'users': '10000', 'categories': '64', 'topics': '10000',
                                'posts': '100000', 'likes': '300000'}
    assert (result['ordinarySamples'], result['heavySamples']) == (64, 16)
    rr = rows(result)
    assert len(rr) == 29
    for name, row in rr.items():
        if row.get('semanticStatus') == 'skipped' or row.get('samples') == 0:
            assert arm in ['counts4', 'bloom'] and name == 'like-remove'
            continue
        count = 32 if name in ['dashboard', 'mixed-discussion'] else 16 if name in [
            'content-audit', 'topic-reconciliation', 'author-rollup'] else 64
        assert row['samples'] == count, (arm, name, row['samples'])
        close(row['meanInstructions'], int(row['instructions']) / count, (arm, name, 'mean'))
        if 'groups' in row:
            assert row['publicCalls'] == count * 5
            assert sum(int(v['instructions']) for k, v in row['groups'].items()
                       if k in ['replicated', 'query']) == int(row['instructions'])
            close(row['meanInstructionsPerPublicCall'], int(row['instructions']) / (count * 5), name)
        if name != 'mixed-discussion' or arm != 'baseline':
            close(row['meanHeapPageInstructions'], heap(row), (arm, name, 'heap'))
    results[arm] = result
    identities[arm] = {'resultSha256': expected, 'wasmSha256': result['wasmSha256'],
                       'node': result['session']['node'], 'picPackage': result['session']['picPackage']}
    if arm != 'baseline':
        for path_key, hash_key in [('artifactManifest', 'artifactManifestSha256'),
                                   ('canonicalSourceArchive', 'canonicalSourceArchiveSha256'),
                                   ('hostSourceArchive', 'hostSourceArchiveSha256')]:
            assert digest(evidence[path_key]) == evidence[hash_key], (arm, path_key)
        manifest = load(evidence['artifactManifest'])
        assert manifest['sourceUnchangedDuringBuild'] is True
        assert manifest['wasmSha256'] == result['wasmSha256']
        assert manifest['features'] == result['features']
        sdk_sets.append({x['path']: (x['bytes'], x['sha256']) for x in manifest['sources']
                         if '/apps-latest-20261022/sdk/' in x['path']})
        assert result['ordinary']['upgrade']['statePreserved'] is True
        assert result['heavy']['upgrade']['statePreserved'] is True
        assert result['postCapabilitiesUpgrade']['statePreserved'] is True
        assert result['postCapabilitiesUpgrade']['custom']['hotPost']['usersChecked'] == 64
        assert result['postCapabilitiesUpgrade']['custom']['hotPost']['allRetriesUncounted'] is True
        assert result['rollback']['passed'] is True
        assert result['rollback']['reply']['passed'] is True
        assert result['rollback']['like']['passed'] is True
assert all(x == sdk_sets[0] for x in sdk_sets) and len(sdk_sets[0]) == 426

base, exact, counts, bloom = [rows(results[x]) for x in ['baseline', 'exact', 'counts4', 'bloom']]
for name in base:
    assert base[name]['responseDigest'] == exact[name]['responseDigest'], name
    for key in ['work', 'windows', 'limit']:
        if key in base[name]:
            assert base[name][key] == exact[name][key], (name, key)
for suite in ['ordinary', 'heavy']:
    assert results['baseline'][suite]['benchmark']['finalStats'] == results['exact'][suite]['benchmark']['finalStats']
assert results['baseline']['populationVerification'] == results['exact']['populationVerification']

exact_csv = list(csv.DictReader(data(FINALS / 'same-api-exact.csv').decode().splitlines()))
for row in exact_csv:
    name = row['method']
    close(row['baselineCompleteMeanInstructions'], base[name]['meanInstructions'], name)
    close(row['candidateCompleteMeanInstructions'], exact[name]['meanInstructions'], name)
    close(row['baselineHeapFeeMeanInstructions'], heap(base[name]), name)
    close(row['candidateHeapFeeMeanInstructions'], heap(exact[name]), name)
    close(row['completeDeltaPercent'], (exact[name]['meanInstructions'] / base[name]['meanInstructions'] - 1) * 100, name)
    assert row['exactResponseDigestMatched'] == 'True'
    assert int(row['samples']) == exact[name]['samples']
    assert int(row['publicCalls']) == int(row['samples']) * (5 if name == 'mixed-discussion' else 1)
counts_csv = list(csv.DictReader(data(FINALS / 'counts-only-pair.csv').decode().splitlines()))
for row in counts_csv:
    if row['status'] == 'SKIPPED':
        assert row['method'] == 'like-remove'
        continue
    name = row['method']
    for label, rr in [('counts4', counts), ('bloom', bloom)]:
        close(row[label + 'CompleteMeanInstructions'], rr[name]['meanInstructions'], name)
        close(row[label + 'HeapFeeMeanInstructions'], heap(rr[name]), name)
    close(row['bloomCompleteDeltaPercent'], (bloom[name]['meanInstructions'] / counts[name]['meanInstructions'] - 1) * 100, name)
    assert row['sameWorkAsOriginalFullApi'] == 'False'
    assert (row['completeResponseDigestsEqual'] == 'True') == (counts[name]['responseDigest'] == bloom[name]['responseDigest'])

hot = {}
for arm in ['exact', 'counts4', 'bloom']:
    hot[arm] = {}
    for phase in results[arm]['capabilities']['phases']:
        assert phase['samples'] == 64
        hot[arm][phase['name']] = sum(int(v['instructions']) for k, v in phase['summary']['groups'].items()
                                      if k in ['replicated', 'query']) / 64
for phase in hot['counts4']:
    hot['bloom'][phase + '-delta-percent-vs-counts4'] = (hot['bloom'][phase] / hot['counts4'][phase] - 1) * 100
capacities = {arm: int(r['populated']['status']['memory_metrics']['wasm_memory_size']) / 2**20
              for arm, r in results.items()}
summary = {
    'status': 'PASS', 'inputHashes': inputs, 'identities': identities,
    'sdkInputCount': len(sdk_sets[0]), 'exactMethods': len(exact_csv),
    'exactLower': sum(exact[n]['meanInstructions'] < base[n]['meanInstructions'] for n in base),
    'exactTied': sum(exact[n]['meanInstructions'] == base[n]['meanInstructions'] for n in base),
    'exactRegressions': {n: (exact[n]['meanInstructions'] / base[n]['meanInstructions'] - 1) * 100
                         for n in base if exact[n]['meanInstructions'] > base[n]['meanInstructions']},
    'heapCapacityMiB': capacities,
    'mixedHeapFeePerInteraction': {n: heap(rows(r)['mixed-discussion']) for n, r in results.items()},
    'hot64': hot,
    'bloomSeedOracle': results['bloom']['populationVerification']['likeOracle'],
    'qualificationScope': 'Same-code KEEP plus sampled large-state, hot64 and real reply/like trap checks; not schema conversion or exhaustive large-state proof.',
}
(OUT / 'independent-finalists.json').write_text(json.dumps(summary, indent=2) + '\n')
print(json.dumps({k: v for k, v in summary.items() if k not in ['identities', 'bloomSeedOracle', 'inputHashes']}, indent=2))
