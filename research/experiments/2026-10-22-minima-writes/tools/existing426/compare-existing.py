#!/usr/bin/env python3
"""Offline round-four versus write-round comparison; no builds or actor calls."""
import argparse
import csv
import gzip
import hashlib
import importlib.util
import json
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
MAIN = Path('/srv/shared/code/icrustmem')
PREVIOUS_TOOL = MAIN / 'playground/minima-r4-20261022/tools/compare-round.py'
HELPER = MAIN / 'research/experiments/2026-10-22-minima-all-collections/tooling/compare-matched.py'
spec = importlib.util.spec_from_file_location('qualified_round_four', PREVIOUS_TOOL)
previous = importlib.util.module_from_spec(spec)
spec.loader.exec_module(previous)
m = previous.m
require = previous.require
LANES = {'core': ('results.json', 159, 5, 17), 'sketches': ('results.json', 150, 4, 9),
         'papers': ('result.json', 32, 9, 13), 'operations': ('results.json', 37, 0, 6),
         'batches': ('results.json', 48, 0, 3)}
BODY = previous.BODY


def records(provenance, host_root):
    # Host paths and guest manifest paths are distinct authority inputs.
    return previous.provenance(provenance, host_root)


def artifact(receipt, manifest_root):
    value = previous.artifact(receipt)
    require(value['recordedRoot'] == manifest_root,
            f"Guest manifest root {value['recordedRoot']} != explicit {manifest_root}")
    return value


def load_side(plan, lane, side):
    root = plan['roots'][side]
    directory = Path(root['resultRoot']) / (lane + '-run')
    filename, row_count, lifecycle_count, profile_count = LANES[lane]
    result = m.load(directory / filename)
    require(result['status'] == 'PASS' and len(result['rows']) == row_count, lane + ': incomplete gate')
    require(not (directory / 'failure.json').exists(), lane + ': failure receipt exists')
    if lane == 'papers':
        receipts = {key: result[name] for key, name in [('normal', 'primaryArtifact'),
                    ('io', 'diagnosticArtifact'), ('reject', 'rejectedArtifact')]}
    elif lane in {'operations', 'batches'}:
        receipts = {'normal': result['artifact']}
    else:
        receipts = result['artifacts']
    artifacts = {key: artifact(value, root['manifestRoot']) for key, value in receipts.items()}
    for key, value in artifacts.items():
        require(value['commit'] == root['commit'], lane + '/' + key + ': unexpected build commit')
        for path, sha in value['projectInputHashes'].items():
            require(plan['sourceInputs'][side].get(path) == sha,
                    side + ': unreviewed source input/hash ' + path)
            if path.startswith(('bench/minima/', 'bench/minima-papers/')) and path.endswith(('.rs', '.toml', '.lock')):
                require(plan['fixtureInputs'][side].get(path) == sha, side + ': unreviewed fixture ' + path)
    result_pin = m.PINS[str((directory / filename).absolute())]
    if side == 'before':
        require(result_pin['sha256'] == plan['baselineResults'][lane]['sha256'], lane + ': baseline changed')
    hosts = records(result['provenance'], root['hostRoot'])
    require(hosts == plan['hostInputs'][lane][side], lane + ': unknown host protocol input/hash')
    protocol = {}
    host_path = directory / 'host-receipt.json'
    if host_path.exists():
        host = m.load(host_path)
        require(host['provenance'] == result['provenance'], lane + ': conflicting host receipt')
        protocol.update({key: host[key] for key in ['node', 'hostChecks', 'population', 'seedBatch',
                                                   'samples', 'starts', 'selected'] if key in host})
    if lane in {'papers', 'batches'}:
        protocol.update({key: result[key] for key in ['population', 'samples']})
    if lane == 'batches':
        protocol['starts'] = result['starts']
    if lane == 'sketches':
        require(result['baselineRestorationChecked'] is True and result['sketchOwnerOnly'] is True,
                'Sketch restoration not qualified')
    lifecycle = result.get('lifecycle', [])
    require(len(lifecycle) == lifecycle_count and all(x.get('status') == 'PASS' for x in lifecycle),
            lane + ': lifecycle count/failure')
    require(len(result['profiles']) == profile_count, lane + ': bounded profile set changed')
    require(all(str(x['observerInstructionDelta']) == '0' for x in result['profiles']),
            lane + ': profile observer delta')
    runtime = m.session(directory)
    m.pinned(directory / 'session/computation-catalog.json', runtime['catalogSha256'])
    require(runtime['binarySha256'] == plan['picSha256'], 'Unexpected PocketIC executable')
    return {'directory': str(directory), 'result': result, 'resultPin': result_pin,
            'explicitManifestRoot': root['manifestRoot'], 'explicitHostRoot': root['hostRoot'],
            'artifacts': artifacts, 'hostInputHashes': hosts, 'protocol': protocol, 'session': runtime,
            'sessionReceiptPin': m.pinned(directory / 'session/receipt.json'),
            'shutdownPin': m.pinned(directory / 'session/shutdown.json'), 'lifecycle': lifecycle,
            'memory': m.memory(directory), 'profileCount': profile_count}


def audit_primary(lane, row):
    path = Path(row['tracePath'])
    path = path / 'trace.json.gz' if path.is_dir() else path
    if path.name == 'receipt.json':
        path = path.with_name('trace.json.gz')
    compressed = m.read(path)
    receipt = m.load(path.with_name('receipt.json'))
    require(hashlib.sha256(compressed).hexdigest() == receipt['gzipSha256'], str(path) + ': gzip hash')
    raw = gzip.decompress(compressed)
    require(hashlib.sha256(raw).hexdigest() == receipt['rawSha256'], str(path) + ': raw hash')
    trace = json.loads(raw)
    require(not trace['truncated'] and int(trace['dropped_executions']) == 0
            and int(trace['dropped_instructions']) == 0 and not trace['dropped_instructions_incomplete'],
            str(path) + ': incomplete executions')
    require(not trace['runtime_costs_truncated'] and not trace['runtime_cost_totals_incomplete'],
            str(path) + ': incomplete runtime costs')
    executions = trace['executions']
    require(len(executions) == row['samples'] == 32, str(path) + ': wrong physical execution count')
    method = 'measure' if lane == 'papers' else row['method']
    count = lambda spans: sum(int(end) - int(start) for start, end in spans)
    for execution in executions:
        require(execution['disposition']['state'] == 'committed'
                and execution['attempt']['status'] == 'completed'
                and execution['api_type'] == 'update'
                and execution['function'] == 'canister_update ' + method
                and execution['outcome'] == 'reply' and not execution['detail_truncated'],
                str(path) + ': unexpected/incomplete physical execution')
    values = {'instructions': [int(e['instructions']) for e in executions],
              'heapPageFees': [int(e['page_access_instructions']) for e in executions],
              'accessedHeapRegions': [count(e['accessed_pages']) for e in executions],
              'dirtyHeapRegions': [count(e['dirty_pages']) for e in executions]}
    replies = row.get('replies', [])
    if replies:
        values['bodyCounter0'] = [int(next(reply[key] for key in BODY if key in reply)) for reply in replies]
    for name, numbers in values.items():
        stats = m.metric(row, name)
        require(stats is not None and m.mean(stats) == Fraction(sum(numbers), len(numbers))
                and int(stats['total']) == sum(numbers) and int(stats['min']) == min(numbers)
                and int(stats['max']) == max(numbers), str(path) + ': inconsistent ' + name)
    return {'status': 'PASS', 'physicalExecutions': len(executions),
            'tracePin': m.PINS[str(path.absolute())], 'receiptPin': m.PINS[str(path.with_name('receipt.json').absolute())],
            'scope': 'Primary committed execution count and saved instruction/page/body statistics recomputed. '
                     'No hard-coded page fee; bounded profile stack/model attribution remains separate.'}


def family(lane, row):
    if lane == 'batches':
        return {3: 'FrozenHashMap', 4: 'FrozenSortedMap', 10: 'FrozenHashSet'}[row['kind']]
    return previous.family(lane, row)


def compare_lane(plan, lane, identity=False, audit=True):
    before = load_side(plan, lane, 'before')
    after = load_side(plan, lane, 'before' if identity else 'after')
    require(before['session'] == after['session'], lane + ': runtime/settings changed')
    require(before['protocol'] == after['protocol'], lane + ': population/preparation/protocol changed')
    proof = {}
    for key, value in before['artifacts'].items():
        other = after['artifacts'][key]
        require(value['canonicalSignature'] == other['canonicalSignature'], lane + ': compiler/build flags changed')
        require(value['interfacePin']['sha256'] == other['interfacePin']['sha256'], lane + ': public Wire changed')
        require(set(value['projectInputHashes']) == set(other['projectInputHashes']),
                lane + ': source input set changed')
        if not identity:
            expected = {row['path']: row for row in plan['sourceChanges']}
            for change in m.source_changes(value['projectInputHashes'], other['projectInputHashes']):
                require(expected.get(change['path']) == change,
                        lane + ': unreviewed source change ' + change['path'])
        proof[key] = {'status': 'PASS', 'mode': 'identity check'} if identity else previous.source_proof(value, other, plan)
    old_rows, new_rows = before['result']['rows'], after['result']['rows']
    require(len({r['label'] for r in old_rows}) == len(old_rows), lane + ': duplicate labels')
    require([r['label'] for r in old_rows] == [r['label'] for r in new_rows], lane + ': request row order/set')
    rows = []
    for left, right in zip(old_rows, new_rows):
        clean_left, clean_right = previous.business(left), previous.business(right)
        require(clean_left == clean_right, lane + ': request/business mismatch ' + left['label'])
        replies = len(left.get('replies', []))
        require(replies == (0 if left['label'].startswith('noop') else 32), left['label'] + ': saved reply count')
        row = {'lane': lane, 'family': family(lane, left), 'label': left['label'],
               'match': 'same-existing-api-and-requests', 'businessRepliesEqual': True, 'savedReplyCount': replies,
               'businessReplySha256': m.digest(clean_left.pop('replies', [])), 'work': clean_left,
               'metrics': {name: m.delta(m.metric(left, name), m.metric(right, name)) for name in m.METRICS},
               'beforeTracePath': left['tracePath'], 'afterTracePath': right['tracePath']}
        require(row['metrics']['instructions']['before'] is not None, left['label'] + ': no complete metric')
        if audit:
            row['primaryTraceAudit'] = {'before': audit_primary(lane, left), 'after': audit_primary(lane, right)}
        rows.append(row)
    strip = lambda side: {key: value for key, value in side.items() if key != 'result'}
    output = {'name': lane, 'status': 'PASS', 'before': strip(before), 'after': strip(after),
              'sourceProof': proof, 'rows': rows}
    if lane == 'papers':
        output['providerDiagnostics'] = previous.paper_diagnostics(before['result']['diagnostic'],
                                                                  after['result']['diagnostic'], plan)
    return output


def publish(report, out):
    rows = [row for lane in report['lanes'] for row in lane['rows']]
    require(len(rows) == 426 and sum(r['savedReplyCount'] for r in rows) == 13600, 'Incomplete426/reply denominator')
    families = []
    for name in m.FAMILIES:
        selected = [row for row in rows if row['family'] == name]
        require(selected, 'Missing family ' + name)
        percentages = [Fraction(r['metrics']['instructions']['percent']) for r in selected]
        families.append({'family': name, 'rows': len(selected),
                         'instructionPercentMin': m.rational(min(percentages)),
                         'instructionPercentMax': m.rational(max(percentages)),
                         **{key: previous.counts(selected, key) for key in m.METRICS}})
    report['familyCoverage'] = families
    control_rows = [row for row in rows if row['family'].startswith('control:')]
    require(len(control_rows) == 43, 'Control row set changed')
    report['controlCoverage'] = [{'family': name, 'rows': len(selected),
                                  **{key: previous.counts(selected, key) for key in m.METRICS}}
                                 for name in sorted({row['family'] for row in control_rows})
                                 for selected in [[row for row in control_rows if row['family'] == name]]]
    report['summary'] = {'families': 26, 'rows': 426, 'targetFamilyRows': 383, 'controlRows': 43,
                         'savedRepliesCompared': 13600,
                         'primaryPhysicalExecutionsPerSide': 13632,
                         **{key: previous.counts(rows, key) for key in m.METRICS}}
    report['regressions'] = [row for row in rows if Fraction(row['metrics']['instructions']['deltaMean']) > 0]
    report['pageFeeRegressions'] = [row for row in rows if Fraction(row['metrics']['heapPageFees']['deltaMean']) > 0]
    report['inputs'] = sorted(m.PINS.values(), key=lambda pin: pin['path'])
    out.mkdir(parents=True, exist_ok=False)
    (out / 'comparison.json').write_text(json.dumps(report, indent=2) + '\n')
    fields = ['lane', 'family', 'label', 'match', 'method', 'kind', 'mode', 'count', 'samples', 'savedReplyCount']
    for name in m.METRICS:
        fields += [name + '_' + part for part in ['before', 'after', 'delta', 'percent']]
    with (out / 'functions.csv').open('w', newline='') as stream:
        writer = csv.DictWriter(stream, fieldnames=fields)
        writer.writeheader()
        for row in rows:
            record = {key: row[key] for key in ['lane', 'family', 'label', 'match', 'savedReplyCount']}
            record.update({key: row['work'].get(key, 'measure' if key == 'method' and row['lane'] == 'papers' else '')
                           for key in ['method', 'kind', 'mode', 'count', 'samples']})
            for name, metric in row['metrics'].items():
                for side in ['before', 'after']:
                    record[name + '_' + side] = m.rational(m.mean(metric[side])) if metric[side] else ''
                record[name + '_delta'] = metric['deltaMean']
                record[name + '_percent'] = metric['percent']
            writer.writerow(record)
    lines = ['# Qualified round four versus write-round existing cases', '',
             'All426 saved complete endpoint cases, with unchanged requests and business outputs. '
             'No no-op subtraction or cross-lane throughput averaging. Host and guest manifest roots are explicit and separate.', '',
             '| Family | Cases | Lower/equal/higher | Instruction change min…max | Heap fee lower/equal/higher |',
             '| --- | ---: | --- | ---: | --- |']
    triple = lambda value: '/'.join(str(value[k]) for k in ['lower', 'equal', 'higher'])
    for item in families:
        lines.append(f"| {item['family']} | {item['rows']} | {triple(item['instructions'])} | "
                     f"{float(item['instructionPercentMin']):.4f}%…{float(item['instructionPercentMax']):.4f}% | {triple(item['heapPageFees'])} |")
    lines += ['', '| Ordinary collection/control | Cases | Instructions lower/equal/higher | Heap fee lower/equal/higher |',
              '| --- | ---: | --- | --- |']
    for item in report['controlCoverage']:
        lines.append(f"| {item['family']} | {item['rows']} | {triple(item['instructions'])} | {triple(item['heapPageFees'])} |")
    lines += ['', f"Instruction regressions: {len(report['regressions'])}; heap-page-fee regressions: {len(report['pageFeeRegressions'])}.", '',
              'Every case and positive delta is retained in functions.csv/comparison.json. Body counters are diagnostic. '
              'Source/artifact/session/host identities and32 paper provider-I/O diagnostics are pinned. '
              'Primary statistics are recomputed from compressed traces unless explicitly skipped. '
              'Bounded profile stack/model and full archived-source qualification remain separate.', '']
    (out / 'coverage.md').write_text('\n'.join(lines))
    return report['summary']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--config', type=Path, default=HERE / 'comparison-plan.json')
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--identity-self-check', action='store_true')
    parser.add_argument('--skip-primary-trace-audit', action='store_true')
    args = parser.parse_args()
    plan = m.load(args.config)
    m.pinned(HELPER, plan['helperSha256'])
    m.pinned(PREVIOUS_TOOL, plan['previousToolSha256'])
    m.pinned(__file__)
    # Existing source_proof uses a dated patch under HERE; redirect only this
    # imported module variable, never any old packet or old helper on disk.
    previous.HERE = HERE
    report = {'format': 'minima-write-round-existing426-v1',
              'status': 'IDENTITY_SELF_CHECK_PASS' if args.identity_self_check else 'PASS',
              'baselineSource': plan['roots']['before']['commit'],
              'candidateSource': plan['roots']['after']['commit'],
              'excludedPrimaryReplyFields': sorted(BODY),
              'hostProtocolChangeProof': plan['hostProtocolChangeProof'],
              'hostProvenanceLibraryPinsProof': plan['hostProvenanceLibraryPinsProof'],
              'primaryTraceAudit': not args.skip_primary_trace_audit,
              'lanes': [compare_lane(plan, lane, args.identity_self_check, not args.skip_primary_trace_audit) for lane in LANES]}
    print(json.dumps({'status': report['status'], 'out': str(args.out), **publish(report, args.out.absolute())}))


if __name__ == '__main__':
    main()
