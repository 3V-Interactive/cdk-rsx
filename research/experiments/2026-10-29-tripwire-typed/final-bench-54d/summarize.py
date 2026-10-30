#!/usr/bin/env python3
"""Summarize the frozen final row matrix; do not alter captured artifacts/results."""
import base64, csv, gzip, hashlib, json, shutil
from pathlib import Path

MAIN = Path('/srv/shared/code/newstack')
ROOT = MAIN / 'playground/tripwire-typed-20261029/bench'
CAPTURE = Path('/dev/shm/tripwire-bench-final-20261030')
OUT = Path(__file__).resolve().parent
CODECS = ['tripwire', 'wire', 'candid']
COUNTS = [0, 1, 512, 1024, 4096]
FACTORY = 'abbdcce86346d9c03f4ea4f4bb4b898b33a18d95'
SDK = '54d7c40cd69aaa6d0c97fa84f780515a500a6c03'

def digest(path):
    raw = path.read_bytes()
    return {'path': str(path), 'bytes': len(raw), 'sha256': hashlib.sha256(raw).hexdigest()}

def save(name, data):
    (OUT / name).write_text(json.dumps(data, indent=2) + '\n')

def mean(rows, field):
    return sum(int(row[field]) for row in rows) / len(rows)

def stats(values):
    return {'samples': len(values), 'total': str(sum(values)), 'min': str(min(values)),
            'max': str(max(values)), 'meanNumerator': str(sum(values)), 'meanDenominator': len(values)}

result = json.loads((CAPTURE / 'results/result.json').read_text())
assert result['status'] == 'PASS'
assert (result['recordedPhysicalUpdates'], result['startupPhysicalUpdates'], len(result['smoke'])) == (330, 3, 60)
assert len(result['rowMatrix']) == 30
assert len(result['rows']) == 330
assert all(row['semanticEquality'] == 'PASS-full-response' and row['attemptCount'] == 1 for row in result['rows'])

artifact_info, source_maps = {}, []
for codec in CODECS:
    path = CAPTURE / 'artifacts' / codec / 'tripwire-20.manifest.json'
    manifest = json.loads(path.read_text())
    assert manifest['commit'] == FACTORY and manifest['sourceUnchangedDuringBuild']
    sources = {str(Path(row['path']).relative_to(ROOT)): (row['bytes'], row['sha256']) for row in manifest['sources']}
    assert len(sources) == 412
    assert not [p for p in sources if '/tmp/' in p or 'artifacts/' in p or p.endswith(('.wasm', '.gz', '.exe'))]
    archive_path = path.parent / 'tripwire-20.source-archive.json.gz'
    archive = json.loads(gzip.decompress(archive_path.read_bytes()))
    assert archive['commit'] == FACTORY
    archived = {}
    for row in archive['files']:
        raw = base64.b64decode(row['contents_base64'], validate=True)
        raw.decode('utf8')
        assert len(raw) == row['bytes'] and hashlib.sha256(raw).hexdigest() == row['sha256']
        archived[row['path']] = (row['bytes'], row['sha256'])
    assert archived == sources
    for row in manifest['outputs']:
        value = digest(Path(row['path']))
        assert value['bytes'] == row['bytes'] and value['sha256'] == row['sha256']
    source_maps.append(sources)
    artifact_info[codec] = {'manifest': digest(path), 'prepared_wasm_sha256': manifest['wasmSha256'],
        'features': manifest['features'], 'source_files': len(sources), 'outputs_checked': len(manifest['outputs']),
        'source_archive': digest(archive_path)}
    shutil.copyfile(path, OUT / f'artifact-{codec}.manifest.json')
assert source_maps[0] == source_maps[1] == source_maps[2]

raw_index = []
for row in result['rows']:
    trace_path, receipt_path = Path(row['tracePath']), Path(row['traceReceiptPath'])
    receipt = json.loads(receipt_path.read_text())
    trace_gzip = trace_path.read_bytes()
    raw = gzip.decompress(trace_gzip)
    assert hashlib.sha256(trace_gzip).hexdigest() == receipt['gzipSha256']
    assert hashlib.sha256(raw).hexdigest() == row['rawTrace']['sha256'] == receipt['rawSha256']
    assert len(raw) == row['rawTrace']['bytes'] == receipt['rawBytes']
    assert receipt['callError'] is None
    assert str(int(receipt['beforeCycles']) - int(receipt['afterCycles'])) == row['cycleDebit']
    summary = receipt['summary']
    assert not summary['truncated'] and summary['instructionTotalsComplete'] and summary['memoryDetailsComplete']
    assert summary['observedExecutions'] == 1 and summary['missingExecutionRows'] == 0
    group = summary['groups']['replicated']
    assert group['instructions'] == row['instructions'] and group['pageAccessInstructions'] == row['heapPageFees']
    assert group['committed'] == 1 and group['aborted'] == 0 and group['discarded'] == 0
    assert int(row['heapPageFees']) == 80000 * (int(row['accessedHeapRegions']) + int(row['dirtyHeapRegions']))
    raw_index.append({'phase': row['phase'], 'method': row['method'], 'codec': row['codec'],
        'rowCount': row.get('rowCount'), 'repetition': row['repetition'], 'numericBoundary': row['numericBoundary'],
        'request': row['request'], 'reply': row['reply'], 'trace': digest(trace_path),
        'raw_trace': row['rawTrace'], 'receipt': digest(receipt_path)})
save('raw-trace-index.json', raw_index)

matrix = []
table = []
for method in ['case13', 'case14']:
    for count in COUNTS:
        selected = {codec: [r for r in result['rows'] if r['phase'] == 'row-matrix' and r['method'] == method and r['rowCount'] == count and r['codec'] == codec] for codec in CODECS}
        assert all(len(rows) == 9 and len({r['numericBoundary'] for r in rows}) == 9 for rows in selected.values())
        measures = {}
        for codec, rows in selected.items():
            measures[codec] = {k: stats([int(r[k]) for r in rows]) for k in ['instructions','heapPageFees','accessPageFees','dirtyPageFees','accessedHeapRegions','dirtyHeapRegions','requestBytes','replyBytes','cycleDebit']}
            measures[codec]['nonPageInstructions'] = stats([int(r['instructions']) - int(r['heapPageFees']) for r in rows])
        comparisons = {control: {k: 100 * (mean(selected['tripwire'], k) / mean(selected[control], k) - 1)
            for k in ['instructions', 'cycleDebit']} for control in ['wire', 'candid']}
        matrix.append({'method': method, 'rowCount': count, 'variants': 9, 'measurements': measures, 'tripwirePercentDifferenceFrom': comparisons})
        row = {'method': method, 'rows': count, 'variants': 9}
        for codec, rows in selected.items():
            for field in ['instructions','heapPageFees','requestBytes','replyBytes','cycleDebit']:
                row[codec + '_' + field + '_mean'] = round(mean(rows, field), 6)
            row[codec + '_instructions_min'] = min(int(r['instructions']) for r in rows)
            row[codec + '_instructions_max'] = max(int(r['instructions']) for r in rows)
        for control in ['wire', 'candid']:
            for field in ['instructions','cycleDebit']:
                row['tripwire_vs_' + control + '_' + field + '_percent'] = round(comparisons[control][field], 6)
        table.append(row)
save('matrix-summary.json', matrix)
with (OUT / 'matrix-table.csv').open('w', newline='') as stream:
    writer = csv.DictWriter(stream, fieldnames=list(table[0])); writer.writeheader(); writer.writerows(table)
for name in ['artifacts.json', 'layout.json', 'order.json', 'sources.json', 'startup.json']:
    shutil.copyfile(CAPTURE / 'results' / name, OUT / name)
save('smoke-results.json', result['smoke'])

receipts = [json.loads((OUT / (name + '.receipt.json')).read_text()) for name in ['canonical-tripwire','canonical-wire','canonical-candid','native-layout','host-fresh-layout','actual-ic-row-matrix']]
assert all(r['exit_code'] == 0 and r['source_unchanged_during_command'] for r in receipts)
before = json.loads((OUT / 'canonical-tripwire.source-before.json').read_text())
assert before['factory_head'] == FACTORY and before['sdk_head'] == SDK
prior_layout = Path('/dev/shm/tripwire-typed-bench-20261029/layouts/20.json')
assert prior_layout.read_bytes() == (CAPTURE / 'layout.json').read_bytes()
qualification = {
    'status': 'PASS', 'factory_commit': FACTORY, 'sdk_commit': SDK, 'source_root': str(ROOT),
    'guest_protocol_source_unchanged_since': '96d20d0b5ff002bcd2aa959f0c774b538f5fea9d',
    'host_schedule_commit': 'bc9b079f',
    'source_changes_after_96': 'Host-only matrix schedule/oracle/docs and SDK gitlink. No guest protocol Rust changes.',
    'canonical_artifacts': artifact_info, 'all_three_relative_source_path_hash_length_maps_identical': True,
    'archive_contents_checked': '412 exact UTF-8 source files in each archive; no package tmp, artifact, binary or gzip source inputs.',
    'native_layout': digest(CAPTURE / 'layout.json'), 'layout_identical_to_qualified_b8': True,
    'gates': receipts, 'recorded_physical_updates': 330, 'excluded_startup_updates': 3,
    'smoke': {'logical_methods': 20, 'codecs': 3, 'physical_updates': 60, 'full_response_oracles': 'PASS'},
    'matrix': {'methods': ['case13','case14'], 'row_counts': COUNTS, 'variants_per_count': 9, 'codecs': 3, 'physical_updates': 270,
        'values': 'Nine full-domain nonce boundaries, each varying every record word with the frozen rowValueRecipe; no single favorable nonce.',
        'business': 'case13 consumes every row and sums/hash-checks all four u64 words; case14 selects count and accepts <=1024 or rejects 4096.'},
    'raw_trace_checks': {'traces': len(raw_index), 'hashes': 'gzip, raw JSON and adjacent receipt checked', 'physical_attempts_per_update': 1,
        'complete_instruction_and_memory_details': True, 'committed_updates': 330, 'page_fee_identity': '80000 * (accessedHeapRegions + dirtyHeapRegions)',
        'cycle_debit_identity': 'beforeCycles - afterCycles'},
    'raw_result': digest(CAPTURE / 'results/result.json'),
    'tradeoffs': [
        'case13 full consume: mean Tripwire whole-call instructions vs Wire are -26.432% at512 rows, +4.227% at1024 and +43.723% at4096.',
        'case13 at4096: 3,769,887 Tripwire instructions vs2,623,030.556 Wire and2,959,566 Candid; Tripwire cycles +0.840% vs Wire and+0.567% vs Candid.',
        'case13 at1024/4096: Tripwire page instructions stay160k vs Wire640k/1.12M, but per-record typed field access costs exceed the packed-buffer loop savings.',
        'case14 count-only/reject: Tripwire165,046 whole-call instructions at1..4096 rows; vs Wire -75.791%/-76.881%/-88.130% at512/1024/4096.',
        'Tripwire request bytes are12+32N with24-byte case13 and17-byte case14 replies. Wire uses nonce varint plus packed-byte DTO; payload/scenario bytes are logically matched, framed byte lengths differ.'
    ],
    'scope': 'Whole replicated update instructions, including admission/decoding/business/reply/cleanup/page charges, plus actual cycle debit. No body-counter subtraction, empty-image size experiment, additional warmups, or broad performance-win claim. Separate three codec images at the same frozen source/SDK. Wire/Candid consume packed byte rows; Tripwire uses typed List<Row,4096> views.',
    'followup_only': 'A caller-provided coalesced row buffer may reduce large full-scan costs; it was not implemented or benchmarked in this qualification.',
    'source_guards': 'All canonical builds, fresh native layout, host selftest and actual IC command before/after snapshots identical.',
    'owned_private_server_cleanup': 'Runner completed finally shutdown; short CDK_RSX_BENCH_TMPDIR state root is empty.',
    'previous_native_source_gates': 'Qualified96d20d0b/b8:28 native tests,12 host tests,161 exact typed packet checks/14 corruptions. Final SDK54 adds inline attributes only; fresh final native layout is byte-identical.'
}
save('qualification.json', qualification)
print(json.dumps({'status':'PASS','source_files_per_codec':412,'updates':330,'raw_traces_checked':len(raw_index)}, indent=2))
