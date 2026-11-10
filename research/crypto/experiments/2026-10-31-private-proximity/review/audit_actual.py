#!/usr/bin/env python3
"""Read-only complete proximity IC evidence audit. Writes only this review dir."""
import collections
import csv
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys

sys.dont_write_bytecode = True
ROOT = Path('/srv/shared/code/newstack')
BASE = ROOT / 'playground/private-proximity-20261031'
HERE = Path(__file__).resolve().parent
LOS_HELPER = ROOT / 'crypto/research/experiments/2026-10-31-private-los/review/audit_actual.py'
FEATURES = ['aes-narrow', 'aes-simd', 'prg-query-batch', 'prg-simd', 'prg-xof4']
PROGRAMS = {'equality8', 'proximity1', 'proximity2', 'proximity4'}
STAGES = ('randomness', 'garble', 'evaluate', 'serialize', 'parse')
UNMEASURED = ('actual_ot_cost', 'generated_ot_count', 'check_ot_count', 'base_ot_count',
              'sent_payload_bytes', 'received_payload_bytes', 'rounds', 'peak_heap_bytes',
              'wall_time_median_ns', 'wall_time_p95_ns')


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    return json.loads(path.read_bytes())


def load_helpers():
    spec = importlib.util.spec_from_file_location('frozen_los_evidence_helpers', LOS_HELPER)
    los = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(los)
    trace, receipt = los.evidence_helpers()
    return los, trace, receipt


def probes(directory, native, traces, los, trace, structural):
    correct = read(directory / 'correctness.json')
    reference = native['probe']
    assert correct['status'] == 'PASS'
    assert correct['full_byte_records'] == len(correct['probes']) == 96
    covered = set()
    frame_bytes = label_bytes = 0
    counts = collections.Counter()
    for captured, case, expected in zip(correct['probes'], reference['cases'], reference['records']):
        assert captured['case'] == case
        capture = captured['capture']
        trace.compare_capture(capture, traces, 'probe')
        covered.add(capture['endpoint']['tracePath'])
        assert len(capture['reply']['records']) == 1
        actual = capture['reply']['records'][0]
        info = native['catalog'][case['program']]
        for field in ('request', 'reply', 'chosen_bob_labels'):
            value = los.exact_bytes(actual[field])
            assert value == los.exact_bytes(expected[field]), (case, field)
            if field == 'chosen_bob_labels':
                assert len(value) == info['live_bob_bits'] * 16
                label_bytes += len(value)
                continue
            frame_bytes += len(value)
            assert value[:2] == b'\x01\x00'
            assert value[2:34].hex() == info['suite_id']
            assert value[34:66] == int(native['seed']).to_bytes(8, 'little') + bytes([case['program']]) + bytes([0x6c]) * 23
            assert int.from_bytes(value[66:74], 'little') == int(case['query'])
            assert value[74:76] == (b'\x02\x00' if field == 'request' else b'\x03\x01')
            assert value[76:80] == bytes(4)
            assert int.from_bytes(value[80:84], 'little') == len(value) - 84
            assert len(value) == (info['request_payload_bytes'] + 84 if field == 'request' else 100)
        assert actual['answer'] == expected['answer']
        if info['radius'] is not None:
            a, b, r = case['alice'], case['bob'], info['radius']
            assert actual['answer'] == (abs((a & 15) - (b & 15)) <= r and abs((a >> 4) - (b >> 4)) <= r)
        if structural:
            found = actual['counts'].get('some', actual['counts'])
            wanted = {f'{party}_{kind}': info['and_count'] * hashes if kind == 'hashes' else info['and_count'] if kind == 'ands' else info['xor_count']
                      for party, hashes in (('alice', 4), ('bob', 2)) for kind in ('hashes', 'ands', 'xors')}
            assert {key: int(value) for key, value in found.items()} == wanted
            counts.update(wanted)
        else:
            assert actual['counts'] is None
    return {'status': 'PASS', 'records': 96, 'full_frame_bytes_compared': frame_bytes,
            'chosen_label_bytes_compared': label_bytes, 'structural_counts': dict(counts)}, covered


def wire_bytes(directory, artifact, records):
    runtime = directory / '.generated/wire-runtime.mjs'
    code = "import{createMethodCodec}from'" + runtime.as_uri() + "';import{readFileSync}from'node:fs';const d=JSON.parse(readFileSync(0,'utf8'));const f=JSON.parse(readFileSync(d.interface,'utf8'));const c=createMethodCodec(f.methods.find(m=>m.name==='run'),f.types);process.stdout.write(JSON.stringify(d.records.map(s=>{const r={...s.reply,checksums:s.reply.checksums.map(BigInt)};for(const k of ['prelude_instructions','body_instructions','check_instructions'])r[k]=BigInt(r[k]);return [c.encodeRequest([BigInt(s.fixture_id),s.control]).length,c.encodeResponse(r).length];})));"
    result = subprocess.run(['node', '--input-type=module', '-e', code], input=json.dumps({'interface': artifact['interfacePath'], 'records': records}).encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True)
    sizes = json.loads(result.stdout)
    assert len(sizes) == len(records)
    for record, (request, reply) in zip(records, sizes):
        assert request == record['request_bytes'] and reply == record['reply_bytes']
    return len(records)


def populations(directory, artifact, native, traces, los, trace):
    result = read(directory / 'results.json')
    assert result['status'] == 'PASS'
    assert result['rows'] == [json.loads(line) for line in (directory / 'rows.jsonl').read_text().splitlines()]
    plan = read(directory / 'plan.json')
    expected = {(p, s, n) for p in PROGRAMS for s in STAGES for n in (1, 100)}
    planned = {(row['program'], row['stage'], row['batch']): row for row in plan['rows']}
    assert set(planned) == expected and len(plan['rows']) == len(result['details']) == 40
    measured = [row for row in result['rows'] if row['status'] == 'MEASURED']
    blocked = [row for row in result['rows'] if row['status'] == 'BLOCKED']
    assert len(measured) == 80 and len(blocked) == 36 and len(result['rows']) == 116
    expected_checksums = {(row['program'], row['batch']): row for row in native['rows']}
    covered, seen = set(), set()
    setup_records = {}
    setup_ids = set()
    for detail in result['details']:
        assert detail['plan'] == planned[detail['plan']['program'], detail['plan']['stage'], detail['plan']['batch']]
        assert len(detail['staging']) == 4
        for setup in detail['staging']:
            trace.compare_capture(setup, traces, 'setup')
            covered.add(setup['endpoint']['tracePath'])
            assert setup['label'] not in setup_records and setup['reply']['fixture_id'] not in setup_ids
            setup_records[setup['label']] = setup
            setup_ids.add(setup['reply']['fixture_id'])
            assert int(setup['reply']['prepare_instructions']) <= int(setup['endpoint']['instructions'])
    assert len(setup_records) == len(setup_ids) == 160
    checksum_items = 0
    costs, differences, codec_records = [], [], []
    sample_checksums = {}
    for row in measured:
        control = row['stage'] == 'empty-harness'
        stage = row['case_id'].split('.')[-1]
        key = row['program'], stage, row['batch']
        assert key in expected and (key, control) not in seen
        seen.add((key, control))
        info = native['catalog'][row['program_id']]
        assert info['name'] == row['program']
        assert row['sample_count'] == len(row['samples']) == 2
        assert row['artifact_hash'] == artifact['wasm_sha256'] and row['source_commit'] == artifact['commit']
        assert row['artifact_features'] == artifact['features']
        assert row['suite_id'] == info['suite_id'] and row['predicate'] == info['predicate'] and row['radius'] == info['radius']
        assert row['circuit_contract'] == row['suite_name'] == info['runtime_name']
        assert row['query_count'] == (0 if control else row['batch'])
        assert row['logical_ot_count'] == (0 if control else info['live_bob_bits'] * row['batch'])
        assert row['party'] == ('Bob' if stage == 'evaluate' else 'Alice' if stage in ('randomness', 'garble') else 'local')
        assert all(row[field] is None for field in UNMEASURED)
        for field, info_field in (('declared_alice_bits', 'alice_bits'), ('declared_bob_bits', 'bob_bits'), ('live_alice_bits', 'live_alice_bits'), ('live_bob_bits', 'live_bob_bits'), ('and_count_per_query', 'and_count'), ('xor_count_per_query', 'xor_count'), ('and_depth', 'and_depth')):
            assert row[field] == info[info_field]
        for field in ('request_payload_bytes', 'reply_payload_bytes', 'request_framing_bytes', 'reply_framing_bytes'):
            assert row[field] == (None if control else info[field] * row['batch'])
        assert row['request_frame_bytes'] == (None if control else (info['request_payload_bytes'] + 84) * row['batch'])
        assert row['reply_frame_bytes'] == (None if control else 100 * row['batch'])
        for index, sample in enumerate(row['samples']):
            trace.compare_capture(sample, traces, 'run')
            covered.add(sample['endpoint']['tracePath'])
            reply, endpoint = sample['reply'], sample['endpoint']
            assert reply['control'] == control and reply['batch'] == row['batch']
            assert reply['checked_outputs'] == (0 if control else row['batch'])
            assert len(reply['checksums']) == row['batch']
            if not control:
                assert reply['checksums'] == expected_checksums[row['program'], row['batch']]['checksums']
                checksum_items += len(reply['checksums'])
            assert sum(int(reply[field]) for field in ('prelude_instructions', 'body_instructions', 'check_instructions')) <= int(endpoint['instructions'])
            assert int(endpoint['instructions']) < 40_000_000_000
            footprint = sample['footprint']
            assert footprint['active_fixture'] and not footprint['instrumentation']
            assert int(footprint['wasm_pages']) * 65536 == int(footprint['heap_capacity_bytes'])
            label = f"{row['label']}-s{index}-{'harness' if control else 'body'}"
            setup = setup_records[label]
            codec_records.append({'fixture_id': setup['reply']['fixture_id'], 'control': control,
                                  'reply': reply, 'request_bytes': sample['endpoint_wire_request_bytes'],
                                  'reply_bytes': sample['endpoint_wire_reply_bytes']})
        for field, owner, source in (('raw_cost', 'reply', 'body_instructions'), ('whole_message_cost', 'endpoint', 'instructions'), ('page_fee_cost', 'endpoint', 'pageAccessInstructions'), ('prelude_cost', 'reply', 'prelude_instructions'), ('postcheck_cost', 'reply', 'check_instructions')):
            assert row[field] == trace.middle(sample[owner][source] for sample in row['samples'])
        quotient = {'numerator': row['raw_cost'], 'denominator': str(row['batch'])}
        assert row['cost_per_operation'] == quotient
        assert row['cost_per_query'] == (None if control else quotient)
        if control:
            assert row['harness_cost'] is row['adjusted_cost'] is None
        else:
            harness = next(other for other in measured if other['benchmark'] == row['case_id'] + '.empty-harness' and other['batch'] == row['batch'])
            assert row['harness_cost'] == harness['raw_cost']
            assert int(row['adjusted_cost']) == int(row['raw_cost']) - int(harness['raw_cost'])
            costs.append({field: row[field] for field in ('program', 'stage', 'party', 'batch', 'raw_cost', 'whole_message_cost', 'page_fee_cost', 'prelude_cost', 'postcheck_cost', 'request_frame_bytes', 'reply_frame_bytes')})
            sample_checksums[key] = [sample['reply']['checksums'] for sample in row['samples']]
        changed = {field: [sample[owner][source] for sample in row['samples']]
                   for field, owner, source in (('body', 'reply', 'body_instructions'), ('prelude', 'reply', 'prelude_instructions'), ('postcheck', 'reply', 'check_instructions'), ('whole', 'endpoint', 'instructions'), ('page', 'endpoint', 'pageAccessInstructions'))}
        changed = {key: value for key, value in changed.items() if value[0] != value[1]}
        if changed:
            assert set(changed) == {'whole'} and abs(int(changed['whole'][0]) - int(changed['whole'][1])) == 45
            assert sorted(sample['endpoint_wire_request_bytes'] for sample in row['samples']) == [2, 3]
            differences.append({'case_id': row['benchmark'], 'batch': row['batch'], 'differences': changed,
                                'explanation': 'Fixture ID crosses the Wire varint byte boundary; body/prelude/postcheck/page counts match.'})
    assert len(seen) == 80 and checksum_items == 4040
    for program in PROGRAMS:
        for n in (1, 100):
            assert all(sample_checksums[program, stage, n] == sample_checksums[program, STAGES[0], n] for stage in STAGES)
    assert {(row['program'], row['query_count'], row['party']) for row in blocked} == {(p['name'], n, party) for p in native['catalog'] for n in (1, 100) for party in ('Alice', 'Bob')}
    for row in blocked:
        assert row['sample_count'] == 0 and row['logical_ot_count'] == next(p for p in native['catalog'] if p['name'] == row['program'])['live_bob_bits'] * row['query_count']
        assert all(row[field] is None for field in ('generated_ot_count', 'check_ot_count', 'base_ot_count', 'actual_ot_cost', 'raw_cost', 'whole_message_cost', 'sent_payload_bytes', 'received_payload_bytes', 'rounds'))
    noops = read(directory / 'noop.json')
    assert len(noops) == 2
    for capture in noops:
        trace.compare_capture(capture, traces, 'noop')
        covered.add(capture['endpoint']['tracePath'])
    with (directory / 'results.csv').open(newline='') as stream:
        csv_rows = list(csv.DictReader(stream))
    assert len(csv_rows) == len(result['rows'])
    for csv_row, row in zip(csv_rows, result['rows']):
        for field in ('benchmark', 'status', 'raw_cost', 'whole_message_cost', 'page_fee_cost'):
            if field in row:
                assert csv_row[field] == ('' if row[field] is None else str(row[field]))
    codec_count = wire_bytes(directory, read(directory / 'artifact.json'), codec_records)
    return {'status': 'PASS', 'populations': 40, 'measured_rows_including_controls': 80,
            'blocked_rows': 36, 'samples_per_row': 2, 'native_checksum_items_compared': checksum_items,
            'wire_requests_and_replies_reencoded': codec_count, 'sample_differences': differences,
            'results_sha256': sha(directory / 'results.json'), 'costs': costs}, covered


def main():
    los, trace, trace_receipt = load_helpers()
    native = read(BASE / 'native-reference.json')
    native_audit = read(HERE / 'native-byte-audit.json')
    generated_audit = read(HERE / 'generated-program-audit.json')
    assert native_audit['reference_sha256'] == sha(BASE / 'native-reference.json')
    assert native_audit['status'] == generated_audit['status'] == 'PASS'
    native_receipt = read(BASE / 'native-reference-receipt.json')
    runs = {}
    source_maps = {}
    for name, artifact_name, features, structural in (('selected-results', 'selected-artifact', FEATURES, False), ('counter-checks', 'counter-artifact', sorted(FEATURES + ['instrumentation']), True)):
        directory = BASE / name
        artifact, emitted, sources = los.artifact_audit(BASE / artifact_name, directory, features)
        assert hashlib.sha256(emitted.encode()).hexdigest() == generated_audit['emitted_programs_sha256']
        for relative, wanted in native_receipt['source_sha256'].items():
            path = str(ROOT / relative)
            if path in sources:
                assert sources[path]['sha256'] == wanted, path
        source_maps[name] = sources
        assert los.normalized(read(directory / 'catalog.json')) == native['catalog']
        host = read(directory / 'host-receipt.json')
        assert host['reference']['sha256'] == native_audit['reference_sha256']
        assert host['pocket_ic_sha256'] == los.PINNED_PIC and host['source']['sdk_commit'] == los.SDK
        session = trace.audit_session(directory)
        traces, summary = trace.audit_traces(directory, artifact['wasm_sha256'])
        probe_result, covered = probes(directory, native, traces, los, trace, structural)
        if structural:
            saved = read(directory / 'results.json')
            assert saved['status'] == 'PASS' and saved['performance_rows'] == []
            assert summary['trace_count'] == 96
            rows = {'status': 'PASS', 'performance_rows': 0}
        else:
            assert host['options']['samples'] == 2 and host['options']['batches'] == [1, 100]
            rows, body_covered = populations(directory, artifact, native, traces, los, trace)
            covered |= body_covered
            assert summary['trace_count'] == 418
        assert covered == set(traces)
        established = read(ROOT / 'crypto/research/experiments/2026-10-31-garbled-circuit/review/source-identities.json')['ic_source_review']['files']
        for source in established:
            assert summary['charge_rule_source_hashes'][source['path']] == source['sha256']
            assert sha(Path('/srv/shared/ic') / source['path']) == source['sha256']
        runs[name] = {'status': 'PASS', 'artifact': artifact, 'session': session,
                      'traces': summary, 'probes': probe_result, 'rows': rows}
    assert source_maps['selected-results'] == source_maps['counter-checks']
    assert runs['selected-results']['artifact']['wasm_sha256'] != runs['counter-checks']['artifact']['wasm_sha256']
    result = {'schema': 'private-proximity-independent-actual-audit-v1', 'status': 'PASS',
              'scope': 'Exact generated circuits, independent native crypto bytes, installed artifacts, complete raw IC ledgers, and stage rows; no actual IC OT/full protocol',
              'script_sha256': sha(Path(__file__)),
              'helpers': [{'path': str(LOS_HELPER), 'sha256': sha(LOS_HELPER)}, trace_receipt],
              'generated_audit_sha256': sha(HERE / 'generated-program-audit.json'),
              'native_byte_audit_sha256': sha(HERE / 'native-byte-audit.json'),
              'runs': runs,
              'limits': ['No actual IC OT, authenticated party transport, or full private protocol is measured.',
                         'The output bit is recognized only by Alice in the generic runtime; public deterministic fixtures do not qualify a deployed privacy protocol.',
                         'Body stages are separate intervals and must not be summed into a claimed measured composition.',
                         'N100 per-query costs are bulk quotients; same-image Equality8 is a different function with matching stage scope.',
                         'Whole-message and included page charges are retained; no harness/page subtraction is applied to authoritative totals.',
                         'No wall-time median/p95 or peak live heap is measured.']}
    destination = HERE / 'actual-audit.json'
    destination.write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps({'status': 'PASS', 'output': str(destination),
                      'primary_traces': runs['selected-results']['traces']['trace_count'],
                      'structural_traces': runs['counter-checks']['traces']['trace_count'],
                      'actual_populations': 40, 'checksum_items': 4040,
                      'primary_wasm_sha256': runs['selected-results']['artifact']['wasm_sha256']}))


if __name__ == '__main__':
    main()
