#!/usr/bin/env python3
"""Compare saved Minima b20/candidate gates. No builds or actor calls."""
import argparse
import csv
import hashlib
import importlib.util
import json
from fractions import Fraction
from pathlib import Path


HERE = Path(__file__).resolve().parent
ROOT = next(parent for parent in HERE.parents if (parent / 'ver1').is_dir() and (parent / 'research').is_dir())
HELPER = ROOT / 'research/experiments/2026-10-22-minima-all-collections/tooling/compare-matched.py'
spec = importlib.util.spec_from_file_location('matched', HELPER)
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
m.METRICS['heapPageFees'] += ('heapPageAccessInstructions',)
METRIC_KEYS = {key for names in m.METRICS.values() for key in names}
PERFORMANCE_KEYS = METRIC_KEYS | {
    'tracePath', 'hostMillis', 'hostWindowMillis', 'cycleDebit', 'scope', 'hostTimeScope',
}
BODY = {'body_instructions', 'bodyCounter0'}
TRAFFIC = {'stable_reads', 'stable_writes', 'stable_read_bytes', 'stable_write_bytes'}
ARTIFACTS = {}
LANES = {'core': ('results.json', 159), 'sketches': ('results.json', 150),
         'papers': ('result.json', 32), 'operations': ('results.json', 37)}


def require(value, message):
    if not value:
        raise ValueError(message)


def business(row):
    result = {key: value for key, value in row.items() if key not in PERFORMANCE_KEYS}
    if 'replies' in result:
        result['replies'] = [{key: value for key, value in reply.items() if key not in BODY}
                             for reply in result['replies']]
    return result


def source_map(manifest, root):
    external = [old for old, new in manifest['canonicalBuild']['debug']['path_remappings']
                if new != '/icrustmem']
    result = {}
    for entry in manifest['sources']:
        path = entry['path']
        require(Path(path).name != 'game_of_compute_and_memory.md', 'Protected file is never an input')
        if path.startswith(root + '/') and not any(path == p or path.startswith(p + '/') for p in external):
            key = path[len(root) + 1:]
            require(key not in result or result[key] == entry['sha256'], 'Conflicting source ' + key)
            result[key] = entry['sha256']
    return result


def artifact(receipt):
    path = str(Path(receipt['manifestPath']).absolute())
    if path not in ARTIFACTS:
        saved = dict(m.artifact(receipt))
        manifest = m.load(path)
        root = str(Path(manifest['canonicalBuild']['manifest_path']).parent.parent.parent)
        saved.update(recordedRoot=root, projectInputHashes=source_map(manifest, root))
        ARTIFACTS[path] = saved
    saved = ARTIFACTS[path]
    # A repeated use of one artifact must not bypass any receipt check.
    for key, pin in [('manifestSha256', 'manifestPin'), ('wasmSha256', 'wasmPin'),
                     ('interfaceSha256', 'interfacePin')]:
        require(receipt[key] == saved[pin]['sha256'], 'Conflicting cached ' + key)
    for key, pin in [('manifestPath', 'manifestPin'), ('wasmPath', 'wasmPin'),
                     ('interfacePath', 'interfacePin')]:
        if key in receipt:
            require(str(Path(receipt[key]).absolute()) == saved[pin]['path'], 'Conflicting cached ' + key)
    for key in ['features', 'commit']:
        require(receipt[key] == saved[key], 'Conflicting cached ' + key)
    return saved


def provenance(records, root):
    records = records if isinstance(records, list) else [dict(value, path=value.get('path', key))
                                                       for key, value in records.items()]
    result = {}
    for record in records:
        path = record['path']
        require(path.startswith(root + '/'), 'Unknown provenance root ' + path)
        key = path[len(root) + 1:]
        require(key not in result or result[key] == record['sha256'], 'Conflicting provenance ' + key)
        result[key] = record['sha256']
    return result


def source_proof(before, after, plan):
    x, y = before['projectInputHashes'], after['projectInputHashes']
    changes = m.source_changes(x, y)
    expected = {row['path']: row for row in plan['sourceChanges']}
    for side, sources in [('before', x), ('after', y)]:
        for path, sha in sources.items():
            if path.startswith(('bench/minima/', 'bench/minima-papers/')) and path.endswith(('.rs', '.toml', '.lock')):
                require(plan['fixtureInputs'][side].get(path) == sha, side + ': unreviewed fixture ' + path)
    for change in changes:
        path = change['path']
        if path.endswith(('.rs', '.toml', '.lock')):
            require(expected.get(path) == change, 'Unreviewed compiled source change ' + path)
            require(path.startswith(('ver1/crates/cdk-rsx-engine-minima/',
                                     'ver1/crates/cdk-rsx-collections-minima/'))
                    or path in plan['fixtureChanges'], 'Shared SDK/Cargo change ' + path)
    return {'status': 'PASS', 'mode': 'Exact dated fixture/source hashes; explicit reviewed API substitutions',
            'projectSourceChanges': changes,
            'compiledFixtureChanges': [row for row in changes if row['path'] in plan['fixtureChanges']],
            'fixtureDiffPin': m.pinned(HERE / plan['fixtureDiff']['file'], plan['fixtureDiff']['sha256']),
            'beforeProjectInputHashesSha256': m.digest(x), 'afterProjectInputHashesSha256': m.digest(y),
            'sharedSdkRustCargoUnchanged': True,
            'scope': 'Pins source hashes/archives. This comparator does not replace full archived-source or raw-trace qualification.'}


def load_side(root, lane, plan, side):
    directory = Path(root) / (lane + '-run')
    filename, count = LANES[lane]
    result = m.load(directory / filename)
    require(result['status'] == 'PASS' and len(result['rows']) == count, lane + ': incomplete gate')
    require(not (directory / 'failure.json').exists(), lane + ': failure receipt exists')
    if lane == 'papers':
        receipts = {key: result[name] for key, name in [('normal', 'primaryArtifact'),
                    ('io', 'diagnosticArtifact'), ('reject', 'rejectedArtifact')]}
    elif lane == 'operations':
        receipts = {'normal': result['artifact']}
    else:
        receipts = result['artifacts']
    artifacts = {key: artifact(value) for key, value in receipts.items()}
    normal = artifacts['normal']
    if side == 'before':
        require(m.PINS[str((directory / filename).absolute())]['sha256'] == plan['baselineResults'][lane]['sha256'],
                lane + ': frozen baseline result changed')
    else:
        require(normal['commit'] == plan['candidateCommit'], lane + ': unexpected candidate build commit')
    for value in artifacts.values():
        for path, sha in value['projectInputHashes'].items():
            if path.startswith(('bench/minima/', 'bench/minima-papers/')) and path.endswith(('.rs', '.toml', '.lock')):
                require(plan['fixtureInputs'][side].get(path) == sha, side + ': unreviewed fixture ' + path)
    hashes = provenance(result['provenance'], normal['recordedRoot'])
    host = {key: value for key, value in hashes.items() if key.endswith(('.mjs', '.json'))}
    require(host == plan['hostInputs'][lane][side], lane + ': unknown host protocol hash/set')
    protocol = {'hostInputHashes': host}
    host_path = directory / 'host-receipt.json'
    if host_path.exists():
        receipt = m.load(host_path)
        require(receipt['provenance'] == result['provenance'], lane + ': host provenance conflict')
        protocol.update({key: receipt[key] for key in ['node', 'hostChecks', 'population', 'seedBatch',
                                                       'samples', 'starts', 'selected'] if key in receipt})
    if lane == 'papers':
        protocol.update({key: result[key] for key in ['population', 'samples']})
    if lane == 'sketches':
        require(result['baselineRestorationChecked'] is True and result['sketchOwnerOnly'] is True,
                'Sketch restoration not qualified')
    lifecycle = result.get('lifecycle', [])
    require(all(item.get('status') == 'PASS' for item in lifecycle), lane + ': lifecycle failure')
    require(len(lifecycle) == {'core': 5, 'sketches': 4, 'papers': 9, 'operations': 0}[lane],
            lane + ': lifecycle count changed')
    runtime = m.session(directory)
    m.pinned(directory / 'session/computation-catalog.json', runtime['catalogSha256'])
    require(runtime['binarySha256'] == plan['picSha256'], 'Unexpected PocketIC executable')
    return {'directory': str(directory), 'result': result,
            'resultPin': m.PINS[str((directory / filename).absolute())], 'artifacts': artifacts,
            'protocol': protocol, 'session': runtime,
            'sessionReceiptPin': m.pinned(directory / 'session/receipt.json'),
            'shutdownPin': m.pinned(directory / 'session/shutdown.json'),
            'lifecycle': lifecycle, 'memory': m.memory(directory),
            'profileCount': len(result['profiles'])}


def family(lane, row):
    if lane == 'operations':
        if row['method'] == 'lookup':
            return {1: 'SlotArena', 9: 'FrozenPrefixSums'}[row['kind']]
        return {0: 'FixedVec', 1: 'FixedVec', 2: 'BlockedBloomFilter', 3: 'MinimaHll',
                4: 'MinimaHll', 5: 'CountMinSketch', 6: 'CuckooFilter',
                7: 'FrozenHashMap', 8: 'FrozenHashSet', 9: 'FrozenSortedMap'}[row['kind']]
    return m.family(lane, row)


def compare_rows(lane, before, after, plan, identity=False):
    require(len({row['label'] for row in before}) == len(before), 'Duplicate before label')
    require([r['label'] for r in before] == [r['label'] for r in after], lane + ': request row order/set changed')
    rows = []
    for a, b in zip(before, after):
        label = a['label']
        clean_a, clean_b = business(a), business(b)
        require(clean_a == clean_b, lane + ': request/business reply mismatch at ' + label)
        require(a['samples'] == b['samples'] == 32, label + ': sample count changed')
        n = len(a.get('replies', []))
        require(n == (0 if label.startswith('noop') else 32), label + ': missing saved replies')
        alternate = None if identity else plan['equivalentWorkRows'].get(lane + '/' + label)
        metrics = {name: m.delta(m.metric(a, name), m.metric(b, name)) for name in m.METRICS}
        require(metrics['instructions']['before'] is not None, label + ': missing complete endpoint metric')
        rows.append({'lane': lane, 'family': family(lane, a), 'label': label,
                     'match': 'equivalent-business-work-different-library-api' if alternate else 'same-existing-api-and-requests',
                     'apiChange': alternate, 'businessRepliesEqual': True, 'savedReplyCount': n,
                     'businessReplySha256': m.digest(clean_a.pop('replies', [])), 'work': clean_a,
                     'metrics': metrics, 'beforeTracePath': a['tracePath'], 'afterTracePath': b['tracePath']})
    return rows


def paper_diagnostics(before, after, plan, identity=False):
    require([r['label'] for r in before] == [r['label'] for r in after] and len(before) == 32,
            'Paper diagnostic request set changed')
    output = []
    for a, b in zip(before, after):
        for key in ['label', 'kind', 'mode', 'count', 'start']:
            require(a[key] == b[key], 'Paper diagnostic work changed ' + key)
        clean = lambda reply: {key: value for key, value in reply.items() if key not in BODY | TRAFFIC}
        require(clean(a['result']) == clean(b['result']), 'Paper diagnostic business reply changed ' + a['label'])
        traffic = {key: {'before': a['result'][key], 'after': b['result'][key],
                         'delta': str(int(b['result'][key]) - int(a['result'][key]))} for key in sorted(TRAFFIC)}
        output.append({'label': a['label'], 'kind': a['kind'], 'mode': a['mode'], 'count': a['count'],
                       'start': a['start'], 'businessReplyEqual': True, 'providerTraffic': traffic,
                       'beforeTracePath': a['tracePath'], 'afterTracePath': b['tracePath']})
    return {'scope': 'Separate io-counts companion, one fresh call per scenario. Collection-provider calls/bytes only; not exhaustive IC API counts, primary endpoint costs, allocation or growth.',
            'rows': output}


def compare_lane(lane, plan, before_root, after_root, identity=False):
    before = load_side(before_root, lane, plan, 'before')
    after = load_side(after_root, lane, plan, 'before' if identity else 'after')
    require(before['session'] == after['session'], lane + ': runtime/settings mismatch')
    require(before['protocol'] == after['protocol'], lane + ': population/preparation/host protocol changed')
    proofs = {}
    for key, x in before['artifacts'].items():
        y = after['artifacts'][key]
        require(x['canonicalSignature'] == y['canonicalSignature'], lane + ': build flags/compiler mismatch')
        require(x['interfacePin']['sha256'] == y['interfacePin']['sha256'], lane + ': public Wire schema changed')
        proofs[key] = {'status': 'PASS', 'mode': 'identity self-check'} if identity else source_proof(x, y, plan)
    rows = compare_rows(lane, before['result']['rows'], after['result']['rows'], plan, identity)
    strip = lambda value: {key: item for key, item in value.items() if key != 'result'}
    output = {'name': lane, 'status': 'PASS', 'before': strip(before), 'after': strip(after),
              'sourceProof': proofs, 'rows': rows}
    if lane == 'papers':
        output['providerDiagnostics'] = paper_diagnostics(before['result']['diagnostic'], after['result']['diagnostic'], plan, identity)
    return output


def counts(rows, metric):
    values = [Fraction(r['metrics'][metric]['deltaMean']) for r in rows
              if r['metrics'][metric]['deltaMean'] is not None]
    return {'lower': sum(x < 0 for x in values), 'equal': sum(x == 0 for x in values),
            'higher': sum(x > 0 for x in values)}


def coverage(rows):
    output = []
    for name in m.FAMILIES:
        selected = [r for r in rows if r['family'] == name]
        require(selected, 'Unmeasured family ' + name)
        percentages = [Fraction(r['metrics']['instructions']['percent']) for r in selected]
        deltas = [Fraction(r['metrics']['instructions']['deltaMean']) for r in selected]
        output.append({'family': name, 'rows': len(selected), 'lanes': sorted({r['lane'] for r in selected}),
                       'sameApiRows': sum(r['apiChange'] is None for r in selected),
                       'equivalentWorkRows': sum(r['apiChange'] is not None for r in selected),
                       'instructionPercentMin': m.rational(min(percentages)),
                       'instructionPercentMax': m.rational(max(percentages)),
                       'instructionMeanDeltaMin': m.rational(min(deltas)),
                       'instructionMeanDeltaMax': m.rational(max(deltas)),
                       **{key: counts(selected, key) for key in m.METRICS}})
    return output


def publish(report, directory):
    directory.mkdir(parents=True, exist_ok=False)
    rows = [row for lane in report['lanes'] for row in lane['rows']]
    require(len(rows) == 378 and sum(r['savedReplyCount'] for r in rows) == 12064, 'Incomplete378-row/reply denominator')
    report['familyCoverage'] = coverage(rows)
    report['summary'] = {'families': 26, 'rows': len(rows), 'savedRepliesCompared': 12064,
                         'sameApiRows': sum(r['apiChange'] is None for r in rows),
                         'equivalentWorkRows': sum(r['apiChange'] is not None for r in rows),
                         **{key: counts(rows, key) for key in m.METRICS}}
    report['regressions'] = [{key: r[key] for key in ['lane', 'family', 'label', 'match', 'metrics']}
                             for r in rows if Fraction(r['metrics']['instructions']['deltaMean']) > 0]
    report['pageFeeRegressions'] = [{key: r[key] for key in ['lane', 'family', 'label', 'match', 'metrics']}
                                    for r in rows if Fraction(r['metrics']['heapPageFees']['deltaMean']) > 0]
    report['inputs'] = sorted(m.PINS.values(), key=lambda pin: pin['path'])
    (directory / 'comparison.json').write_text(json.dumps(report, indent=2) + '\n')
    columns = ['lane', 'family', 'label', 'match', 'method', 'kind', 'mode', 'count', 'samples', 'savedReplyCount']
    for name in m.METRICS:
        columns += [f'{name}_{part}' for part in ['before', 'after', 'delta', 'percent']]
    with (directory / 'functions.csv').open('w', newline='') as stream:
        writer = csv.DictWriter(stream, fieldnames=columns)
        writer.writeheader()
        for row in rows:
            record = {key: row[key] for key in ['lane', 'family', 'label', 'match', 'savedReplyCount']}
            record.update({key: row['work'].get(key, 'measure' if key == 'method' and row['lane'] == 'papers' else '')
                           for key in ['method', 'kind', 'mode', 'count', 'samples']})
            for name, value in row['metrics'].items():
                for side in ['before', 'after']:
                    record[f'{name}_{side}'] = m.rational(m.mean(value[side])) if value[side] else ''
                record[f'{name}_delta'] = value['deltaMean']
                record[f'{name}_percent'] = value['percent']
            writer.writerow(record)
    lines = ['# b20 to next candidate: provisional measured coverage', '',
             'Saved complete endpoint means; negative change means fewer instructions. Each lane preserves its own population and preparation. Body counters are diagnostic. No no-op subtraction or cross-lane averaging.', '',
             '| Family | Rows (different API) | Endpoint lower/equal/higher | All-row endpoint change min…max | Heap fees lower/equal/higher |',
             '| --- | ---: | --- | --- | --- |']
    triple = lambda value: '/'.join(str(value[k]) for k in ['lower', 'equal', 'higher'])
    for item in report['familyCoverage']:
        span = f"{float(item['instructionPercentMin']):.4f}%…{float(item['instructionPercentMax']):.4f}%"
        lines.append(f"| {item['family']} | {item['rows']} ({item['equivalentWorkRows']}) | {triple(item['instructions'])} | {span} | {triple(item['heapPageFees'])} |")
    lines += ['', 'All per-function rows and body/page fields are in functions.csv. Exact statistics, saved-reply digests, source/build/host/session pins and the separate32-row paper provider-I/O comparison are in comparison.json.', '',
              'Seven reviewed rows use equivalent business work through different library APIs: three sorted build/verify/drop sizes, graph cutset8/32, SetSketch duplicate32 and QSketch duplicate32. Their preparation and sorting remain inside the measured endpoint. The graph count1 row stays scalar.', '',
              f"Instruction regressions: {len(report['regressions'])}. Every positive per-row delta remains in the CSV/JSON; no family aggregate hides them.", '',
              f"Heap-page-fee regressions: {len(report['pageFeeRegressions'])}. Their complete endpoint deltas remain separate.", '',
              'This offline comparison checks saved results and dated source/protocol pins. Independent raw-trace/source audits and actual runner assertions retain their own scope; this report does not claim to rerun them.', '']
    (directory / 'coverage.md').write_text('\n'.join(lines))
    return report['summary']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--config', type=Path, default=HERE / 'comparison-plan.json')
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--identity-self-check', action='store_true')
    args = parser.parse_args()
    plan = m.load(args.config)
    m.pinned(HELPER, plan['helperSha256'])
    m.pinned(Path(__file__))
    after = plan['baselineRoot'] if args.identity_self_check else plan['candidateRoot']
    report = {'format': 'minima-next-matched-functions-v1',
              'status': 'IDENTITY_SELF_CHECK_PASS' if args.identity_self_check else 'PASS',
              'baselineSource': plan['baselineCommit'], 'candidateSource': plan['candidateCommit'],
              'candidateReviewedSourceCommit': plan.get('candidateSourceCommit', plan['candidateCommit']),
              'excludedPrimaryReplyFields': sorted(BODY),
              'lanes': [compare_lane(lane, plan, plan['baselineRoot'], after, args.identity_self_check) for lane in LANES]}
    summary = publish(report, args.out.absolute())
    print(json.dumps({'status': report['status'], 'output': str(args.out.absolute()), **summary}))


if __name__ == '__main__':
    main()
