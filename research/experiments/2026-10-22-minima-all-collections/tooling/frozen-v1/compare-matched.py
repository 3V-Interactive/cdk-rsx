#!/usr/bin/env python3
"""Offline comparison of pinned Minima gate/trial outputs; never runs canisters."""
import argparse
import csv
import hashlib
import json
from decimal import Decimal, localcontext
from fractions import Fraction
from pathlib import Path


FAMILIES = [
    'FixedVec', 'SlotArena', 'BitmapSet', 'FrozenHashMap', 'FrozenSortedMap',
    'FrozenHashSet', 'FrozenPrefixSums', 'BlockedBloomFilter', 'MinimaHll',
    'CountMinSketch', 'BlockedCountingBloom', 'CuckooFilter', 'FrozenBinaryFuse',
    'FrozenRibbon', 'RatelessIBLT', 'MementoFilter', 'SetSketch',
    'BreadcrumbFilter', 'QSketch', 'OmniSketch', 'DDSketch', 'ExaLogLog',
    'FrozenZor', 'AerisFilter', 'ExternalGraphSketch', 'FrozenPhobic',
]
CORE_KINDS = dict(enumerate([
    'FixedVec', 'SlotArena', 'BitmapSet', 'FrozenHashMap', 'FrozenSortedMap',
    'control:HylixMap', 'control:HylixVec', 'control:HylixSet',
    'control:NyxusMap', 'FrozenPrefixSums', 'FrozenHashSet',
]))
PAPER_KINDS = dict(enumerate(FAMILIES[13:]))
SKETCH_KINDS = dict(enumerate([
    'CountMinSketch', 'BlockedCountingBloom', 'CuckooFilter', 'FrozenBinaryFuse',
    'BlockedBloomFilter', 'FrozenHashSet', 'BlockedBloomFilter',
]))
METRICS = {
    'instructions': ('instructions',),
    'heapPageFees': ('heapPageFees', 'heapFees'),
    'accessedHeapRegions': ('accessedHeapRegions', 'accessed'),
    'dirtyHeapRegions': ('dirtyHeapRegions', 'dirty'),
    'bodyCounter0': ('bodyCounter0', 'body'),
}
METRIC_KEYS = {key for keys in METRICS.values() for key in keys}
PERFORMANCE_KEYS = METRIC_KEYS | {'tracePath', 'hostMillis', 'cycleDebit', 'scope', 'first'}
BODY_FIELDS = {'core': {'body_instructions'}, 'sketches': {'bodyCounter0'},
               'paper-trial': {'body_instructions', 'stable_reads', 'stable_writes',
                               'stable_read_bytes', 'stable_write_bytes'}}
PINS = {}
ARTIFACT_CACHE = {}


def read(path):
    path = Path(path).absolute()
    if path.name == 'game_of_compute_and_memory.md':
        raise ValueError('Protected file is never an input')
    data = path.read_bytes()
    PINS[str(path)] = {'path': str(path), 'bytes': len(data),
                       'sha256': hashlib.sha256(data).hexdigest()}
    return data


def load(path):
    return json.loads(read(path))


def pinned(path, wanted=None):
    read(path)
    record = PINS[str(Path(path).absolute())]
    if wanted is not None:
        assert record['sha256'] == wanted, str(path)
    return record


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(',', ':')).encode()).hexdigest()


def rational(value):
    value = Fraction(value)
    with localcontext() as context:
        context.prec = 50
        text = format(Decimal(value.numerator) / Decimal(value.denominator), 'f')
    return text.rstrip('0').rstrip('.') if '.' in text else text


def mean(stats):
    assert int(stats['samples']) > 0
    assert int(stats['total']) == int(stats['meanNumerator'])
    assert int(stats['samples']) == int(stats['meanDenominator'])
    result = Fraction(int(stats['meanNumerator']), int(stats['meanDenominator']))
    assert result == Fraction(stats['mean'])
    return result


def delta(a, b):
    if a is None or b is None:
        assert a is None and b is None
        return {'before': a, 'after': b, 'deltaMean': None, 'percent': None}
    x, y = mean(a), mean(b)
    return {'before': a, 'after': b, 'deltaMean': rational(y - x),
            'deltaNumerator': str((y - x).numerator),
            'deltaDenominator': (y - x).denominator,
            'percent': rational((y - x) / x * 100) if x else None}


def metric(row, name):
    return next((row[key] for key in METRICS[name] if key in row), None)


def family(adapter, row):
    method = row.get('method')
    if row['label'].startswith('noop'):
        return 'control:noop'
    if adapter == 'core':
        if method == 'bloom_lookup':
            return 'BlockedBloomFilter'
        if method in {'hll_observe', 'hll_estimate'}:
            return 'MinimaHll'
        return CORE_KINDS[row['kind']]
    if adapter == 'sketches':
        if method == 'sketch_mutate':
            return {2: 'BlockedCountingBloom', 3: 'CuckooFilter'}.get(row['kind'], 'CountMinSketch')
        return SKETCH_KINDS[row['kind']]
    return PAPER_KINDS[row['kind']]


def clean_reply(adapter, reply):
    return {key: value for key, value in reply.items() if key not in BODY_FIELDS[adapter]}


def business_row(adapter, row):
    result = {key: value for key, value in row.items() if key not in PERFORMANCE_KEYS}
    if 'replies' in result:
        result['replies'] = [clean_reply(adapter, reply) for reply in result['replies']]
    if 'firstReply' in result:
        result['firstReply'] = clean_reply(adapter, result['firstReply'])
    return result


def project_root(manifest):
    mappings = manifest['canonicalBuild'].get('debug', {}).get('path_remappings', [])
    roots = [old for old, new in mappings if new == '/icrustmem']
    return roots[0] if roots else str(Path(manifest['canonicalBuild']['manifest_path']).parent.parent.parent)


def normalize_path(path, manifest):
    mappings = manifest['canonicalBuild'].get('debug', {}).get('path_remappings', [])
    for old, new in sorted(mappings, key=lambda pair: -len(pair[0])):
        if path == old or path.startswith(old + '/'):
            return new + path[len(old):]
    return path


def artifact(receipt, manifest_path=None):
    path = manifest_path or receipt['manifestPath']
    if path in ARTIFACT_CACHE:
        result = ARTIFACT_CACHE[path]
        assert result['manifestPin']['sha256'] == receipt['manifestSha256']
        return result
    manifest = load(path)
    assert PINS[str(Path(path).absolute())]['sha256'] == receipt['manifestSha256']
    assert manifest['format'] == 'cdk-rsx-typed-root-artifacts-v1'
    assert manifest['sourceUnchangedDuringBuild'] is True
    assert manifest['wasmSha256'] == receipt['wasmSha256']
    stem = str(path).removesuffix('.manifest.json')
    wasm = pinned(receipt.get('wasmPath', stem + '.wasm'), receipt['wasmSha256'])
    wire = pinned(receipt.get('interfacePath', stem + '.wire.json'), receipt['interfaceSha256'])
    archive_record, = [item for item in manifest['outputs'] if item['path'].endswith('.source-archive.json.gz')]
    archive = pinned(archive_record['path'], archive_record['sha256'])
    assert archive['bytes'] == archive_record['bytes']
    sources = {}
    for entry in manifest['sources']:
        logical = normalize_path(entry['path'], manifest)
        if logical.startswith('/icrustmem/'):
            key = logical.removeprefix('/icrustmem/')
            assert key not in sources or sources[key] == entry['sha256']
            sources[key] = entry['sha256']
    canonical = manifest['canonicalBuild']
    flags = canonical['rustflags']
    # Only physical roots differ. Normalize remap prefixes for build-flag comparison.
    mappings = canonical.get('debug', {}).get('path_remappings', [])
    normalized_flags = json.dumps(flags)
    for old, new in sorted(mappings, key=lambda pair: -len(pair[0])):
        normalized_flags = normalized_flags.replace(old, new)
    signature = {key: canonical.get(key) for key in ['target', 'toolchain', 'profile', 'cargo_profile',
                                                   'debug_artifacts', 'features', 'feature_options', 'runtime']}
    normalized_flags = json.loads(normalized_flags)
    regular_flags = [flag for flag in normalized_flags if not flag.startswith('--remap-path-prefix=')]
    remap_flags = sorted(flag for flag in normalized_flags if flag.startswith('--remap-path-prefix='))
    # The canonical builder orders physical remaps by prefix length. A worktree
    # and a main checkout differ in nesting; compare their logical mapping sets
    # while retaining the exact original argument order in the manifest pin.
    signature.update(compiler=manifest['compiler'], rustflags=regular_flags,
                     logicalPathRemappingFlags=remap_flags,
                     debug={key: canonical.get('debug', {}).get(key) for key in ['debuginfo', 'strip', 'deployed_debug']})
    result = {'manifestPin': PINS[str(Path(path).absolute())], 'wasmPin': wasm,
              'interfacePin': wire, 'sourceArchivePin': archive, 'projectInputHashes': sources,
              'canonicalSignature': signature, 'recordedRoot': project_root(manifest),
              'commit': manifest['commit'], 'features': manifest['features']}
    ARTIFACT_CACHE[path] = result
    return result


def source_changes(a, b):
    return [{'path': key, 'beforeSha256': a.get(key), 'afterSha256': b.get(key)}
            for key in sorted(set(a) | set(b)) if a.get(key) != b.get(key)]


def host_sources(provenance, root):
    result = {}
    for name, record in provenance.items():
        path = record.get('path', name)
        assert path.startswith(root + '/'), path
        result[path[len(root) + 1:]] = record['sha256']
    return result


def session(directory):
    receipt = load(directory / 'session/receipt.json')
    shutdown = load(directory / 'session/shutdown.json')
    assert shutdown['serverPid'] == receipt['serverPid']
    assert shutdown.get('teardownError') is None
    assert shutdown['exitCode'] == 0 and shutdown['temporaryDirectoryRemoved'] is True
    assert shutdown.get('signal') is None
    return {key: receipt[key] for key in ['binarySha256', 'catalogSha256', 'settings', 'node']} | {
        'picPackage': {key: receipt['picPackage'][key] for key in ['version', 'sha256']}}


def memory(directory):
    result = []
    for path in sorted((directory / 'inspection').glob('*.json')):
        data = load(path)
        if 'status' in data:
            result.append({'path': str(path), 'sha256': PINS[str(path)]['sha256'],
                           'memoryMetrics': data['status'].get('memory_metrics'),
                           'memorySize': data['status'].get('memory_size')})
    return result


def load_side(config, adapter):
    directory = Path(config['directory']).absolute()
    result_path = directory / ('result.json' if adapter == 'paper-trial' else 'results.json')
    result = load(result_path)
    audit = load(config['audit'])
    assert result['status'] == audit['status'] == 'PASS'
    assert audit['resultSha256'] == PINS[str(result_path)]['sha256']
    assert not (directory / 'failure.json').exists()
    if adapter == 'paper-trial':
        driver = load(directory / 'driver.json')
        assert driver['sha256'] == audit['driverSha256']
        manifest, = Path(driver['args']['artifact']).glob('*.manifest.json')
        artifacts = {'normal': artifact(result['artifact'], str(manifest))}
        protocol = {'driverSha256': driver['sha256'], 'scope': driver['scope'], 'inputs': audit['inputs'],
                    'setup': audit['setup'], 'phobic': audit['phobic']}
    else:
        saved = load(directory / 'artifacts.json')
        assert saved == result['artifacts']
        artifacts = {key: artifact(value) for key, value in saved.items()}
        host = load(directory / 'host-receipt.json')
        assert host['provenance'] == result['provenance']
        protocol = {key: host[key] for key in ['node', 'hostChecks', 'population', 'seedBatch', 'samples', 'starts'] if key in host}
        protocol['hostSources'] = host_sources(host['provenance'], artifacts['normal']['recordedRoot'])
        if adapter == 'sketches':
            assert result['baselineRestorationChecked'] is True and result['sketchOwnerOnly'] is True
            assert result['setup'] == [json.loads(line) for line in read(directory / 'setup.jsonl').splitlines()]
    return {'directory': str(directory), 'result': result, 'resultPin': PINS[str(result_path)],
            'auditPin': PINS[str(Path(config['audit']).absolute())], 'artifacts': artifacts,
            'protocol': protocol, 'session': session(directory), 'memory': memory(directory),
            'lifecycle': result.get('lifecycle', []), 'auditCounts': {key: audit.get(key) for key in [
                'primaryRows', 'savedPrimaryRepliesReplayed', 'profileRepliesReplayed',
                'completeCommittedExecutions', 'traceCount']}}


def compare_lane(config):
    adapter = config['adapter']
    before = load_side(config['before'], adapter)
    after = load_side(config['after'], adapter)
    assert before['session'] == after['session'], config['name'] + ': runtime settings differ'
    x, y = before['artifacts']['normal'], after['artifacts']['normal']
    assert x['interfacePin']['sha256'] == y['interfacePin']['sha256']
    assert x['canonicalSignature'] == y['canonicalSignature'], config['name'] + ': build flags differ'
    changes = source_changes(x['projectInputHashes'], y['projectInputHashes'])
    protocol_before, protocol_after = dict(before['protocol']), dict(after['protocol'])
    host_changes = source_changes(protocol_before.pop('hostSources', {}), protocol_after.pop('hostSources', {}))
    assert protocol_before == protocol_after, config['name'] + ': work/setup differ'
    if adapter != 'paper-trial':
        assert all(not item['path'].endswith(('.mjs', '.json')) for item in host_changes), 'Host protocol changed'
        app = 'bench/minima/'
        fixture = {key: value for key, value in x['projectInputHashes'].items() if key.startswith(app) and key.endswith(('.rs', '.toml', '.lock'))}
        fixture_after = {key: value for key, value in y['projectInputHashes'].items() if key.startswith(app) and key.endswith(('.rs', '.toml', '.lock'))}
        assert fixture == fixture_after, 'Compiled core fixture changed'
        shared = lambda path: path.startswith('ver1/crates/') and not path.startswith((
            'ver1/crates/cdk-rsx-engine-minima/', 'ver1/crates/cdk-rsx-collections-minima/')) and path.endswith(('.rs', '.toml', '.lock'))
        assert all(not shared(item['path']) for item in changes), 'Shared SDK source changed'
        fixture_proof = {'mode': 'byte-identical compiled fixture, Cargo inputs and host protocol',
                         'fixtureInputHashes': fixture, 'sharedSdkRustCargoUnchanged': True}
    else:
        fixture_proof = {'mode': 'same typed functions, population, seed/freeze/reset sequence, matrix, starts and saved business replies',
                         'fixtureBytesIdentical': False,
                         'scope': 'Frozen matched paper trial only. Pool/provider wiring and fixed graph preparation source deltas are explicit. Not the separately populated full-paper gate.'}
    left = {row['label']: row for row in before['result']['rows']}
    right = {row['label']: row for row in after['result']['rows']}
    assert len(left) == len(before['result']['rows']) and len(right) == len(after['result']['rows'])
    row_pins = {'population': protocol_before.get('population', protocol_before.get('inputs', {}).get('population')),
                'protocolSha256': digest(protocol_before), 'fixtureProofSha256': digest(fixture_proof)}
    for side, saved in [('before', before), ('after', after)]:
        saved_artifact = saved['artifacts']['normal']
        row_pins[side] = {'resultSha256': saved['resultPin']['sha256'],
                          'wasmSha256': saved_artifact['wasmPin']['sha256'],
                          'manifestSha256': saved_artifact['manifestPin']['sha256'],
                          'sourceArchiveSha256': saved_artifact['sourceArchivePin']['sha256'],
                          'projectInputsSha256': digest(saved_artifact['projectInputHashes'])}
    rows = []
    for label in dict.fromkeys([*left, *right]):
        a, b = left.get(label), right.get(label)
        row = {'lane': config['name'], 'adapter': adapter, 'label': label, 'family': family(adapter, a or b), 'pins': row_pins,
               'match': 'same-function-same-work' if a is not None and b is not None else 'missing-before' if a is None else 'missing-after'}
        if a is None or b is None:
            row.update(before=a, after=b, metrics=None, businessRepliesEqual=None)
        else:
            semantics_a, semantics_b = business_row(adapter, a), business_row(adapter, b)
            assert semantics_a == semantics_b, config['name'] + ': business/work mismatch at ' + label
            row.update(work={key: value for key, value in semantics_a.items() if key not in {'replies', 'firstReply'}},
                       businessRepliesEqual=True, savedReplyCount=len(a.get('replies', [])),
                       businessReplySha256=digest(semantics_a.get('replies', [])),
                       metrics={name: delta(metric(a, name), metric(b, name)) for name in METRICS},
                       beforeTracePath=a['tracePath'], afterTracePath=b['tracePath'])
            row['work'].setdefault('method', 'measure')
            row['work'].setdefault('samples', a['instructions']['samples'])
            if 'first' in a:
                row['first'] = {'before': a['first'], 'after': b['first'],
                                'beforeBody': a['firstReply']['body_instructions'],
                                'afterBody': b['firstReply']['body_instructions'], 'businessReplyEqual': True}
        rows.append(row)
    strip = lambda side: {key: value for key, value in side.items() if key != 'result'}
    return {'name': config['name'], 'adapter': adapter, 'status': 'PASS',
            'before': strip(before), 'after': strip(after), 'fixtureProof': fixture_proof,
            'projectSourceChanges': changes, 'hostSourceChanges': host_changes,
            'excludedReplyFields': sorted(BODY_FIELDS[adapter]), 'rows': rows,
            'missingBefore': sorted(set(right) - set(left)), 'missingAfter': sorted(set(left) - set(right))}


def counts(rows, metric_name):
    values = [Fraction(row['metrics'][metric_name]['deltaMean']) for row in rows
              if row.get('metrics') and row['metrics'][metric_name]['deltaMean'] is not None]
    return {'lower': sum(value < 0 for value in values), 'equal': sum(value == 0 for value in values),
            'higher': sum(value > 0 for value in values)}


def coverage(rows):
    result = []
    for name in FAMILIES:
        selected = [row for row in rows if row['family'] == name]
        matched = [row for row in selected if row['match'] == 'same-function-same-work']
        percentages = [Fraction(row['metrics']['instructions']['percent']) for row in matched]
        result.append({'family': name, 'lanes': sorted({row['lane'] for row in selected}),
                       'rows': len(selected), 'matchedRows': len(matched),
                       'missingRows': len(selected) - len(matched),
                       'instructions': counts(matched, 'instructions'), 'heapPageFees': counts(matched, 'heapPageFees'),
                       'accessedHeapRegions': counts(matched, 'accessedHeapRegions'),
                       'dirtyHeapRegions': counts(matched, 'dirtyHeapRegions'),
                       'instructionPercentRange': [rational(min(percentages)), rational(max(percentages))] if percentages else None})
    return result


def publish(report, output):
    output.mkdir(parents=True, exist_ok=False)
    rows = [row for lane in report['lanes'] for row in lane['rows']]
    report['familyCoverage'] = coverage(rows)
    report['summary'] = {'families': len(FAMILIES), 'familiesWithMatchedRows': sum(item['matchedRows'] > 0 for item in report['familyCoverage']),
                         'rows': len(rows), 'matchedRows': sum(row['match'] == 'same-function-same-work' for row in rows),
                         'instructions': counts(rows, 'instructions'), 'heapPageFees': counts(rows, 'heapPageFees'),
                         'savedRepliesCompared': sum(row.get('savedReplyCount', 0) for row in rows)}
    report['inputs'] = sorted(PINS.values(), key=lambda pin: pin['path'])
    (output / 'comparison.json').write_text(json.dumps(report, indent=2) + '\n')
    columns = ['lane', 'family', 'label', 'match', 'method', 'count', 'samples']
    for name in METRICS:
        columns.extend(f'{name}_{suffix}' for suffix in ['before', 'after', 'delta', 'percent'])
    with (output / 'functions.csv').open('w', newline='') as stream:
        writer = csv.DictWriter(stream, fieldnames=columns)
        writer.writeheader()
        for row in rows:
            record = {key: row.get(key) for key in ['lane', 'family', 'label', 'match']}
            record.update({key: row.get('work', {}).get(key) for key in ['method', 'count', 'samples']})
            for name in METRICS:
                value = (row.get('metrics') or {}).get(name, {})
                for side in ['before', 'after']:
                    record[f'{name}_{side}'] = rational(mean(value[side])) if value.get(side) else ''
                record[f'{name}_delta'] = value.get('deltaMean')
                record[f'{name}_percent'] = value.get('percent')
            writer.writerow(record)
    text = ['# Matched Minima coverage', '',
            'Generated from pinned offline results. Negative deltas mean fewer complete endpoint instructions. Body counters are separate. Each lane retains its own population and preparation; no cross-lane averaging or no-op subtraction.', '',
            '| Collection | Matched rows | Endpoint lower/equal/higher | Endpoint change range | Heap fee lower/equal/higher | Lane |',
            '| --- | ---: | --- | --- | --- | --- |']
    for item in report['familyCoverage']:
        triple = lambda key: '/'.join(str(item[key][part]) for part in ['lower', 'equal', 'higher'])
        interval = item['instructionPercentRange']
        shown = 'unmeasured' if interval is None else f'{float(interval[0]):.4f}% to {float(interval[1]):.4f}%'
        text.append(f"| {item['family']} | {item['matchedRows']} | {triple('instructions')} | {shown} | {triple('heapPageFees')} | {', '.join(item['lanes'])} |")
    text.extend(['', 'Rows absent from either side remain explicitly unmatched. A future different API requires a separately named equivalent-work lane and an explicit workload proof; this tool never substitutes it for a missing same function.', '',
                 'The paper lane is the frozen 2,048-item matched trial, not the separate full-paper qualification. Core and sketches use the fresh original9ede baseline with the exact two-field host reply recorder.', '',
                 'Full per-function metrics are in functions.csv; comparison.json retains exact rational deltas, full saved statistics, reply equality, raw trace paths, lifecycle/memory receipts, and artifact/source/protocol pins.', ''])
    (output / 'coverage.md').write_text('\n'.join(text))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--config', required=True, type=Path)
    parser.add_argument('--out', required=True, type=Path)
    arguments = parser.parse_args()
    config = load(arguments.config)
    pinned(Path(__file__))
    report = {'format': 'minima-matched-functions-v1', 'status': 'PASS',
              'scope': config['scope'], 'lanes': [compare_lane(lane) for lane in config['lanes']],
              'limitations': ['Exact row correspondence qualifies only the saved functions and work, not every public collection API.',
                              'Full endpoints include heap/native stable charges. Body Counter0 is diagnostic and is never subtracted.',
                              'Frozen source archives are pinned here; the separately pinned raw/reply auditors verified all archived inputs and all captured executions.',
                              'Lifecycle assertions ran in the pinned host runners. Saved lifecycle receipts are preserved; no extra IC run is performed.']}
    publish(report, arguments.out.absolute())
    print(json.dumps({'status': 'PASS', 'output': str(arguments.out.absolute()), **report['summary']}))


if __name__ == '__main__':
    main()
