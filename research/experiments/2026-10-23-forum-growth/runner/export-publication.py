#!/usr/bin/env python3
"""Export bounded, portable ledgers; never archive external source trees."""
import csv
import gzip
import hashlib
import json
import re
import shutil
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = HERE.parent
ROOT = BASE.parents[1]
OUT = HERE / 'publication' / 'experiment'
OUT.mkdir(parents=True, exist_ok=True)
files = {}
traces = set()
omitted = {}
result_sets = {}


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def encoded(value):
    return (json.dumps(value, sort_keys=True, separators=(',', ':')) + '\n').encode()


def write(name, raw):
    path = OUT / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(raw)
    return path


def retain(path, name=None, compress=True):
    path = Path(path)
    if not path.exists():
        return None
    raw = path.read_bytes()
    name = name or str(path.relative_to(BASE))
    if compress and not name.endswith('.gz'):
        name += '.gz'
        stored = gzip.compress(raw, mtime=0)
    else:
        stored = raw
    write(name, stored)
    files[str(path)] = {'stored': name, 'bytes': len(raw), 'sha256': sha(raw),
                        'encoding': 'gzip' if stored is not raw else 'literal'}
    return json.loads(raw) if path.suffix == '.json' else None


def collect(value):
    if isinstance(value, list):
        for item in value:
            collect(item)
    elif isinstance(value, dict):
        for key, item in value.items():
            if key == 'tracePath' and isinstance(item, str):
                path = Path(item)
                if path.exists():
                    if '/profile-' in item:
                        raw = path.read_bytes()
                        omitted[item] = {'bytes': len(raw), 'sha256': sha(raw),
                                         'reason': 'Full profiling trace/dictionaries omitted; result retains exact cost and attribution-completeness flags.'}
                    else:
                        traces.add(item)
            elif key not in {'host', 'provenance', 'artifact', 'primaryArtifact', 'diagnosticArtifact', 'rejectedArtifact'}:
                collect(item)


forum_paths = {
    'baseline-small': HERE / 'baseline-small-02/results.json',
    'selected-small': HERE / 'candidate-small-03/results.json',
    'baseline-large': HERE / 'baseline-large-01/results.json',
    'selected-large': HERE / 'candidate-large-03/results.json',
    'report-baseline': HERE / 'report-growth-baseline-01/result.json',
    'report-selected': HERE / 'report-growth-candidate-03/result.json',
    'rejected-chunks-small': HERE / 'candidate-small-01/results.json',
    'rejected-chunks-report': HERE / 'report-growth-candidate-01/result.json',
    'rejected-packing-small': HERE / 'candidate-small-02/results.json',
    'rejected-packing-large': HERE / 'candidate-large-02/results.json',
    'rejected-packing-report': HERE / 'report-growth-candidate-02/result.json',
}
for name, path in forum_paths.items():
    value = retain(path, f'forum/{name}.json')
    if value:
        result_sets[name] = {'stored': f'forum/{name}.json.gz', 'original': str(path), 'status': value['status']}
        # The losing variant primary ledger is useful for fee attribution too.
        collect(value)

cohorts = json.loads((HERE / 'all-primary-cohorts.json').read_text())
retain(HERE / 'all-primary-cohorts.json', 'minima/cohorts.json')
audit_path = BASE / 'minima-results/all-family-independent-audit.json'
audit = retain(audit_path, 'minima/independent-audit.json')
retain(BASE / 'minima-results/all-family-independent-audit.csv', 'minima.csv', False)
for row in audit['rows']:
    traces.add(row['rawBefore']['path'])
    traces.add(row['rawAfter']['path'])

# Keep exact result/error/oracle snapshots. Raw strict failures stay failures.
suite_paths = set()
def paths_in(value):
    if isinstance(value, dict):
        for item in value.values():
            paths_in(item)
    elif isinstance(value, list):
        for item in value:
            paths_in(item)
    elif isinstance(value, str) and value.endswith(('/results.json', '/result.json', '/failure.json')):
        path = Path(value)
        if path.is_file():
            suite_paths.add(path)
paths_in(cohorts)
paths_in(audit['suites'])
suite_paths.update(HERE.glob('candidate-gate/*/failure.json'))
for number, path in enumerate(sorted(suite_paths)):
    value = retain(path, f'minima/results/{number:02d}-{path.parent.name}-{path.name}')
    if value:
        collect(value)

manifest_paths = set()
for folder in ['artifacts-baseline-final', 'artifacts-candidate-01', 'artifacts-candidate-02', 'artifacts-candidate-03']:
    manifest_paths.update((HERE / folder).glob('*.manifest.json'))
manifest_paths.update((HERE / 'fixtures-candidate').glob('*/*.manifest.json'))
control = ROOT / 'playground/forum-useful-20261022/harness/fixtures-qualified'
manifest_paths.update(control.glob('*/*.manifest.json'))
manifests = []
for number, path in enumerate(sorted(manifest_paths)):
    name = f'manifests/{number:02d}-{path.parent.name}.json'
    value = retain(path, name)
    manifests.append({'stored': name + '.gz', 'original': str(path), 'commit': value['commit'],
                      'wasmSha256': value['wasmSha256'], 'sourceFiles': len(value['sources'])})
    for output in value['outputs']:
        name = output['path']
        if name.endswith(('.source-before.json', '.build.json', '.toolchain.txt', '.inspect.json', '.memory.json', '.wire.json', '.metadata.json.gz')):
            retain(name, f'manifests/{number:02d}-' + Path(name).name)
        else:
            omitted[name] = {**output, 'reason': 'Artifact/helper/debug/full source archive omitted; canonical manifest retains its original hash.'}

# Exact feature, host and changed SDK text is small; every other local source
# remains identified in canonical inventories rather than a full source archive.
app = BASE / 'app'
source_rows = []
for revision in ['98c2773811655e721bf55aac9c672b1a5f17670e', 'bf45d776f9b3b8949b8db31f2d17c40b8f5fea49']:
    names = subprocess.check_output(['git', 'ls-tree', '-r', '--name-only', revision, '--',
                                    'bench/forum-analytics', 'bench/minima/measurement.mjs', 'bench/minima/pic-http.mjs'], cwd=app, text=True).splitlines()
    changed = subprocess.check_output(['git', 'diff', '--name-only', '98c27738', 'bf45d776', '--', 'ver1/crates/cdk-rsx-collections-minima'], cwd=app, text=True).splitlines()
    for name in sorted(set(names + changed)):
        if not name.endswith(('.rs', '.mjs', '.toml', '.lock', '.md')):
            continue
        assert Path(name).name != 'game_of_compute_and_memory.md'
        raw = subprocess.check_output(['git', 'show', f'{revision}:{name}'], cwd=app)
        source_rows.append({'commit': revision, 'path': name, 'bytes': len(raw), 'sha256': sha(raw), 'text': raw.decode()})
write('local-source.json.gz', gzip.compress(encoded(source_rows), mtime=0))

receipts = [
    'SDK-ACCEPTANCE.json', 'APP-ACCEPTANCE.json', 'baseline-established.json', 'baseline-freeze.json',
    'host-environment.json', 'host-selftest.json', 'minima-qualified-control-source-match.json',
    'chunk-rejection.json', 'packing-rejection.json', 'owned-session-final.json', 'leases.jsonl',
    'continuation-reuse.json', 'app-native-baseline-03.log', 'app-final-native.log',
    'app-baseline-metadata.json', 'app-final-metadata.json', 'build-baseline-final.log', 'build-candidate-03.log',
    'app-native-baseline-01.log', 'app-native-baseline-02.log', 'baseline-small-01.log',
    'build-core-candidate.log', 'build-core-candidate-02.log',
]
for name in receipts:
    retain(HERE / name, f'receipts/{name}')
retain(HERE / 'baseline-small-01/failure.json', 'receipts/baseline-small-01-failure.json')
for name in ['native-verification.json', 'candidate-full-native.log', 'baseline-native.log', 'freeze.json',
             'CMS-OFFSET-PROOF.md', 'core-cms-emitted-comparison.json', 'app-source-artifact-audit.json',
             'baseline-final-cms-emitted.json', 'candidate-final-cms-emitted.json', 'audit-families.py',
             'app-final-source-artifact-audit.json', 'audit-final-app.py', 'SDK-ACCEPTANCE.md', 'SDK-ACCEPTANCE-RECEIPT.json',
             'APP-FINAL-ACCEPTANCE.md', 'APP-FINAL-ACCEPTANCE.json', 'app-final-run-audit.json', 'app-final-run-audit.csv',
             'audit-final-app-runs.py', 'APP-FINAL-ACCEPTANCE-RECEIPT.json']:
    retain(BASE / 'minima-results' / name, f'minima/{name}')
retain(BASE / 'selected-main-committed-source-identity.json', 'receipts/selected-main-committed-source-identity.json')
for name in ['batches-primary-independent-review.json', 'operations-primary-independent-review.json',
             'selected-feature-source-review.json', 'selected-small-independent-review.json',
             'selected-large-independent-review.json', 'selected-report-growth-independent-review.json',
             'final-report-table-review.json', 'review-final-tables.py',
             'small-selected-independent-cost-review.json', 'large-selected-independent-cost-review.json',
             'report-growth-selected-independent-cost-review.json']:
    retain(BASE / 'rrt-ic' / name, f'reviews/{name}')
for name in ['CHUNK-RESULT.md', 'PACKED-MAP-RESULT.md']:
    path = BASE / 'moderation' / name
    if path.exists():
        retain(path, f'rejected/{name}.original')
        def portable_link(match):
            target = (path.parent / match.group(1)).resolve()
            stored = files.get(str(target), {}).get('stored')
            if stored:
                return '](' + '../' + stored + ')'
            if str(target) in traces:
                return '](../execution-ledgers.jsonl.gz)'
            return '](../INDEX.json)'
        text = re.sub(r'\]\((\.\./harness/[^)]+)\)', portable_link, path.read_text())
        text += '\nLinks above point to retained portable results/manifests or projected execution ledgers. Original author bytes and original local evidence identities remain in INDEX.json.\n'
        write(f'rejected/{name}', text.encode())
for name in ['compare-forum.py', 'compare-report-growth.py', 'report-growth.mjs', 'continue-primary.mjs',
             'qualify-batches-primary.mjs', 'qualify-operations-primary.mjs', 'export-publication.py', 'write-report.py']:
    retain(HERE / name, f'runner/{name}', False)
retain(HERE / 'verify-publication.py', 'verify.py', False)
for path in sorted((HERE / 'rejected-patches').glob('*.patch')):
    retain(path, f'rejected/{path.name}', False)

# Project only complete execution/cost/page metadata. No physical stack maps,
# instruction attribution, source dictionaries or imported registry contents.
ledger_path = OUT / 'execution-ledgers.jsonl.gz'
ledger_counts = {'traces': 0, 'executions': 0, 'originalCompressedBytes': 0}
if '--reuse-ledger' in sys.argv:
    # A metadata refresh can reuse an already verified projection only after
    # rechecking its entire original path set and every original trace hash.
    found = set()
    with gzip.open(ledger_path, 'rt') as stream:
        for line in stream:
            record = json.loads(line)
            identity = record['original']
            name = identity['path']
            assert name not in found
            raw = Path(name).read_bytes()
            assert len(raw) == identity['bytes'] and sha(raw) == identity['sha256']
            found.add(name)
            ledger_counts['traces'] += 1
            ledger_counts['executions'] += len(record['projection']['executions'])
            ledger_counts['originalCompressedBytes'] += len(raw)
    assert found == traces
else:
    with gzip.GzipFile(filename='', mode='wb', fileobj=ledger_path.open('wb'), mtime=0) as stream:
        for name in sorted(traces):
            path = Path(name)
            raw = path.read_bytes()
            value = json.loads(gzip.decompress(raw))
            assert value['truncated'] is False
            assert int(value['dropped_executions']) == int(value['dropped_instructions']) == 0
            executions = [{k: item for k, item in row.items() if k != 'instruction_profile'} for row in value['executions']]
            projection = {key: value[key] for key in ['format_version', 'server_binary_hash', 'trace_generation', 'truncated',
                          'dropped_executions', 'dropped_instructions', 'dropped_instructions_incomplete', 'wasm_page_size']}
            projection['executions'] = executions
            projection['chargeRulesSha256'] = sha(encoded(value['charge_rules']))
            charge_name = 'charge-rules/' + projection['chargeRulesSha256'] + '.json.gz'
            if not (OUT / charge_name).exists():
                write(charge_name, gzip.compress(encoded(value['charge_rules']), mtime=0))
            record = {'original': {'path': name, 'bytes': len(raw), 'sha256': sha(raw)}, 'projection': projection}
            stream.write(encoded(record))
            ledger_counts['traces'] += 1
            ledger_counts['executions'] += len(executions)
            ledger_counts['originalCompressedBytes'] += len(raw)

comparisons = {}
for folder in ['comparison-small', 'comparison-large', 'comparison-report-growth',
               'comparison-small-chunk', 'comparison-report-growth-chunk',
               'comparison-small-packed', 'comparison-large-packed', 'comparison-report-growth-packed']:
    for path in sorted((HERE / folder).glob('*')):
        if path.is_file():
            retain(path, f'comparisons/{folder}/{path.name}', not path.suffix in {'.csv', '.md'})
            if path.name == 'comparison.json':
                comparisons[folder] = json.loads(path.read_text())

columns = ['fixture', 'scenario', 'profile', 'samples', 'calls', 'beforeInstructions', 'afterInstructions',
           'instructionDelta', 'percent', 'beforeHeapFees', 'afterHeapFees', 'heapFeeDelta',
           'beforeHostP50Millis', 'afterHostP50Millis', 'beforeHostP95Millis', 'afterHostP95Millis',
           'beforeHostMaxMillis', 'afterHostMaxMillis']
with (OUT / 'forum.csv').open('w', newline='') as stream:
    writer = csv.DictWriter(stream, fieldnames=columns)
    writer.writeheader()
    for fixture in ['small', 'large']:
        value = comparisons.get('comparison-' + fixture)
        if not value:
            continue
        for row in value['rows']:
            cost, fees = row['instructions'], row['heapPageFees']
            writer.writerow(dict(zip(columns, [fixture, row['label'], row['profile'], row['samples'], row['calls'],
                cost['before'], cost['after'], cost['difference'], cost['percent'], fees['before'], fees['after'], fees['difference'],
                row['latencyMillisBefore']['p50'], row['latencyMillisAfter']['p50'],
                row['latencyMillisBefore']['p95'], row['latencyMillisAfter']['p95'],
                row['latencyMillisBefore']['max'], row['latencyMillisAfter']['max']])))
with (OUT / 'functions.csv').open('w', newline='') as stream:
    writer = csv.writer(stream)
    writer.writerow(['fixture', 'workflow', 'function', 'calls', 'beforeInstructions', 'afterInstructions', 'percent', 'beforeHeapFees', 'afterHeapFees'])
    for fixture in ['small', 'large']:
        for row in comparisons.get('comparison-' + fixture, {}).get('rows', []):
            for name, function in row['functions'].items():
                writer.writerow([fixture, row['label'], name, function['calls'], function['instructions']['before'],
                    function['instructions']['after'], function['instructions']['percent'], function['pageFees']['before'], function['pageFees']['after']])

rrt = BASE / 'rrt-ic/publication'
if rrt.exists():
    shutil.copytree(rrt, OUT / 'rrt', dirs_exist_ok=True)

index = {'format': 'forum-growth-compact-evidence-v1',
         'status': 'COMPLETE' if 'selected-large' in result_sets and (HERE / 'APP-ACCEPTANCE.json').exists() else 'DRAFT_PENDING_FINAL_QUALIFICATION',
         'scope': 'Exact original results/manifests/local selected source text plus complete execution metadata projections. Original full trace hashes are identities, not reconstructibility claims.',
         'results': result_sets, 'files': files, 'manifests': manifests, 'ledger': ledger_counts, 'omitted': omitted,
         'omissions': ['Wasm/tool executables and complete source archives are not copied.',
                       'External registry/toolchain source bytes remain omitted with canonical input hashes.',
                       'Full physical profile traces, stack/origin maps and runtime dictionaries remain omitted.',
                       'Batches: two remaining profiles/final guest layout NOT_RUN after strict failure.',
                       'Operations: five remaining profiles/final capacity observer NOT_RUN after strict failure.',
                       'Only noop-32-fresh lacks a saved business response.']}
write('INDEX.json', json.dumps(index, indent=2).encode() + b'\n')
write('README.md', b'''# Forum growth evidence, 23 October 2026

Run `python3 verify.py` here. `forum.csv` includes all Small/Large rows and host
wall times; `functions.csv` separates constituent calls. `minima.csv` contains
all596 primary cases. `INDEX.json` binds original paths/hashes to retained files.

Execution ledgers preserve complete execution, instruction, access/dirty ranges,
attempt/disposition and module identities. They omit attribution dictionaries and
cannot reconstruct original raw trace bytes. Original raw SHA256 values remain.
Exact result JSON retains business replies, oracle/accuracy checks, bounds and
actual trap/KEEP stages. Six profiling rows are separate diagnostics.
Function CSV means mirror the host's display of at most six fractional digits;
repeating means may be truncated. Exact integer function totals and call counts
remain in the retained result JSON. Whole-workflow primary means are exact.

Raw strict profiler failures remain FAIL; derived batches/operations qualify only
completed primary rows. Unexecuted diagnostics/final observers are NOT_RUN.
External source archives, executables and full profiler stacks are omitted with
canonical hashes. Local feature/host/changed SDK text and complete inventories
remain. Rejected notes retain their original local evidence paths; matching
portable results/comparisons are under forum/ and comparisons/. The rrt/ packet
has its own verifier and exact unchanged-control/source-closure qualification.
''')
inventory = []
for path in sorted(OUT.rglob('*')):
    if path.is_file() and path.name != 'FILES.json':
        raw = path.read_bytes()
        inventory.append({'path': str(path.relative_to(OUT)), 'bytes': len(raw), 'sha256': sha(raw)})
write('FILES.json', json.dumps(inventory, indent=2).encode() + b'\n')
print(json.dumps({'status': index['status'], 'files': len(inventory), 'ledger': ledger_counts,
                  'storedBytes': sum(row['bytes'] for row in inventory), 'output': str(OUT)}, indent=2))
