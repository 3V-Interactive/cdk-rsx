#!/usr/bin/env python3
"""Generate round5 narrow-AES/cutoff findings only from complete paired evidence."""
import argparse
from decimal import Decimal
import hashlib
import json
import os
from pathlib import Path

FEATURES = {'aes-simd', 'game-prg-simd', 'prg-simd', 'prg-xof4', 'prg-query-batch'}
FIELDS = ('raw_cost', 'whole_message_cost', 'page_fee_cost')
SUITE = 'c93cec6c2f3fd4e73d9928f5a2634786706b6691feddc055e990e1a6e00f0daf'
PIC = '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6'
GC_CASES = ('aes-block', 'gate-hash', 'and-garble', 'and-evaluate',
            'eq8-garble-gate-only', 'eq8-evaluate-gate-only')


def need(value, message):
    if not value:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_text())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def transcript(row):
    return [s['reply']['checksums'] for s in row['samples']]


def table(headers, rows):
    return ['| ' + ' | '.join(headers) + ' |', '| ' + ' | '.join('---' for _ in headers) + ' |',
            *('| ' + ' | '.join(map(str, row)) + ' |' for row in rows)]


def per(row, field, count=1000):
    return Decimal(row[field]) / count


def fmt(value):
    return f'{value:,.1f}'


class Run:
    def __init__(self, path, required, counter=False):
        self.path = path
        self.artifact = read(path / 'artifact.json')
        self.host = read(path / 'host-receipt.json')
        self.checks = read(path / 'correctness.json')
        self.data = read(path / 'results.json')
        need(self.data['status'] == 'PASS' and set(self.artifact['features']) == set(required), f'Incomplete/different image: {path}')
        need(read(path / 'session/receipt.json')['binarySha256'] == PIC, f'Different runtime: {path}')
        need(('instrumentation' in required) == counter, f'Wrong cost/counter role: {path}')
        self.rows, controls, blocked = {}, 0, 0
        for row in self.data['rows']:
            if row['status'] == 'BLOCKED':
                blocked += 1
                need(all(row.get(k) is None for k in (*FIELDS, 'harness_cost', 'adjusted_cost', 'cost_per_query')), 'Invented OT cost')
                continue
            need(row['status'] == 'MEASURED' and row['sample_count'] == len(row['samples']) == 2, 'Unmeasured sample')
            need(all(s['ok'] and s['reply']['ok'] and s['endpoint']['memoryDetailsAvailable'] for s in row['samples']), 'Failed sample')
            need(all(row[k] is None for k in ('wall_time_median_ns', 'wall_time_p95_ns', 'peak_heap_bytes',
                'sent_payload_bytes', 'received_payload_bytes', 'sent_framing_bytes', 'received_framing_bytes', 'rounds')), 'Unqualified metric')
            need(row['artifact_hash'] == self.artifact['wasmSha256'] and row['source_commit'] == self.artifact['commit']
                and set(row['artifact_features']) == set(required), 'Row/source identity differs')
            if row['benchmark'].endswith('.empty-harness'):
                controls += 1
            else:
                key = (row['benchmark'], row['batch'], row['prg_bytes'])
                need(key not in self.rows, 'Repeated population')
                self.rows[key] = row
        need((len(self.rows), controls, blocked) == ((0, 0, 0) if counter else (91, 91, 52)), 'Wrong population counts')
        for key, n in {'native_exhaustive_pairs': 65536, 'wasm_bounded_pairs': 1024, 'xof_bytewise_cases': 64,
                       'game_prg_bytewise_cases': 50, 'aes32_bytewise_cases': 32, 'secret_batch_bytewise_cases': 68}.items():
            need(self.checks[key] == n, f'Missing correctness scope: {key}')

    def row(self, case, n=1000):
        row = self.rows[(case, n, 0)]
        need(row['suite_id'] == SUITE, 'Changed GC contract')
        return row


def audited(name, data, directory, counter=False):
    audit = read(directory / (name + '-ic-audit.json'))
    need(audit['status'] == 'PASS' and audit['artifact']['wasm_sha256'] == data.artifact['wasmSha256']
         and audit['artifact']['manifest_sha256'] == data.artifact['manifestSha256']
         and audit['result_sha256'] == sha(data.path / 'results.json'), f'Different audited image: {name}')
    need(audit['traces']['trace_count'] == (7 if counter else 737), f'Incomplete traces: {name}')
    expected = {'secret_batch_cases': 68, 'secret_batch_bytes_compared': 28928, 'secret_batch_rejections': 12}
    if not counter:
        expected.update(body_rows=91, harness_rows=91, blocked_rows=52, body_samples=182, harness_samples=182,
                        setup_samples=364, native_checksum_items_compared=50726)
    for key, n in expected.items():
        need(audit['populations'][key] == n, f'Incomplete audit: {name}/{key}')
    return audit


def generate(args):
    old = Run(args.round4 / 'selected-results', FEATURES)
    control = Run(args.control, FEATURES)
    # CLI explicitly records selected features; no implicit feature is invented in metadata.
    selected = Run(args.selected, set(args.selected_features.split(',')))
    need('aes-narrow' in selected.artifact['features'], 'No narrow AES feature selected')
    counter = Run(args.counter, set(selected.artifact['features']) | {'instrumentation'}, counter=True)
    need(old.rows.keys() == control.rows.keys() == selected.rows.keys(), 'Matrix changed')
    for key, row in old.rows.items():
        need(transcript(row) == transcript(control.rows[key]) == transcript(selected.rows[key]), f'Frozen output changed: {key}')
        need(all(row.get(k) == selected.rows[key].get(k) == control.rows[key].get(k)
             for k in ('suite_id', 'profile_id', 'key_context', 'gc_suite_compatible')), f'Profile changed: {key}')
    for data in (control, selected):
        for n in (1, 100, 1000):
            need(transcript(data.row('prg-secret32', n)) == transcript(data.row('prg-batch-secret32', n)), 'Secret bytes changed')
    native, prior = read(args.native), read(args.round4 / 'native-reference.json')
    need(native['rows'] == prior['rows'] and native['secret_batch_probe'] == prior['secret_batch_probe'], 'Native91/68 corpus changed')
    need(all(data.checks['native_reference_sha256'] == sha(args.native) for data in (control, selected, counter)), 'Different native inputs')
    audits = {name: audited(name, data, args.review, name == 'counter')
              for name, data in [('control', control), ('selected', selected), ('counter', counter)]}
    need(len({d.host['source']['sdk_commit'] for d in (old, control, selected, counter)}) == 1, 'SDK pin changed')
    need(all(a['artifact']['archive_gc_source_hashes'] == audits['selected']['artifact']['archive_gc_source_hashes']
             for a in audits.values()), 'Paired compiled sources differ')
    kernel_pins = {'1,2': '2e5dbd7e9648bbe91e4be9ce46729f277f4ce04e536ba5050b0f38e93f79a184',
                   '1,2,4': 'cbd43ac4f54f1b6829060dfc563e4f5dcea22d85f0ba5c165ea93abd573bcc9b'}
    need(audits['selected']['artifact']['archive_gc_source_hashes']['crypto/algo/aes/src/simd128.rs'] ==
         kernel_pins[args.narrow_widths], 'Declared narrow widths differ from exact audited kernel')
    oldaudit = read(args.round4 / 'review/selected-ic-audit.json')
    need(all(a['artifact']['sdk_source_closure_sha256'] == oldaudit['artifact']['sdk_source_closure_sha256']
             for a in audits.values()), 'SDK source closure changed')
    counts = counter.checks['probe']['reply']['structural_counts']['some']
    need(int(counts['alice_hashes']) == 28672 and int(counts['bob_hashes']) == 14336, 'Changed structural counts')
    relative = lambda p: os.path.relpath(p, args.output.parent).replace(os.sep, '/')
    link = relative(args.evidence / 'round5/narrow-aes')
    narrow_description = ('one/two-block AES methods; four/eight-block methods retain their prior implementation'
                          if args.narrow_widths == '1,2' else
                          'one/two/four-block AES methods; eight-block methods retain their prior implementation')
    checked_results = 1280 if args.narrow_widths == '1,2' else 1792
    lines = ['# Narrow AES and small BLAKE3 batches — round 5', '',
        'Two fresh matched images pass all 91 populations. Both include the measured BLAKE3 cutoff: lengths 1..6 use the original single-query readers, '
        'and lengths 7 or greater use the independent-query SIMD path. The selected image enables `aes-narrow` for ' + narrow_description + '. '
        'All GC/PRG output contracts and the 68-case batch corpus remain unchanged.', '',
        'Costs are actual IC instructions per operation/query at N=1000. Each body and separate empty harness has two fresh samples. '
        'Counter 0 body and authoritative whole checked update remain separate; page fees are included in whole cost. Values are rounded to 0.1; '
        'exact numerators and denominators remain in the cost summary. No harness subtraction or N=1 projection is used.', '']
    rows, exact = [], []
    for case in GC_CASES:
        a, b = control.row(case), selected.row(case)
        rows.append([case, fmt(per(a, 'raw_cost')) + ' → ' + fmt(per(b, 'raw_cost')),
                     fmt(per(a, 'whole_message_cost')) + ' → ' + fmt(per(b, 'whole_message_cost')),
                     fmt(per(b, 'page_fee_cost'))])
        exact.append({'benchmark': case, 'actual_n': 1000, 'control': {f: a[f] for f in FIELDS},
                      'selected': {f: b[f] for f in FIELDS}, 'denominator': '1000'})
    lines += table(['GC operation', 'Control→narrow body', 'Control→narrow whole', 'Selected page fees'], rows)
    if args.screen:
        screen = Run(args.screen / 'selected-results', set(selected.artifact['features']))
        audited('selected', screen, args.screen / 'review')
        screen_rows = []
        for case in GC_CASES:
            before, after = screen.row(case), selected.row(case)
            need(transcript(before) == transcript(after), 'Earlier same-round checkpoint changed bytes')
            screen_rows.append([case, fmt(per(before, 'raw_cost')) + ' → ' + fmt(per(after, 'raw_cost')),
                                fmt(per(before, 'whole_message_cost')) + ' → ' + fmt(per(after, 'whole_message_cost'))])
        lines += ['', 'Earlier frozen 1/2 checkpoint → chosen-width image, actual N1000:', '',
                  *table(['GC operation', 'Body', 'Whole checked update'], screen_rows), '',
                  'This compares complete checkpoint artifacts and their layouts. Source scopes and independent audits remain separate.']
    lines += ['', 'These AES rows use the fixed public-zero key for the GC construction. They do not measure generic secret-key narrow API costs. '
        'The direct AES32 reference remains separately named with real-block denominators. Public-zero setup retains a zero-sized owner; '
        'its setup row does not represent general secret-key expansion. Garbler whole updates also evaluate/check outputs after timing: '
        'whole savings with unchanged garbling bodies come from that evaluator/checking work, not a faster pure Alice kernel.', '',
        'Actual BLAKE3 short-secret populations, per real secret:', '']
    secret_rows = []
    for n in (1, 100, 1000):
        for name, data, case in [('round4 SIMD batch', old, 'prg-batch-secret32'), ('round5 control batch', control, 'prg-batch-secret32'),
                                 ('round5 selected batch', selected, 'prg-batch-secret32'), ('round5 selected stream', selected, 'prg-secret32')]:
            row = data.row(case, n)
            secret_rows.append([str(n), name, *(fmt(per(row, field, n)) for field in FIELDS)])
            exact.append({'benchmark': case, 'image': name, 'actual_n': n, 'denominator': str(n), **{f: row[f] for f in FIELDS}})
    lines += table(['Actual N', 'Path/image', 'Body/secret', 'Whole/secret', 'Page fees/secret'], secret_rows)
    lines += ['', 'One batch API call writes N independent 32-byte secrets; the stream path constructs, fills and retires N stream owners. '
        'The cutoff was chosen from the preceding [actual small-batch sweep](' + relative(args.round4 / 'small-batch-sweep/README.md') + '), '
        'where N6 favored sequential readers and N7 favored four-query SIMD scheduling. The new N1/100/1000 figures above are fresh binary measurements; no new crossover is inferred '
        'for unmeasured populations. Session preparation precedes timing, batch scratch cleanup stays inside the body, and cold-output verification, '
        'checksums, replies and retained-owner cleanup remain in whole updates. '
        'Single-query readers can themselves use Wasm SIMD compression; the cutoff changes independent-query scheduling, not SIMD versus non-SIMD arithmetic.', '',
        'The fresh pair isolates the narrow-feature choice within this round. Comparisons with [round4](' + relative(args.round4 / 'README.md') + ') '
        'also include the changed cutoff and complete compiler/layout effects; they do not isolate each source edit. The previous archive and '
        'report remain unchanged.', '',
        'Qualification scope:', '',
        '- The shared native reference preserves all 91 output populations and 68 batch cases. Each installed image passes 1,024 equality pairs, '
        '64 BLAKE3 cases, 50 standalone PRG cases, 32 AES cases and 68 batch cases; native exhaustive equality covers 65,536 pairs. '
        'Each primary independent audit checks 737 traces and 50,726 per-output checksum items. Separate instrumented proof confirms 28/14 hashes '
        'per equality, with no primary cost rows.',
        '- Generic AES target checks retain eight-lane results and exercise borrowed/in-place narrow-width methods within the same 32-case '
        f'endpoint schema: {checked_results:,} checked block results across 256 distinct key/input lane pairs per image. These include repeated '
        'cross-API comparisons, not that many unique vectors. Hardware-lowering qualification remains scoped by the independent source/target review; '
        'these correctness probes are distinct from GC public-zero performance rows.',
        '- The optional byte-vector AES path uses secret-index register swizzles. Its constant-time claim depends on hardware register-swizzle '
        'lowering; source equivalence or native emulation does not establish a universal-host guarantee. Read the exact measured-host review before '
        'using that claim outside the qualified runtime.',
        '- Frozen GC suite `' + SUITE + '` and all existing PRG domains remain unchanged. Standalone ChaCha profiles retain null GC suite IDs. '
        'Wasm64 IC OT integration/full IC protocol remain blocked, with no fresh OT costs; pinned portable/WASI OT evidence is separate. '
        'Network measurements, wall-time statistics and peak live heap remain null.', '', 'Frozen identities:', '']
    lines += table(['Image', 'Prepared Wasm SHA256', 'Actual features'],
                   [[name, '`' + data.artifact['wasmSha256'] + '`', ', '.join(data.artifact['features'])]
                    for name, data in [('Control', control), ('Selected', selected)]])
    sizes = [['Round4 selected', f"{oldaudit['artifact']['wasm_bytes']:,}"]]
    if args.screen:
        screen_audit = read(args.screen / 'review/selected-ic-audit.json')
        sizes.append(['Earlier round5 narrow1/2', f"{screen_audit['artifact']['wasm_bytes']:,}"])
    sizes += [[name, f"{audits[key]['artifact']['wasm_bytes']:,}"] for name, key in
              [('Fresh round5 control', 'control'), ('Chosen narrow widths', 'selected')]]
    lines += ['', *table(['Prepared image', 'Actual Wasm bytes'], sizes), '',
              'These sizes belong to complete prepared images, including their correctness probe code; they are not isolated kernel byte estimates.']
    diagnostic = read(args.evidence / 'round5/narrow-aes/selected-profile/summary.json')
    profile_root = args.evidence / 'round5/narrow-aes/selected-profile'
    profile_review = read(profile_root / 'review/source-profile-audit.json')
    cohort_review = read(profile_root / 'review/cohort-audit.json')
    need(profile_review['status'] == cohort_review['status'] == 'PASS'
         and profile_review['prepared_image'] == selected.artifact['wasmSha256']
         and profile_review['cohort_audit_sha256'] == sha(profile_root / 'review/cohort-audit.json')
         and cohort_review['result_sha256'] == sha(profile_root / 'results.json')
         and cohort_review['traces']['trace_count'] == 41, 'Incomplete separate diagnostic audit')
    need(diagnostic['runner_status'] == 'PASS' and diagnostic['installed_sha256'] == selected.artifact['wasmSha256']
         and diagnostic['complete_charge_ledger'] is True and diagnostic['stack_attribution'] == 'partial',
         'Different or incorrectly scoped diagnostic profile')
    population = diagnostic['profiled_population']
    need(population['body_instructions'] == selected.row('eq8-evaluate-gate-only')['raw_cost'],
         'Profiled body differs from primary population')
    coverage = diagnostic['source_coverage']
    lines += ['', 'A separately audited [evaluator diagnostic](' + link + '/selected-profile/summary.json) uses actual N=1/10/100/1000, '
        'with one N1000 source profile. Its charge ledger is complete, while stack details are truncated/partial: '
        f"{diagnostic['captured_stacks']} captured stacks, {diagnostic['captured_stack_charges']} captured stack charges and "
        f"{diagnostic['retained_boundary_rows']} retained boundary rows. Source locations cover "
        f"{coverage['points_with_archived_source']}/{coverage['queried_points']} queried points. "
        f"The filtered N1000 call has body {int(population['body_instructions']):,} / whole {int(population['whole_update_instructions']):,}; "
        f"the complete primary whole is {int(selected.row('eq8-evaluate-gate-only')['whole_message_cost']):,}. "
        'Boundary/stack attribution does not provide exact line or component costs, and these diagnostic calls do not replace primary samples.']
    lines += ['', 'Exact archived source inputs, not parent commits alone, identify these builds. SDK commit `' + selected.host['source']['sdk_commit']
        + '` and the frozen SDK/runtime/allocator closure match round4. PocketIC normal13 executable SHA256 is `' + PIC + '`. '
        'Primary instrumentation is disabled.', '',
        'Evidence: [control JSON](' + link + '/control-results/results.json), [selected JSON](' + link + '/selected-results/results.json), '
        '[CSV](' + link + '/selected-results/results.csv), [source/artifact manifest](' + link + '/manifest.json), '
        '[independent review](' + link + '/review/IC-REVIEW.txt) and [proof scope](' + link + '/README.md). Full raw originals remain at '
        '`/srv/shared/code/newstack/playground/gc-20261031/round5-four-aes-001`; the earlier checkpoint remains at '
        '`/srv/shared/code/newstack/playground/gc-20261031/round5-narrow-aes-001`. Curated gzip files are storage encodings; '
        'installation receipts retain original transport identities.', '', '```sh',
        'python3 benches/crypto/garbled-circuit/report_round5.py', '```', '']
    return '\n'.join(lines), {'format': 'gc-round5-report-v1', 'rows': exact,
        'inputs': {name: {'results_sha256': sha(data.path / 'results.json'), 'artifact': data.artifact}
                   for name, data in [('control', control), ('selected', selected), ('counter', counter)]}}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--repo-root', type=Path, default=Path(__file__).resolve().parents[3])
    for name in ('evidence', 'round4', 'control', 'selected', 'counter', 'native', 'review', 'screen', 'output', 'json'):
        p.add_argument('--' + name, type=Path)
    p.add_argument('--selected-features', default=','.join(sorted(FEATURES | {'aes-narrow'})))
    p.add_argument('--narrow-widths', choices=('1,2', '1,2,4'), default='1,2,4')
    args = p.parse_args()
    if args.evidence is None:
        args.evidence = args.repo_root / 'research/crypto/experiments/2026-10-31-garbled-circuit'
    defaults = {'round4': args.evidence / 'round4/query-batch', 'control': args.evidence / 'round5/narrow-aes/control-results',
                'selected': args.evidence / 'round5/narrow-aes/selected-results', 'counter': args.evidence / 'round5/narrow-aes/counter-checks',
                'native': args.evidence / 'round4/query-batch/native-reference.json', 'review': args.evidence / 'round5/narrow-aes/review',
                'screen': args.evidence / 'round5/narrow-aes-screen',
                'output': args.repo_root / 'research/crypto/benchmarks/2026-10-31-garbled-circuit-round5.md'}
    for name, value in defaults.items():
        if getattr(args, name) is None:
            setattr(args, name, value)
    report, exact = generate(args)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(report)
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(json.dumps(exact, indent=2) + '\n')
    print(args.output)


if __name__ == '__main__':
    main()
