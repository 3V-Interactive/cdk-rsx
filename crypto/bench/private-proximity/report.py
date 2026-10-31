#!/usr/bin/env python3
"""Render completed private-proximity IC runs into explicit fresh destinations.

Reads the existing host results and receipts; never measures, extrapolates,
curates source archives, or writes into a measured run. Frozen LOS rows are
separate-contract references. Instrumented images supply correctness only.
"""

import argparse
import csv
from datetime import date
from decimal import Decimal
import hashlib
import json
import os
from pathlib import Path


PROGRAMS = ('proximity1', 'proximity2', 'proximity4', 'equality8')
REFERENCES = ('los4', 'los16', 'los64', 'selector256')
STAGES = ('randomness', 'garble', 'evaluate', 'serialize', 'parse')
BATCHES = (1, 100)
PARTIES = {'randomness': 'Alice', 'garble': 'Alice', 'evaluate': 'Bob',
           'serialize': 'local', 'parse': 'local'}
FIELDS = {'raw_cost': ('reply', 'body_instructions'),
          'whole_message_cost': ('endpoint', 'instructions'),
          'page_fee_cost': ('endpoint', 'pageAccessInstructions'),
          'prelude_cost': ('reply', 'prelude_instructions'),
          'postcheck_cost': ('reply', 'check_instructions')}
BYTES = ('request_payload_bytes', 'reply_payload_bytes',
         'request_framing_bytes', 'reply_framing_bytes')
UNMEASURED = ('actual_ot_cost', 'generated_ot_count', 'check_ot_count',
              'base_ot_count', 'sent_payload_bytes', 'received_payload_bytes', 'rounds')
LABELS = {'proximity1': 'Proximity R1', 'proximity2': 'Proximity R2',
          'proximity4': 'Proximity R4', 'equality8': 'Generic Equality8',
          'los4': 'LOS 4', 'los16': 'LOS 16', 'los64': 'LOS 64',
          'selector256': 'Synthetic 256:1 selector'}


def need(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return json.loads(Path(path).read_text())


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def median(values):
    values = sorted(map(int, values))
    n = len(values)
    need(n > 0, 'Empty successful sample population')
    return str(values[n // 2] if n % 2 else (values[n // 2 - 1] + values[n // 2]) // 2)


def per(value, n):
    return str(Decimal(value) / n)


def fmt(value):
    return f'{Decimal(value):,.2f}'.rstrip('0').rstrip('.')


def table(headers, rows):
    return ['| ' + ' | '.join(headers) + ' |',
            '| ' + ' | '.join('---' for _ in headers) + ' |',
            *('| ' + ' | '.join(map(str, row)) + ' |' for row in rows)]


def link(path, output):
    return os.path.relpath(path, Path(output).parent).replace(os.sep, '/')


class Run:
    def __init__(self, path, structural=False):
        self.path = Path(path).resolve()
        self.artifact = read(self.path / 'artifact.json')
        self.host = read(self.path / 'host-receipt.json')
        self.data = read(self.path / 'results.json')
        self.catalog = read(self.path / 'catalog.json')
        self.checks = read(self.path / 'correctness.json')
        self.session = read(self.path / 'session/receipt.json')
        self.programs = {p['name']: p for p in self.catalog}
        need(len(self.programs) == len(self.catalog), 'Duplicate catalog program')
        need(len({p['suite_id'] for p in self.catalog}) == len(self.catalog),
             'Overlapping program frame identities')
        need(self.data['status'] == self.checks['status'] == 'PASS',
             f'Incomplete result or correctness qualification: {self.path}')
        need(('instrumentation' in self.artifact['features']) == structural,
             'Instrumented correctness and performance image roles differ')
        need(self.host['pocket_ic_sha256'] == self.session['binarySha256'],
             'Host/session PocketIC identity differs')
        for key, hashkey in (('wasmPath', 'wasmSha256'), ('manifestPath', 'manifestSha256'),
                             ('interfacePath', 'interfaceSha256')):
            need(sha(self.artifact[key]) == self.artifact[hashkey],
                 f'Artifact bytes differ: {key}')
        reference = self.host['reference']
        need(reference['receipt']['portable_aes'] and
             reference['sha256'] == reference['receipt']['reference_sha256'],
             'Native reference receipt differs or portable AES is unqualified')
        need(sha(reference['path']) == reference['sha256'], 'Native reference bytes differ')
        probes = self.checks['probes']
        need(self.checks['full_byte_records'] == len(probes) > 0,
             'Missing complete-frame target probes')
        coverage = set()
        for probe in probes:
            capture = probe['capture']
            need(capture['ok'] and capture['reply']['ok'], 'Failed correctness probe')
            program = self.catalog[probe['case']['program']]
            coverage.add(program['name'])
            records = capture['reply']['records']
            need(len(records) == 1, 'Unexpected probe record count')
            if structural:
                counts = records[0]['counts']['some']
                for party in ('alice', 'bob'):
                    need(int(counts[party + '_ands']) == program['and_count'] and
                         int(counts[party + '_xors']) == program['xor_count'] and
                         int(counts[party + '_hashes']) ==
                         program['and_count'] * (4 if party == 'alice' else 2),
                         'Structural gate/hash count differs from compiled program')
        self.probe_programs = coverage
        if structural:
            need(self.data['performance_rows'] == [] and not self.data.get('rows'),
                 'Instrumented image supplied performance rows')
        self.rows = {}
        self.harnesses = {}
        self.blocked = []
        for index, row in enumerate(self.data.get('rows', [])):
            if row['status'] == 'BLOCKED':
                need(all(row.get(field) is None for field in (*UNMEASURED, 'raw_cost',
                     'whole_message_cost')), 'Invented actual IC OT/protocol measurement')
                self.blocked.append(row)
                continue
            need(row['status'] == 'MEASURED', 'Failed row in passing run')
            need(row['artifact_hash'] == self.artifact['wasmSha256'] and
                 set(row['artifact_features']) == set(self.artifact['features']),
                 'Mixed row artifact or features')
            samples = row['samples']
            need(row['sample_count'] == len(samples) > 0, 'Incomplete sample population')
            for sample in samples:
                need(sample['ok'] and sample['reply']['ok'] and
                     sample['endpoint']['memoryDetailsAvailable'], 'Incomplete successful sample')
                need(Path(sample['endpoint']['tracePath']).is_file(), 'Missing raw endpoint trace')
                need(sample['reply']['batch'] == row['batch'], 'Different actual sample batch')
            for field, (owner, source) in FIELDS.items():
                need(row[field] == median(s[owner][source] for s in samples),
                     f'Changed sample median: {field}')
            need(all(row.get(field) is None for field in UNMEASURED),
                 'Circuit-function row claims unmeasured OT/transport work')
            control = row['stage'] == 'empty-harness'
            stage = row['case_id'].split('.')[-1] if control else row['stage']
            need(stage in STAGES and row['party'] == PARTIES[stage], 'Unknown stage/party scope')
            key = (row['program'], stage, row['batch'])
            target = self.harnesses if control else self.rows
            need(key not in target, 'Duplicate population')
            target[key] = (index, row)
            if control:
                need(row['query_count'] == 0 and
                     all(s['reply']['control'] for s in samples), 'Invalid empty harness')
                continue
            program = self.programs[row['program']]
            need(row['query_count'] == row['batch'] and
                 all(s['reply']['checked_outputs'] == row['batch'] and
                     not s['reply']['control'] for s in samples), 'Incomplete actual query count')
            need(row['suite_id'] == program['suite_id'] and
                 row['logical_ot_count'] == program['live_bob_bits'] * row['batch'],
                 'Circuit identity or logical OT metadata differs')
            need(row['and_count_per_query'] == program['and_count'] and
                 row['xor_count_per_query'] == program['xor_count'], 'Compiled gate metadata differs')
            for field in BYTES:
                need(row[field] == int(program[field]) * row['batch'],
                     f'Constructed frame size differs: {field}')
            for prefix in ('request', 'reply'):
                need(row[prefix + '_frame_bytes'] ==
                     row[prefix + '_payload_bytes'] + row[prefix + '_framing_bytes'],
                     'Constructed frame omits framing bytes')
        need(self.rows.keys() == self.harnesses.keys(), 'Unmatched stage/harness populations')
        for (program, _, n), (_, row) in self.rows.items():
            peers = [self.rows[program, stage, n][1] for stage in STAGES
                     if (program, stage, n) in self.rows]
            need(all([s['reply']['checksums'] for s in p['samples']] ==
                     [s['reply']['checksums'] for s in row['samples']] for p in peers),
                 'Stage output checksums differ')

    def row(self, program, stage, n):
        return self.rows[program, stage, n][1]

    def receipts(self):
        return {name: {'path': str(self.path / name), 'sha256': sha(self.path / name)}
                for name in ('results.json', 'rows.jsonl', 'artifact.json', 'catalog.json',
                             'correctness.json', 'host-receipt.json', 'session/receipt.json')
                if (self.path / name).is_file()}


def costs(run, programs, role):
    rows = []
    for program in programs:
        for n in BATCHES:
            for stage in STAGES:
                index, row = run.rows[program, stage, n]
                rows.append({'role': role, 'program': program, 'stage': stage,
                    'party': row['party'], 'actual_n': n, 'sample_count': row['sample_count'],
                    **{field: row[field] for field in FIELDS},
                    **{field + '_per_query': per(row[field], n) for field in FIELDS},
                    **{field: row[field] for field in (*BYTES, 'request_frame_bytes',
                       'reply_frame_bytes', 'logical_ot_count', *UNMEASURED)},
                    'suite_id': row['suite_id'], 'artifact_sha256': row['artifact_hash'],
                    'raw_results': str(run.path / 'results.json'), 'raw_row_index': index,
                    'endpoint_wire_bytes': [{'request': s['endpoint_wire_request_bytes'],
                        'reply': s['endpoint_wire_reply_bytes']} for s in row['samples']],
                    'sample_traces': [s['endpoint']['tracePath'] for s in row['samples']]})
    return rows


def render(args, primary, counter, reference, output):
    lines = [f'# Private 2D proximity IC circuit stages — {args.date}', '',
        '`private_proximity_2d` returns `abs(ax-bx) <= R && abs(ay-by) <= R`. '
        'Each 8-bit position stores x in the low nibble and y in the high nibble, '
        'with coordinates 0–15 and ordinary integer distances without wrapping.', '',
        'Actual N1 and N100 calls measure R1/R2/R4 and generic Equality8 in one image. '
        'Each body value below is the recorded integer sample median divided by the actual '
        'query count. N100/query is a bulk amortized value, not an unbatched measurement.', '',
        'Randomness and garbling belong to Alice; evaluation belongs to Bob. Serialization '
        'and parsing are local combined intervals over both request and reply frames. '
        'They do not provide independent Alice/Bob costs. Inputs, buffers, AES/session owners '
        'and reusable workspaces are staged before the body counter. Garbling uses staged '
        'randomness; evaluation uses locally selected fixture labels. That selection is not OT.', '',
        '## Compiled circuits and constructed bytes', '',
        'Byte counts are per query and include the actual encoded circuit frames. These '
        'are neither network traffic nor full-protocol sizes. Logical OTs are live Bob '
        'input bits per query; generated/check/base OT counts, actual IC OT, rounds and '
        'sent/received transport bytes remain unmeasured (`null`).', '']
    for run, programs, caption in ((primary, PROGRAMS, 'Selected image'),
                                  (reference, REFERENCES, 'Frozen reference image')):
        if run is None:
            continue
        lines += [f'**{caption}.**', '']
        lines += table(['Program', 'AND', 'XOR', 'AND depth', 'Live Alice/Bob bits',
            'Logical OT/query', 'Request payload + framing = bytes', 'Reply payload + framing = bytes'],
            [[LABELS[p], c['and_count'], c['xor_count'], c['and_depth'],
              f"{c['live_alice_bits']}/{c['live_bob_bits']}", c['live_bob_bits'],
              *[f"{c[s + '_payload_bytes']} + {c[s + '_framing_bytes']} = "
                f"{int(c[s + '_payload_bytes']) + int(c[s + '_framing_bytes'])}"
                for s in ('request', 'reply')]] for p in programs for c in [run.programs[p]]])
        lines += ['']
    lines += ['## Body instructions per actual query', '',
        'All five stages execute separately. Their body intervals retain loop/control work, '
        'writes and page faults inside the counter. Their sum is not a measured composition '
        'or protocol total. No harness or page charge is subtracted.', '']
    lines += table(['Program', 'Actual N', 'Alice randomness', 'Alice garble', 'Bob evaluate',
                    'Local serialize both frames', 'Local parse both frames'],
        [[LABELS[p], n, *[fmt(per(primary.row(p, s, n)['raw_cost'], n)) for s in STAGES]]
         for p in PROGRAMS for n in BATCHES])
    lines += ['', '## Complete checked updates and page charges', '',
        'Whole-update instructions include wrappers, preparation inside the endpoint, '
        'prelude, postchecks and reply serialization. Page charges are already included '
        'where charged; do not add them to or subtract them from body/whole values. '
        'Earlier setup calls are separate. Whole and page columns below are totals for '
        'the actual update, not per-query figures. The JSON/CSV also retain prelude, '
        'postcheck, exact per-query quotients and benchmark endpoint Wire bytes.', '']
    lines += table(['Program', 'Actual N', 'Stage', 'Body total', 'Whole-update total',
                    'Included page charge', 'Samples'],
        [[LABELS[p], n, s, *[fmt(primary.row(p, s, n)[f]) for f in
          ('raw_cost', 'whole_message_cost', 'page_fee_cost')], primary.row(p, s, n)['sample_count']]
         for p in PROGRAMS for n in BATCHES for s in STAGES])
    lines += ['', '## Comparison scopes', '',
        'Generic Equality8 above uses the same image, generic runtime, staged inputs and '
        'stage boundaries as proximity. Its Boolean function is different. The older '
        'specialized Equality8 benchmark included per-query randomness in garbling and '
        'is outside this comparison.', '']
    if reference:
        lines += ['The frozen LOS 4/16/64 and synthetic selector below come from a different '
            'artifact and implement different functions. They are reference costs, not '
            'matched before/after proximity speedups. The 255-AND selector consumes an '
            'arbitrary staged 256-bit Alice mask and an 8-bit Bob index. Visibility-mask '
            'construction/preprocessing is unmeasured; it is not a measured LOS protocol.', '']
        lines += table(['Frozen reference', 'Actual N', 'Alice randomness/query',
                        'Alice garble/query', 'Bob evaluate/query', 'Local serialize/query',
                        'Local parse/query'],
            [[LABELS[p], n, *[fmt(per(reference.row(p, s, n)['raw_cost'], n)) for s in STAGES]]
             for p in REFERENCES for n in BATCHES])
        lines += ['']
    else:
        lines += ['Frozen LOS and synthetic-selector numerical references were not supplied. '
                  'No cross-contract cost comparison is inferred.', '']
    lines += ['## Qualification and raw evidence', '',
        f"The primary image passed {primary.checks['full_byte_records']} complete-frame target/native "
        f"probes. The separate instrumented image passed {counter.checks['full_byte_records']} probes "
        'and checked compiled AND/XOR counts plus four Alice/two Bob hashes per AND. '
        'The native differential shares circuit runtime code; independent function/oracle '
        'tests and source review remain separate evidence. Instrumented images supply no '
        'performance rows. Host invocation duration is diagnostic; wall-time median/p95 '
        'and peak live heap remain unmeasured.', '',
        f"Primary Wasm SHA-256: `{primary.artifact['wasmSha256']}`.  ",
        f"Structural Wasm SHA-256: `{counter.artifact['wasmSha256']}`.  ",
        f"PocketIC SHA-256: `{primary.host['pocket_ic_sha256']}`.", '']
    for label, run in (('Primary', primary), ('Structural correctness', counter),
                       ('Frozen LOS/selector reference', reference)):
        if run is None:
            continue
        lines += [f'**{label}:** ' + '; '.join(
            f'[{name}]({link(run.path / name, output)}) SHA-256 `{receipt["sha256"]}`'
            for name, receipt in run.receipts().items()), '']
    lines += [f'[Machine-readable summary]({link(args.out.resolve() / "cost-summary.json", output)}) '
              'retains original receipt paths, hashes, raw row indexes and trace links. '
              f'[CSV]({link(args.out.resolve() / "costs.csv", output)}) retains all selected '
              'and frozen-reference stage ledgers. This report-only replay is not a new '
              'measurement or source-archive curation.', '']
    return '\n'.join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run', type=Path, required=True, help='Completed primary result directory')
    parser.add_argument('--counter', type=Path, required=True, help='Completed structural result directory')
    parser.add_argument('--los-reference', type=Path, help='Frozen complete LOS result directory')
    parser.add_argument('--date', type=date.fromisoformat, required=True)
    parser.add_argument('--out', type=Path, required=True, help='Fresh directory for README, JSON and CSV')
    parser.add_argument('--report', type=Path, help='Optional fresh standalone Markdown destination')
    args = parser.parse_args()
    need(not args.out.exists(), 'Output directory already exists')
    need(not args.report or not args.report.exists(), 'Standalone report already exists')
    for source in (args.run, args.counter, args.los_reference):
        if source:
            need(not args.out.resolve().is_relative_to(source.resolve()) and
                 (not args.report or not args.report.resolve().is_relative_to(source.resolve())),
                 'Report outputs cannot be inside a measured run')
    need(not args.report or args.report.resolve() not in
         {args.out.resolve() / name for name in ('README.md', 'cost-summary.json', 'costs.csv')},
         'Standalone report collides with a generated output')
    primary, counter = Run(args.run), Run(args.counter, structural=True)
    need(primary.catalog == counter.catalog, 'Primary/structural compiled catalogs differ')
    need(set(counter.artifact['features']) == set(primary.artifact['features']) | {'instrumentation'},
         'Primary/structural feature sets differ')
    need(primary.host['pocket_ic_sha256'] == counter.host['pocket_ic_sha256'],
         'Primary/structural PocketIC binaries differ')
    need(primary.host['reference']['sha256'] == counter.host['reference']['sha256'],
         'Primary/structural native references differ')
    need([p['case'] for p in primary.checks['probes']] ==
         [p['case'] for p in counter.checks['probes']], 'Primary/structural probe cases differ')
    for a, b in zip(primary.checks['probes'], counter.checks['probes']):
        x, y = (p['capture']['reply']['records'][0] for p in (a, b))
        need(all(x[k] == y[k] for k in ('request', 'reply', 'answer')),
             'Instrumented and primary complete-frame bytes differ')
    for name, radius in zip(PROGRAMS[:3], (1, 2, 4)):
        program = primary.programs[name]
        need(program['predicate'] == 'private_proximity_2d' and program['radius'] == radius and
             program['alice_bits'] == program['bob_bits'] == 8 and program['walls'] == [],
             'Different selected proximity function contract')
    equality = primary.programs['equality8']
    need(equality['predicate'] == 'equality8' and
         (equality['and_count'], equality['xor_count']) == (7, 8),
         'Different generic Equality8 comparator')
    expected = {(p, s, n) for p in PROGRAMS for s in STAGES for n in BATCHES}
    need(primary.rows.keys() == expected, 'Primary must contain exactly R1/R2/R4/Equality8 at actual N1/N100')
    need(set(PROGRAMS) <= primary.probe_programs & counter.probe_programs,
         'Selected program lacks complete-frame or structural probes')
    need({(p, n, party) for p in PROGRAMS for n in BATCHES for party in ('Alice', 'Bob')} <=
         {(r['program'], r['query_count'], r['party']) for r in primary.blocked},
         'Missing explicit blocked IC OT/protocol populations')
    reference = Run(args.los_reference) if args.los_reference else None
    if reference:
        need(all((p, s, n) in reference.rows for p in REFERENCES for s in STAGES for n in BATCHES),
             'Frozen reference lacks requested actual populations')
        need(reference.programs['selector256']['and_count'] == 255, 'Different selector reference')
    rows = costs(primary, PROGRAMS, 'selected')
    if reference:
        rows += costs(reference, REFERENCES, 'frozen-separate-contract-reference')
    summary = {'schema': 'private-proximity-cost-summary-v1', 'status': 'PASS',
        'date': str(args.date), 'scope': 'Circuit stages only; no actual IC OT or full protocol.',
        'report_generator': {'path': str(Path(__file__).resolve()), 'sha256': sha(__file__)},
        'aggregation': 'Integer median of actual samples; per-query values divide by actual N.',
        'primary_artifact': primary.artifact, 'counter_artifact': counter.artifact,
        'reference_artifact': reference.artifact if reference else None,
        'inputs': {'primary': primary.receipts(), 'structural': counter.receipts(),
                   'frozen_reference': reference.receipts() if reference else None},
        'primary_host_source': primary.host['source'], 'counter_host_source': counter.host['source'],
        'catalog': primary.catalog, 'reference_catalog': reference.catalog if reference else None,
        'costs': rows, 'blocked_rows': primary.blocked,
        'qualification': {'primary_full_byte_records': primary.checks['full_byte_records'],
                          'structural_full_byte_records': counter.checks['full_byte_records']}}
    args.out.mkdir(parents=True, exist_ok=False)
    (args.out / 'cost-summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    with (args.out / 'costs.csv').open('w', newline='') as output:
        writer = csv.DictWriter(output, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows({key: json.dumps(value) if isinstance(value, (list, dict)) else value
                         for key, value in row.items()} for row in rows)
    (args.out / 'README.md').write_text(render(args, primary, counter, reference, args.out / 'README.md'))
    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        with args.report.open('x') as output:
            output.write(render(args, primary, counter, reference, args.report))
    print(json.dumps({'status': 'PASS', 'selected_rows': len(expected),
                      'reference_rows': len(rows) - len(expected), 'out': str(args.out)}))


if __name__ == '__main__':
    main()
