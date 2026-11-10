#!/usr/bin/env python3
"""Report qualified round-4 independent-query BLAKE3 batching from frozen evidence."""
import argparse
from decimal import Decimal
import hashlib
import json
import os
from pathlib import Path

SUITE = 'c93cec6c2f3fd4e73d9928f5a2634786706b6691feddc055e990e1a6e00f0daf'
PIC = '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6'
BASE_FEATURES = {'aes-simd', 'game-prg-simd', 'prg-simd', 'prg-xof4'}
FIELDS = ('raw_cost', 'whole_message_cost', 'page_fee_cost')
OLD_COMMIT = 'd4ff60c0b43a1ac957c6999ef7513866ebf7d148'


def need(condition, reason):
    if not condition:
        raise ValueError(reason)


def read(path):
    return json.loads(path.read_text())


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def transcript(row):
    return [sample['reply']['checksums'] for sample in row['samples']]


def table(headers, rows):
    return ['| ' + ' | '.join(headers) + ' |', '| ' + ' | '.join('---' for _ in headers) + ' |',
            *('| ' + ' | '.join(map(str, row)) + ' |' for row in rows)]


def cost(row, field, count):
    return Decimal(row[field]) / count


def fmt(value):
    return f'{value:,.1f}'


class Population:
    def __init__(self, directory, features, count, batch_probes):
        self.directory = directory.resolve()
        self.data = read(directory / 'results.json')
        self.artifact = read(directory / 'artifact.json')
        self.host = read(directory / 'host-receipt.json')
        self.checks = read(directory / 'correctness.json')
        self.session = read(directory / 'session/receipt.json')
        need(self.data['status'] == 'PASS', f'Incomplete result: {directory}')
        need(set(self.artifact['features']) == set(features), f'Unexpected features: {directory}')
        need('instrumentation' not in features and self.session['binarySha256'] == PIC,
             f'Wrong primary runtime: {directory}')
        self.rows, self.harnesses, blocked = {}, {}, []
        for row in self.data['rows']:
            if row['status'] == 'BLOCKED':
                need(all(row.get(k) is None for k in (*FIELDS, 'harness_cost', 'adjusted_cost', 'cost_per_query')),
                     f'Invented blocked cost: {directory}')
                blocked.append(row)
                continue
            need(row['status'] == 'MEASURED' and row['sample_count'] == len(row['samples']) == 2,
                 f'Incomplete population: {directory}')
            need(all(row[k] is None for k in ('wall_time_median_ns', 'wall_time_p95_ns', 'peak_heap_bytes',
                 'sent_payload_bytes', 'received_payload_bytes', 'sent_framing_bytes', 'received_framing_bytes', 'rounds')),
                 f'Unqualified extra measurement: {directory}')
            need(row['artifact_hash'] == self.artifact['wasmSha256']
                 and row['source_commit'] == self.artifact['commit']
                 and set(row['build_profile']['features']) == set(features), f'Row identity mismatch: {directory}')
            need(all(s['ok'] and s['reply']['ok'] and s['endpoint']['memoryDetailsAvailable'] for s in row['samples']),
                 f'Failed sample: {directory}')
            harness = row['benchmark'].endswith('.empty-harness')
            case = row['benchmark'].removesuffix('.empty-harness')
            key = (case, row['batch'], row['prg_bytes'])
            destination = self.harnesses if harness else self.rows
            need(key not in destination, f'Duplicate population: {key}')
            destination[key] = row
        need(len(self.rows) == len(self.harnesses) == count and len(blocked) == 52
             and self.rows.keys() == self.harnesses.keys(), f'Unexpected matrix: {directory}')
        for field, value in {'native_exhaustive_pairs': 65536, 'wasm_bounded_pairs': 1024,
             'xof_bytewise_cases': 64, 'game_prg_bytewise_cases': 50, 'aes32_bytewise_cases': 32,
             'secret_batch_bytewise_cases': batch_probes}.items():
            need(self.checks[field] == value, f'Missing byte qualification: {directory}/{field}')

    def row(self, case, count=1000, size=0):
        row = self.rows[(case, count, size)]
        if case.startswith('prg-'):
            need(row['suite_id'] == row['profile_id'] == SUITE and row['gc_suite_compatible'] is True,
                 f'Frozen GC profile changed: {case}')
        return row


def audit_for(name, data, review):
    audit = read(review / (name + '-ic-audit.json'))
    need(audit['status'] == 'PASS' and audit['result_sha256'] == digest(data.directory / 'results.json')
         and audit['artifact']['wasm_sha256'] == data.artifact['wasmSha256']
         and audit['artifact']['manifest_sha256'] == data.artifact['manifestSha256'], f'Wrong audited image: {name}')
    need(audit['traces']['trace_count'] == 737, f'Incomplete trace audit: {name}')
    expected = {'body_rows': 91, 'harness_rows': 91, 'blocked_rows': 52, 'body_samples': 182,
                'harness_samples': 182, 'setup_samples': 364, 'native_checksum_items_compared': 50726,
                'secret_batch_cases': 68, 'secret_batch_bytes_compared': 28928, 'secret_batch_rejections': 12}
    for key, value in expected.items():
        need(audit['populations'][key] == value, f'Incomplete audit: {name}/{key}')
    return audit


def generate(args):
    old = Population(args.round3 / 'selected-results', BASE_FEATURES, 88, 51)
    control = Population(args.control, BASE_FEATURES, 91, 68)
    selected = Population(args.selected, BASE_FEATURES | {'prg-query-batch'}, 91, 68)
    need(control.rows.keys() == selected.rows.keys(), 'Paired matrices differ')
    new_keys = {('prg-batch-secret32', n, 0) for n in (1, 100, 1000)}
    need(set(control.rows) - set(old.rows) == new_keys and set(old.rows) <= set(control.rows), 'Old populations changed')
    need(len({d.host['source']['sdk_commit'] for d in (old, control, selected)}) == 1, 'SDK pins differ')
    need(control.checks['native_reference_sha256'] == selected.checks['native_reference_sha256']
         == digest(args.native_reference), 'Paired native references differ')
    for key, row in control.rows.items():
        mate = selected.rows[key]
        need(transcript(row) == transcript(mate), f'Paired output differs: {key}')
        need(all(row.get(k) == mate.get(k) for k in ('suite_id', 'profile_id', 'key_context', 'gc_suite_compatible')),
             f'Paired byte contract differs: {key}')
    for key, row in old.rows.items():
        need(transcript(row) == transcript(selected.rows[key]), f'Historical transcript changed: {key}')
        need(all(row[f] == control.rows[key][f] == selected.rows[key][f] for f in FIELDS),
             f'Historical body/whole/page cost changed: {key}')
    for data in (control, selected):
        for count in (1, 100, 1000):
            need(transcript(data.row('prg-secret32', count)) == transcript(data.row('prg-batch-secret32', count)),
                 'Batch output differs from same-domain stream output')
    native, native_old = read(args.native_reference), read(args.round3 / 'native-reference.json')
    need(len(native['rows']) == 91 and native['rows'][:88] == native_old['rows']
         and native['suite_id'] == native_old['suite_id'] == SUITE and native['seed'] == native_old['seed'],
         'Fresh native reference changed the frozen 88 populations')
    before, after = native_old['secret_batch_probe'], native['secret_batch_probe']
    need(after['cases'][:51] == before['cases'] and after['expected'][:51] == before['expected']
         and len(after['cases']) == len(after['expected']) == 68, 'Existing byte probes changed')
    need(all(r['profile'] == 3 and r['purpose'] in (0, 1, 2) for r in after['cases'][51:]), 'Wrong new GC byte domains')
    need(sum(not r['accepted'] for r in after['expected'][51:]) == 3, 'Missing GC atomic range rejects')
    audits = {name: audit_for(name, data, args.review_root) for name, data in [('control', control), ('selected', selected)]}
    need(audits['control']['artifact']['archive_gc_source_hashes'] == audits['selected']['artifact']['archive_gc_source_hashes'],
         'Matched builds use different crypto/fixture sources')
    need(audits['control']['artifact']['sdk_source_closure_sha256'] == audits['selected']['artifact']['sdk_source_closure_sha256']
         == read(args.round3 / 'review/selected-ic-audit.json')['artifact']['sdk_source_closure_sha256'],
         'Frozen SDK source closure changed')
    counter_data = read(args.counter / 'correctness.json')
    counter_artifact = read(args.counter / 'artifact.json')
    counter_audit = read(args.review_root / 'counter-ic-audit.json')
    need(read(args.counter / 'results.json')['status'] == counter_audit['status'] == 'PASS'
         and counter_audit['result_sha256'] == digest(args.counter / 'results.json')
         and counter_audit['artifact']['wasm_sha256'] == counter_artifact['wasmSha256']
         and counter_audit['traces']['trace_count'] == 7
         and counter_data['secret_batch_bytewise_cases'] == 68
         and set(counter_artifact['features']) == BASE_FEATURES | {'prg-query-batch', 'instrumentation'},
         'Incomplete separate instrumented qualification')
    need(counter_audit['artifact']['archive_gc_source_hashes'] == audits['selected']['artifact']['archive_gc_source_hashes'],
         'Counter proof uses a different algorithm source')
    counts = counter_data['probe']['reply']['structural_counts']['some']
    need(int(counts['alice_hashes']) == 28672 and int(counts['bob_hashes']) == 14336,
         'Unexpected instrumented hash counts')
    relative = lambda p: os.path.relpath(p, args.output.parent).replace(os.sep, '/')
    evidence = args.evidence_root / 'round4/query-batch'
    link = relative(evidence)
    stream1000, batch1000 = selected.row('prg-secret32'), selected.row('prg-batch-secret32')
    lines = ['# Frozen-profile BLAKE3 query batching — round 4', '',
        f"At N=1000, the selected frozen-BLAKE3 batch uses {fmt(cost(batch1000, 'raw_cost', 1000))} body / "
        f"{fmt(cost(batch1000, 'whole_message_cost', 1000))} whole instructions per secret, versus "
        f"{fmt(cost(stream1000, 'raw_cost', 1000))} body / {fmt(cost(stream1000, 'whole_message_cost', 1000))} whole "
        'for ordinary streams. The N=1 batch is slower; all measured populations are shown below.', '',
        'This round batches independent 32-byte BLAKE3 query secrets under the existing GC suite. Both freshly matched images pass 91 populations. '
        'The control keeps the round3 SIMD AES and PRG features; the selected image adds only `prg-query-batch`. '
        'It is not the historical round3 AES64 control.', '',
        'The table reports measured IC instructions per actual secret for N=1/100/1000. The kernel creates N independent query domains; '
        'one batch call is compared with N ordinary stream constructions, fills and retirements. Counter 0 body, complete checked update '
        'and page fees remain separate; page fees are already included in whole cost. No harness subtraction or linear projection is used. '
        'Values are rounded to 0.1; exact numerators and denominators remain in the cost summary.', '']
    rows, exact = [], []
    for count in (1, 100, 1000):
        for variant, data, case in [('control stream', control, 'prg-secret32'), ('selected stream', selected, 'prg-secret32'),
                                    ('control scalar batch', control, 'prg-batch-secret32'), ('selected SIMD4 batch', selected, 'prg-batch-secret32')]:
            row = data.row(case, count)
            work = f'{count} streams' if case == 'prg-secret32' else 'one batch call'
            rows.append([str(count), variant, work, *(fmt(cost(row, f, count)) for f in FIELDS)])
            exact.append({'variant': variant, 'benchmark': case, 'actual_secrets': count, 'timed_api_work': work,
                          'suite_id': row['suite_id'], **{f: {'numerator': row[f], 'denominator': str(count)} for f in FIELDS}})
    lines += table(['Actual N', 'Image/path', 'Timed work', 'Body/secret', 'Whole/secret', 'Page fees/secret'], rows)
    lines += ['', 'Session construction and deterministic public fixture preparation happen before the counter. Both paths write the same packed '
        '32-byte outputs and are checked against fresh cold `Prg::new` outputs after timing. The whole update therefore includes verification, '
        'checksums, replies and retained-owner cleanup. Batch scratch cleanup stays inside its timed call. The JSON preserves both samples, '
        'separate empty harnesses and complete attempt/page ledgers.', '',
        'The frozen descriptor remains `' + SUITE + '`. The material is `seed[32] || session[32] || LE64(query)[8] || purpose[1]` '
        'under `p2p-gc-bench/v1/private-rng`. Each output equals the first 32 bytes of the existing independent stream for `first_query+i`; '
        'this is distinct from the existing four-block XOF optimization for one stream. The new API admits the entire public query range before '
        'writing; empty batches, final partial groups, u32 carries, u64 end queries and atomic rejection are covered.', '',
        'Same-round guard populations at N=1000 (per operation/query):', '']
    guards = []
    for case in ['prg-secret32', 'and-garble', 'and-evaluate', 'eq8-garble-gate-only', 'eq8-evaluate-gate-only']:
        a, b = control.row(case), selected.row(case)
        guards.append([case, fmt(cost(a, 'raw_cost', 1000)) + ' → ' + fmt(cost(b, 'raw_cost', 1000)),
                       fmt(cost(a, 'whole_message_cost', 1000)) + ' → ' + fmt(cost(b, 'whole_message_cost', 1000))])
    lines += table(['Existing function', 'Control → selected body', 'Control → selected whole'], guards)
    lines += ['', 'These guard rows are actual measurements, not a claim that all compiled layout effects vanish. The previous '
        '[round3 selection](' + relative(args.round3 / 'README.md') + ') at `' + OLD_COMMIT + '` remains immutable historical evidence. '
        'All its 88 output transcripts and body/whole/page costs, and the original 51 byte-probe records, are preserved; '
        'only three matrix rows and 17 frozen-GC probes are appended.', '',
        'Qualification and boundaries:', '',
        '- The shared native reference checks 65,536 equality pairs. Each installed image checks 1,024 bounded equality pairs, 64 BLAKE3 XOF cases, '
        '50 standalone PRG cases, 32 AES cases and 68 independent-secret cases. The last 17 cases use the frozen GC profile and include three '
        'before-write range rejections. The first 51 standalone cases keep their prior exact bytes and domains.',
        '- The independent primary audits each cover 737 complete traces, 91 bodies and 91 separate harness populations with two samples apiece. '
        'Every fresh native row, same-round output and preserved historical transcript is checked. Mathematical/source proofs and native correctness '
        'remain distinct from installed-Wasm instruction measurements.',
        '- The separate seven-trace instrumented image confirms 28 Alice / 14 Bob hashes per equality. Its costs are excluded from primary rows.',
        '- The three ChaCha profiles remain separate standalone contracts with null GC suite IDs. This BLAKE3 batch path retains the frozen GC '
        'suite ID; it does not switch the GC randomness profile to ChaCha. Fixed-public-zero AES setup remains zero-sized owner construction, '
        'not general secret-key expansion.',
        '- Wall-time median/p95 and peak live heap remain null. Pages describe capacity, not peak allocation. Network payload/framing/rounds are '
        'unmeasured and null. Wasm64 IC OT integration remains blocked: all 52 OT/full-protocol rows have null costs. No local label selection '
        'or portable-OT reference substitutes for a complete private protocol.', '', 'Exact prepared identities:', '']
    lines += table(['Image', 'Prepared Wasm SHA256', 'Actual explicit features'],
        [[name, '`' + data.artifact['wasmSha256'] + '`', ', '.join(data.artifact['features'])]
         for name, data in [('Control', control), ('Selected', selected)]])
    profile = read(evidence / 'selected-profile/summary.json')
    need(profile['runner_status'] == 'PASS' and profile['installed_sha256'] == selected.artifact['wasmSha256']
         and profile['source_profile']['counter0_body_instructions'] == batch1000['raw_cost'],
         'Profile diagnostic used a different artifact/population')
    source_profile = profile['source_profile']
    attribution = source_profile['function_boundary']
    coverage = source_profile['source_coverage']
    lines += ['', 'A separate three-population [source-profile diagnostic](' + link + '/selected-profile/summary.json) '
        f"maps {coverage['points_with_archived_source']} of {coverage['queried_points']} queried block boundaries. "
        f"At N=1000, `fill_query_secrets` has {int(attribution['attributed_instructions']):,} attributed instructions "
        f"({int(attribution['static_instructions']):,} static + {int(attribution['dynamic_instructions']):,} dynamic), "
        f"Its exact body is {int(batch1000['raw_cost']):,} and filtered-run whole update {int(source_profile['whole_update_instructions']):,}; "
        f"the complete primary run's whole is {int(batch1000['whole_message_cost']):,}. "
        'Function-boundary attribution is diagnostic; its difference from Counter 0 does not establish exact source-line or component costs. '
        'It is excluded from the unprofiled primary populations. Full profile/source file hashes remain recorded without duplicating debug sidecars.']
    sweep = read(evidence / 'small-batch-sweep/results.json')
    need(sweep['status'] == 'PASS' and sweep['batches'] == list(range(1, 17)) + [32] and sweep['samples'] == 2,
         'Incomplete small-batch diagnostic')
    lines += ['', 'A separate [small-batch sweep](' + link + '/small-batch-sweep/README.md) measures actual N=1..16 and N=32 '
        'on these existing images, with two body and separate harness samples per variant. It informs future cutoff experiments; '
        'the current 91-population selection and costs are unchanged.']
    lines += ['', 'The exact canonical archived sources identify these images; the parent commit alone does not. Source commits are control `'
        + control.artifact['commit'] + '` and selected `' + selected.artifact['commit'] + '`. SDK pin `'
        + selected.host['source']['sdk_commit'] + '`, its full frozen source closure, root runtime and allocator match round3. '
        'PocketIC normal13 executable SHA256 is `' + PIC + '`. Primary instrumentation is disabled.', '',
        'Evidence: [control JSON](' + link + '/control-results/results.json), [selected JSON](' + link + '/selected-results/results.json), '
        '[CSV](' + link + '/selected-results/results.csv), [native oracle](' + link + '/native-reference.json), '
        '[independent audits](' + link + '/review/IC-REVIEW.txt), [source/artifact manifest](' + link + '/manifest.json) and '
        '[proof scope](' + link + '/README.md). Complete raw originals remain at '
        '`/srv/shared/code/newstack/playground/gc-20261031/round4-query-batch-001`; curated gzip files are storage encodings, '
        'while installation receipts retain submitted transport identities.', '',
        'The current reproduction script now selects the same SIMD-AES control as this experiment. Its component native/build/runner commands '
        'were qualified; the post-measurement script packaging was not rerun end to end. The visibility-only native compile correction '
        '(`fixture_bytes` made public, body unchanged) is recorded separately in the evidence.', '',
        'Regenerate from the permanent evidence:', '', '```sh', 'python3 benches/crypto/garbled-circuit/report_round4.py', '```', '']
    return '\n'.join(lines), {'format': 'gc-round4-report-v1', 'rows': exact,
        'sources': {name: {'directory': str(data.directory), 'results_sha256': digest(data.directory / 'results.json'),
                          'artifact': data.artifact} for name, data in [('control', control), ('selected', selected)]},
        'native_reference_sha256': digest(args.native_reference)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo-root', type=Path, default=Path(__file__).resolve().parents[3])
    for name in ('evidence-root', 'round3', 'control', 'selected', 'counter', 'native-reference', 'review-root', 'output', 'json'):
        parser.add_argument('--' + name, type=Path)
    args = parser.parse_args()
    if args.evidence_root is None:
        args.evidence_root = args.repo_root / 'research/crypto/experiments/2026-10-31-garbled-circuit'
    defaults = {'round3': args.evidence_root / 'round3/final', 'control': args.evidence_root / 'round4/query-batch/control-results',
                'selected': args.evidence_root / 'round4/query-batch/selected-results',
                'counter': args.evidence_root / 'round4/query-batch/counter-checks',
                'native_reference': args.evidence_root / 'round4/query-batch/native-reference.json',
                'review_root': args.evidence_root / 'round4/query-batch/review',
                'output': args.repo_root / 'research/crypto/benchmarks/2026-10-31-garbled-circuit-round4.md'}
    for name, default in defaults.items():
        if getattr(args, name) is None:
            setattr(args, name, default)
    report, exact = generate(args)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(report)
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(json.dumps(exact, indent=2) + '\n')
    print(args.output)


if __name__ == '__main__':
    main()
