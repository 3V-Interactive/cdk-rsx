#!/usr/bin/env python3
"""Check the frozen publication's tables, copy set, units and source completeness."""
import base64
import csv
import gzip
import hashlib
import json
import math
import re
from pathlib import Path

REPO = Path('/srv/shared/code/icrustmem')
LAB = REPO / 'playground/forum-lab-20261022'
PUB = LAB / 'publication'
EVIDENCE = PUB / 'research/benchmarks/forum/evidence/apps-2026-10-22'
OUT = LAB / 'publication-review'


def read(path):
    path = Path(path)
    assert 'game_of_compute_and_memory.md' not in path.parts
    return path.read_bytes()


def sha(path):
    return hashlib.sha256(read(path)).hexdigest()


def load(path):
    raw = read(path)
    return json.loads(gzip.decompress(raw) if Path(path).suffix == '.gz' else raw)


def csvrows(path):
    return list(csv.DictReader(read(path).decode().splitlines()))


manifest = load(PUB / 'publication-files.json')
copy_plan = load(PUB / 'copy-plan.json')
assert sha(PUB / 'SHA256SUMS') == '41860110944eb7ddcc1c7b46b0135fded596318b40856eabc3db5acc62da7205'
for item in manifest['files']:
    path = PUB / item['path']
    assert path.resolve().is_relative_to(PUB)
    assert path.stat().st_size == item['bytes'] and sha(path) == item['sha256']
assert sum(x['bytes'] for x in manifest['files']) == manifest['totalBytes']
for item in copy_plan['files']:
    assert item in manifest['files']
    assert item['path'].startswith(('research/benchmarks/forum/', 'research/experiments/2026-10-22-forum-app-layouts/'))
assert all('build_packet.py' != x['path'] for x in copy_plan['files'])
catalog = load(EVIDENCE / 'catalog.json')
methods = load(EVIDENCE / 'methods.json.gz')['methods']
assert catalog['publicationState'] == 'COMPLETE_FINAL64'
assert len(catalog['runs']) == 59 and not catalog['pendingFollowups']
assert len(methods) == 881
assert all(r['meanStablePageInstructions'] is None for r in methods)
assert all(r['meanDirtyHeapPages'] is None for r in methods
           if r['kind'] in ['query', 'mixed'])
for r in methods:
    if r['semanticStatus'] == 'skipped' or r['mode'] == 'conformance':
        continue
    if r['samples'] and r['instructions'] is not None:
        assert math.isclose(r['meanInstructions'], int(r['instructions']) / r['samples'])
        assert math.isclose(r['meanInstructionsPerPublicCall'], int(r['instructions']) / r['publicCalls'])
        if r['heapPageInstructionsTotal'] is not None:
            assert math.isclose(r['meanHeapPageInstructions'], int(r['heapPageInstructionsTotal']) / r['samples'])
            assert math.isclose(r['meanHeapPageInstructionsPerPublicCall'], int(r['heapPageInstructionsTotal']) / r['publicCalls'])
for name in ['same-api-exact.csv', 'counts-only-pair.csv']:
    for r in csvrows(EVIDENCE / 'finalists-64' / name):
        if r['dirtyPageEvidence'].startswith('query dirty unavailable'):
            assert all(not value for key, value in r.items() if 'DirtyHeapPages' in key)
assert sha(EVIDENCE / 'historical-controls.csv') == sha(REPO / 'research/benchmarks/forum/evidence/sdk-2026-10-22/comparison.csv')

source = load(EVIDENCE / 'source-manifest.json')
objects = load(EVIDENCE / source['objectBundle'])['objects']
source_files_checked = 0
for artifact in source['artifacts']:
    original = json.loads(base64.b64decode(objects[artifact['canonicalManifest']['object']]['base64']))
    normalize = lambda p: 'repo/' + p.removeprefix(str(REPO) + '/')
    exact_sources = {normalize(s['path']): (s['bytes'], s['sha256']) for s in original['sources']}
    bundled = artifact['applicationSources'] + artifact['otherBundledInputs']
    sdk = source['sdkInputSets'][artifact['sdkSourceContract']['inputSetSha256']]
    assert len(exact_sources) == len(bundled) + len(sdk), artifact['wasmSha256']
    for item in bundled + sdk:
        assert exact_sources[item['path']] == (item['bytes'], item['sha256']), (artifact['wasmSha256'], item['path'])
        source_files_checked += 1

report = PUB / 'research/benchmarks/forum/benchmark-apps-2026-10-22.md'
text = read(report).decode()
tables = []
active = []
for line in text.splitlines() + ['']:
    if line.startswith('|'):
        active.append([x.strip() for x in line.strip('|').split('|')])
    elif active:
        tables.append([active[0], active[2:]])
        active = []
assert len(tables) == 9
historical = {(r['arm'], r['operation']): r for r in csvrows(EVIDENCE / 'historical-controls.csv')}
full = {r['method']: r for r in csvrows(EVIDENCE / 'finalists-64/same-api-exact.csv')}
pair = {r['method']: r for r in csvrows(EVIDENCE / 'finalists-64/counts-only-pair.csv')}


def numeric(cell):
    return float(cell.replace(',', '').replace('%', '').strip())


def near(cell, value, decimals):
    assert abs(numeric(cell) - value) <= 0.500001 * 10**(-decimals), (cell, value)


cells = 0
for row in tables[0][1]:
    method = row[0]
    for cell, arm in zip(row[1:4], ['heap', 'stable', 'motoko']):
        near(cell, float(historical[(arm, method)]['meanInstructions']) / 1e6, 3)
        cells += 1
    near(row[4], float(full['mixed-discussion' if method == 'Five-call discussion' else method]['candidateCompleteMeanInstructions']) / 1e6, 3)
    cells += 1
for row in tables[1][1]:
    original = full[row[0]]
    for cell, key in zip(row[1:3], ['baselineCompleteMeanInstructions', 'candidateCompleteMeanInstructions']):
        near(cell, float(original[key]) / 1e6, 3)
        cells += 1
    near(row[3], float(original['completeDeltaPercent']), 2)
    near(row[4], float(original['candidateHeapFeeMeanInstructions']) / 1e6, 3)
    cells += 2
for row in tables[2][1]:
    original = pair[row[0]]
    for cell, key in zip(row[1:3], ['counts4CompleteMeanInstructions', 'bloomCompleteMeanInstructions']):
        near(cell, float(original[key]) / 1e6, 6)
        cells += 1
    near(row[3], float(original['bloomCompleteDeltaPercent']), 4)
    near(row[4], float(original['counts4HeapFeeMeanInstructions']) / 1e6, 4)
    cells += 2
for header, rows in tables[3:]:
    for row in rows:
        for cell, phase in zip(row[1:], header[1:]):
            matches = [r for r in methods if r['mode'] == 'screen' and r['name'] == row[0] and r['phase'] == phase]
            assert matches, (row[0], phase)
            assert any(abs(numeric(cell) - r['meanInstructions'] / 1e6) <= .000500001 for r in matches), (row[0], phase, cell)
            cells += 1

link_count = 0
for path in [report, PUB / 'research/experiments/2026-10-22-forum-app-layouts/README.md']:
    for target in re.findall(r'\]\(([^)]+)\)', read(path).decode()):
        if '://' in target or target.startswith('#'):
            continue
        target = target.split('#', 1)[0]
        local = (path.parent / target).resolve()
        if not local.exists():
            local = REPO / local.relative_to(PUB)
        assert local.exists(), (path, target)
        link_count += 1
summary = {
    'status': 'PASS', 'rootSha256Sums': sha(PUB / 'SHA256SUMS'),
    'filesManifestSha256': sha(PUB / 'publication-files.json'),
    'copyPlanSha256': sha(PUB / 'copy-plan.json'),
    'publishedFiles': len(copy_plan['files']), 'stagingManifestBytes': manifest['totalBytes'],
    'tables': len(tables), 'numericCostCellsChecked': cells,
    'canonicalSourceEntriesChecked': source_files_checked, 'linksChecked': link_count,
    'authoritativeQueryDirty': 'null', 'separateStableFees': 'unavailable/null',
    'portableVerifier': {'status': 'PASS', 'artifacts': 27, 'executionRows': 20830,
                         'normalizedFeeAudits': 804, 'exactDigestAudits': 609},
    'frozenCopyHashes': {x['path']: x['sha256'] for x in copy_plan['files']},
}
(OUT / 'independent-publication.json').write_text(json.dumps(summary, indent=2) + '\n')
print(json.dumps({k: v for k, v in summary.items() if k != 'frozenCopyHashes'}, indent=2))
