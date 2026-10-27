#!/usr/bin/env python3
"""Read-only independent validation of the four frozen Heavy16 captures.

This checker uses Python integer arithmetic, never imports the JS summarizer,
and writes only its review receipt. It does not build or execute canisters.
"""
import base64
import gzip
import hashlib
import json
import subprocess
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path('/dev/shm/newstack-takt-ux-20261027/integration')
OUT = Path('/dev/shm/newstack-sdk-composition-20261027/reviews')
CAMPAIGNS = {'control': Path('/dev/shm/newstack-sdk-cleanup-20261027'),
             'candidate': OUT.parent}
SDK = {'control': '65ea04622ab5eff96363deb167dad74b20bcdf95',
       'candidate': '931f8c8087fa15cfeab56eb2f3979f7010e3f06d'}
HARNESS = {'control': '21d4c05815378e47b70d3fd9c4c1b32c6f680e10',
           'candidate': '4c91209e5d87503079b728e98dfcabe0a194378e'}
SERVER = '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6'
FIELDS = ('executions', 'instructions', 'pageAccessInstructions', 'access64', 'dirty64', 'errors')
EXPECTED = dict(ingressSubmitted=18000, ingressRejected=0, rootWorkflows=18000,
                childWorkflows=1200, totalWorkflows=19200, workflowSteps=594000,
                taskAttempts=202800, processedEndpointMessages=180000,
                dispatches=27600, wireItems=360000, reofferedFrames=0,
                verifiedCanonicalBlocks=1024, traps=0)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(path):
    return json.loads(Path(path).read_bytes())


def compact(obj):
    return json.dumps(obj, ensure_ascii=False, separators=(',', ':')).encode()


def check_file(path, record):
    data = Path(path).read_bytes()
    assert len(data) == record['bytes'], (path, 'size')
    assert sha(data) == record['sha256'], (path, 'sha256')
    return data


def git_archive_hashes(repo, commit, selected):
    raw = subprocess.check_output(['git', '-C', str(repo), 'ls-tree', '-rz', '--full-tree', commit])
    entries = []
    for entry in raw.split(b'\0'):
        if not entry:
            continue
        header, name = entry.split(b'\t', 1)
        mode, kind, oid = header.split()
        if kind == b'blob' and name.decode() in selected:
            entries.append((name.decode(), oid))
    data = subprocess.check_output(['git', '-C', str(repo), 'cat-file', '--batch'],
                                   input=b''.join(oid + b'\n' for _, oid in entries))
    hashes, at = {}, 0
    for name, oid in entries:
        end = data.index(b'\n', at)
        actual_oid, kind, size = data[at:end].split()
        assert actual_oid == oid and kind == b'blob'
        start, size = end + 1, int(size)
        blob = data[start:start + size]
        hashes[name] = sha(blob)
        at = start + size + 1
        assert data[at - 1:at] == b'\n'
    assert at == len(data)
    return hashes


def blank():
    return dict.fromkeys(FIELDS, 0)


def add(target, source):
    for key in FIELDS:
        target[key] += source[key]


def new_totals():
    return {'replicated': blank(), 'discarded': blank()}


def ranges(raw, bound):
    parsed = [(int(a), int(b)) for a, b in raw]
    previous = -1
    for a, b in parsed:
        assert 0 <= a < b <= bound and a >= previous, ('invalid page range', a, b, bound)
        previous = b
    return parsed


def length(items):
    return sum(b - a for a, b in items)


def assert_totals(actual, expected):
    assert actual == {key: expected[key] for key in FIELDS}, (actual, expected)


def trace_case(result_dir, run, artifact_hash, audit):
    trace_dir = result_dir / 'memory-trace/1000load-1024batch'
    indexes = {phase: read(trace_dir / phase / 'index.json') for phase in ('primary', 'completed')}
    assert indexes['primary'] == run['nativeMemoryTrace']['primary']
    assert indexes['completed'] == run['nativeMemoryTrace']['completedWithMaintenance']
    totals = {phase: new_totals() for phase in indexes}
    functions = defaultdict(blank)
    seen, shards, statuses, dispositions, dictionaries = set(), 0, Counter(), Counter(), {}
    for cell, complete in enumerate(indexes['completed']['files']):
        primary = indexes['primary']['files'][cell]
        assert complete['cell'] == primary['cell'] == cell
        assert complete['canisterId'] == primary['canisterId']
        assert complete['shards'][:len(primary['shards'])] == primary['shards']
        per_phase = {phase: new_totals() for phase in indexes}
        per_api = {phase: defaultdict(blank) for phase in indexes}
        seq_phase = {phase: [] for phase in indexes}
        previous = -1
        for i, shard in enumerate(complete['shards']):
            compressed = (trace_dir / 'shards' / Path(shard['path']).name).read_bytes()
            raw = gzip.decompress(compressed)
            assert sha(compressed) == shard['gzipSha256']
            assert sha(raw) == shard['rawSha256'] and len(raw) == shard['rawBytes']
            trace = json.loads(raw)
            assert trace['format_version'] == 2 and int(trace['wasm_page_size']) == 65536
            assert trace['server_binary_hash'] == SERVER
            assert trace['server_generation'] == indexes['completed']['identity']['serverGeneration']
            assert not trace['truncated'] and int(trace['dropped_executions']) == 0
            assert int(trace['dropped_instructions']) == 0 and not trace['dropped_instructions_incomplete']
            for flag in ('runtime_costs_truncated', 'subnet_runtime_costs_truncated',
                         'runtime_cost_totals_incomplete', 'subnet_runtime_cost_totals_incomplete'):
                assert not trace[flag], (shard['path'], flag)
            assert str(trace['trace_generation']) == shard['traceGeneration']
            for name in ('charge_rules', 'runtime_configurations', 'modules'):
                value_hash = sha(compact(trace[name]))
                dictionaries[(name, value_hash)] = True
            shards += 1
            shard_totals, shard_api, sequences = new_totals(), defaultdict(blank), []
            for row in trace['executions']:
                sequence = int(row['sequence_number'])
                assert sequence not in seen and sequence > previous
                seen.add(sequence); sequences.append(sequence); previous = sequence
                assert row['module_hash'] == artifact_hash
                assert row['module_hash_kind'] == 'installed_uncompressed_sha256'
                assert not row['detail_truncated']
                attempt = row['attempt']
                assert attempt['status'] == 'completed' and not attempt['slice_details_truncated']
                assert attempt['memory_details_available'] and attempt['instructions_available']
                instructions = int(row['instructions'])
                assert int(attempt['total_round_instructions']) == instructions
                assert sum(int(s['instructions']) for s in attempt['slices']) == instructions
                accessed = ranges(row['accessed_pages'], int(row['wasm_memory_size']))
                dirty = ranges(row['dirty_pages'], int(row['wasm_memory_size']))
                for a, b in dirty:
                    assert any(x <= a <= b <= y for x, y in accessed)
                for name in ('stable_accessed_pages', 'stable_dirty_pages'):
                    ranges(row[name], int(row['stable_memory_size']))
                page_instructions = int(row['page_access_instructions'])
                assert page_instructions == 80000 * (length(accessed) + length(dirty))
                assert 0 <= page_instructions <= instructions
                api = row['api_type']
                replicated = row['dirty_pages_tracked'] and 'query' not in api and 'inspect' not in api
                bucket = 'replicated' if replicated else 'discarded'
                assert row['disposition']['state'] == ('committed' if replicated else 'not_applicable')
                values = dict(executions=1, instructions=instructions,
                              pageAccessInstructions=page_instructions,
                              access64=length(accessed), dirty64=length(dirty),
                              errors=int(row['outcome'] == 'error'))
                add(shard_totals[bucket], values); add(shard_api[api], values)
                if replicated:
                    add(functions[row['function']], values)
                statuses[attempt['status']] += 1
                dispositions[row['disposition']['state']] += 1
            assert min(sequences, default=None) == shard['firstSequence']
            assert max(sequences, default=None) == shard['lastSequence']
            for bucket in shard_totals:
                assert_totals(shard_totals[bucket], shard[bucket])
                add(per_phase['completed'][bucket], shard_totals[bucket])
                if i < len(primary['shards']):
                    add(per_phase['primary'][bucket], shard_totals[bucket])
            for api, values in shard_api.items():
                assert_totals(values, shard['byApi'][api])
                add(per_api['completed'][api], values)
                if i < len(primary['shards']):
                    add(per_api['primary'][api], values)
            seq_phase['completed'].extend(sequences)
            if i < len(primary['shards']):
                seq_phase['primary'].extend(sequences)
        for phase in indexes:
            expected = indexes[phase]['files'][cell]
            assert min(seq_phase[phase]) == expected['firstSequence']
            assert max(seq_phase[phase]) == expected['lastSequence']
            for bucket in per_phase[phase]:
                assert_totals(per_phase[phase][bucket], expected[bucket])
                add(totals[phase][bucket], per_phase[phase][bucket])
            for api, values in per_api[phase].items():
                assert_totals(values, expected['byApi'][api])
    for phase in indexes:
        for bucket in totals[phase]:
            assert_totals(totals[phase][bucket], indexes[phase][bucket])
            assert_totals(totals[phase][bucket], audit['primary' if phase == 'primary' else 'complete'][bucket])
        for dictionary in indexes[phase]['dictionaries']:
            if dictionary['kind'] == 'installed_module':
                assert dictionary['sha256'] == artifact_hash
            else:
                assert (dictionary['kind'], dictionary['sha256']) in dictionaries
    tail = {key: totals['completed']['replicated'][key] - totals['primary']['replicated'][key] for key in FIELDS}
    assert tail == run['nativeMemoryTrace']['tail'] == audit['tail']
    assert dict(functions) == audit['functions']
    assert len(seen) == audit['checked_trace_rows']
    return dict(shards=shards, execution_rows=len(seen), attempt_statuses=statuses,
                dispositions=dispositions, primary=totals['primary'], complete=totals['completed'],
                tail=tail, functions=functions)


needed = {}
for case, campaign in CAMPAIGNS.items():
    rows = [row for engine in ('rrt', 'rrts') for row in read(campaign / 'artifacts' / engine / 'manifest.json')['sources']]
    relative = [str(Path(row['path']).relative_to(ROOT)) for row in rows]
    needed[case, 'sdk'] = {path.removeprefix('cdk-rsx/') for path in relative if path.startswith('cdk-rsx/')}
    needed[case, 'harness'] = {path for path in relative if not path.startswith('cdk-rsx/')}
git_hashes = {(case, kind): git_archive_hashes(ROOT / 'cdk-rsx' if kind == 'sdk' else ROOT,
                                            SDK[case] if kind == 'sdk' else HARNESS[case], needed[case, kind])
              for case in CAMPAIGNS for kind in ('sdk', 'harness')}
for repo, commit in ((ROOT, HARNESS['candidate']), (ROOT / 'cdk-rsx', SDK['candidate'])):
    assert subprocess.check_output(['git', '-C', str(repo), 'rev-parse', 'HEAD']).decode().strip() == commit
    assert not subprocess.check_output(['git', '-C', str(repo), 'status', '--porcelain=v1'])
server_path = Path('/dev/shm/newstack-schnorr-radix-r4-20261027/frozen/pocket-ic')
assert sha(server_path.read_bytes()) == SERVER
receipt = dict(format='independent-sdk-composition-numeric-v1', status='PASS',
               sdk_commits=SDK, harness_commits=HARNESS, server_sha256=SERVER,
               checker_sha256=sha(Path(__file__).read_bytes()), cases={}, comparisons={})
packets, manifests, archives = {}, {}, {}
for engine in ('rrt', 'rrts'):
    for case, campaign in CAMPAIGNS.items():
        artifact_dir, result_dir = campaign / 'artifacts' / engine, campaign / 'results' / engine
        manifest_path = artifact_dir / 'manifest.json'
        manifest = read(manifest_path); manifests[case, engine] = manifest
        assert manifest['commit'] == HARNESS[case]
        assert manifest['sourceUnchangedDuringBuild'] and manifest['canonicalBuild']['source_unchanged_during_build']
        assert manifest['features'] == [] and manifest['server']['sha256'] == SERVER
        assert manifest['publicWireEqual']
        for record in manifest['outputs']:
            check_file(artifact_dir / Path(record['path']).name, record)
        assert sha((artifact_dir / 'reactor_cell.wasm').read_bytes()) == manifest['wasmSha256']
        source_rows = read(artifact_dir / 'reactor_cell.source-before.json')
        assert source_rows == manifest['sources']
        archive = json.loads(gzip.decompress((artifact_dir / 'reactor_cell.source-archive.json.gz').read_bytes()))
        assert archive['commit'] == HARNESS[case]
        assert archive['recorded_build_root'] == str(ROOT) + '/'
        archive_hashes = {}; archives[case, engine] = archive_hashes
        for row, saved in zip(archive['files'], source_rows, strict=True):
            data = base64.b64decode(row['contents_base64'], validate=True)
            assert len(data) == row['bytes'] and sha(data) == row['sha256']
            assert {k: row[k] for k in ('bytes', 'sha256')} == {k: saved[k] for k in ('bytes', 'sha256')}
            assert saved['path'] == str(ROOT / row['path'])
            archive_hashes[row['path']] = row['sha256']
            kind = 'sdk' if row['path'].startswith('cdk-rsx/') else 'harness'
            relative = row['path'].removeprefix('cdk-rsx/') if kind == 'sdk' else row['path']
            assert git_hashes[case, kind][relative] == row['sha256'], (case, engine, relative, 'git source mismatch')
            if case == 'candidate':
                check_file(ROOT / row['path'], row)
        result_path, = result_dir.glob('heavy-sustained-*.json')
        packet = read(result_path); packets[case, engine] = packet
        run, = packet['runs']
        launch, process, audit = (read(result_dir / name) for name in ('launch.json', 'process-receipt.json', 'heavy16-audit.json'))
        assert audit['status'] == 'PASS' and audit['result_sha256'] == sha(result_path.read_bytes())
        assert audit['source_closure_sha256'] == sha(compact(source_rows))
        assert process['returncode'] == 0 and process['source_unchanged'] and process['changed_inputs'] == []
        assert launch['manifest_sha256'] == sha(manifest_path.read_bytes())
        assert launch['wasm_sha256'] == packet['manifest']['wasmSha256'] == manifest['wasmSha256']
        assert launch['server_sha256'] == packet['manifest']['pocketIcSha256'] == SERVER
        assert packet['manifest']['build'] == manifest
        for row in packet['manifest']['harness']:
            data = row['source'].encode()
            assert len(data) == row['bytes'] and sha(data) == row['sha256']
            assert launch['source_before'][row['path']] == row['sha256']
        for key, expected in EXPECTED.items():
            assert int(run[key]) == expected
        for row in run['perCanister']:
            assert row['retryBytesMatch'] and not row['reclaimPending']
            for key in ('queuedRequests', 'rejected', 'pending', 'eventWaits'):
                assert int(row[key]) == 0
            for key in ('outgoing', 'incoming', 'completions', 'activeCalls'):
                assert int(row['transport'][key]) == 0
            for key in ('ready', 'callbackUnits', 'permits', 'immediateArmed'):
                assert int(row['scheduler'][key]) == 0
            for key in ('failed', 'failedExecutions'):
                assert int(row['workflow'][key]) == 0
            assert int(row['metrics']['callFailures']) == int(row['metrics']['duplicateFrames']) == 0
        for section, key, expected in ((None, 'admitted', 18000), (None, 'total', 27600),
                ('workflow', 'succeeded', 19200), ('workflow', 'completed', 594000),
                ('workflow', 'attempts', 202800), ('metrics', 'acceptedFrames', 360000)):
            assert sum(int((row[section] if section else row)[key]) for row in run['perCanister']) == expected
        for key in ('sentBatches', 'receivedBatches', 'acknowledgements'):
            assert sum(int(row['metrics'][key]) for row in run['perCanister']) == int(run['physicalCalls'])
        assert run['maintenanceTail']['finished']
        assert run['maintenanceTail']['traps'] == []
        assert list(map(int, run['maintenanceTail']['certifiedThrough'])) == [1724] * 16
        assert run['maintenanceTail']['storeReclamationAfter'] == [False] * 16
        assert run['maintenanceTail']['samples'][-1]['quiescent'] == [True] * 16
        trace = trace_case(result_dir, run, manifest['wasmSha256'], audit)
        metrics = run['resourcesAfterDrain']['rows']
        grown = {key: sum(int(row['memory_metrics'][key]) for row in metrics)
                 for key in ('wasm_memory_size', 'stable_memory_size')}
        assert grown == audit['memory_after_drain']
        management = {key: sum(int(row['memory_metrics'][key]) for row in metrics)
                      for key in metrics[0]['memory_metrics']}
        management['memory_size'] = sum(int(row['memory_size']) for row in metrics)
        summary = dict(artifact_sha256=manifest['wasmSha256'], artifact_bytes=(artifact_dir / 'reactor_cell.wasm').stat().st_size,
                       result_sha256=sha(result_path.read_bytes()), outputs_verified=len(manifest['outputs']),
                       source_rows_verified=len(source_rows), sources_match_git_commit=True,
                       harness_source_rows_verified=len(packet['manifest']['harness']), exact_work=EXPECTED,
                       trace=trace, grown_memory_after_drain=grown, management_memory_after_drain=management,
                       latency={k: run[k] for k in ('latencyMillis', 'rootLatencyMillis', 'queueDelayMillis')},
                       complete_millis=run['completedWithMaintenance']['simulatedMillis'],
                       complete_rounds=run['completedWithMaintenance']['rounds'],
                       complete_cycles=run['completedWithMaintenance']['cyclesCharged'],
                       physical_calls=int(run['physicalCalls']), process_host_seconds=process['process_host_seconds'])
        receipt['cases'][case + '_' + engine] = summary
        print(case, engine, 'PASS', trace['shards'], 'shards', trace['execution_rows'], 'rows', flush=True)

for engine in ('rrt', 'rrts'):
    old, new = packets['control', engine], packets['candidate', engine]
    old_run, new_run = old['runs'][0], new['runs'][0]
    assert old['manifest']['configuration'] == new['manifest']['configuration']
    for key in ('compiler', 'features'):
        assert manifests['control', engine][key] == manifests['candidate', engine][key]
    build_changes = {key: [value, manifests['candidate', engine]['canonicalBuild'].get(key)]
                     for key, value in manifests['control', engine]['canonicalBuild'].items()
                     if value != manifests['candidate', engine]['canonicalBuild'].get(key)}
    old_harness = {row['path'].removeprefix(str(ROOT) + '/'): row for row in old['manifest']['harness']}
    new_harness = {row['path'].removeprefix(str(ROOT) + '/'): row for row in new['manifest']['harness']}
    moved_from, moved_to = 'cdk-rsx/ver1/tools/wire-client.mjs', 'tests/pocketic/wire-client.mjs'
    assert old_harness[moved_from]['source'].replace("from '../crates/", "from '../../cdk-rsx/ver1/crates/") == new_harness[moved_to]['source']
    normalized_harness_equal = True
    for path, row in old_harness.items():
        new_path = moved_to if path == moved_from else path
        normalized = row['source'].replace('../../../../' + moved_from, '../../../../' + moved_to)
        if path == moved_from:
            normalized = normalized.replace("from '../crates/", "from '../../cdk-rsx/ver1/crates/")
        assert normalized == new_harness[new_path]['source']
    assert set(new_harness) == (set(old_harness) - {moved_from}) | {moved_to}
    for suffix in ('wire.json', 'wire.ts', 'wire.runtime.mjs', 'wire.runtime.ts'):
        assert (CAMPAIGNS['control'] / 'artifacts' / engine / ('reactor_cell.' + suffix)).read_bytes() == (CAMPAIGNS['candidate'] / 'artifacts' / engine / ('reactor_cell.' + suffix)).read_bytes()
    semantic_keys = [key for key in old_run if key not in ('nativeMemoryTrace', 'wallMillis', 'maintenanceTail',
                    'completedWithMaintenance', 'cyclesCharged', 'resourcesBefore', 'resourcesAfterDrain')]
    assert all(old_run[key] == new_run[key] for key in semantic_keys)
    assert old_run['maintenanceTail']['perCanister'] == new_run['maintenanceTail']['perCanister']
    old_sources, new_sources = archives['control', engine], archives['candidate', engine]
    graphs = [path for path in old_sources if path.startswith(engine + '/bench/fourcans/src/workflows/') and path.endswith('.takt.json')]
    assert len(graphs) == 7 and all(old_sources[p] == new_sources[p] for p in graphs)
    a, b = receipt['cases']['control_' + engine], receipt['cases']['candidate_' + engine]
    delta = lambda x, y: {key: y[key] - x[key] for key in x if isinstance(x[key], int) and not isinstance(x[key], bool)}
    receipt['comparisons'][engine] = dict(configuration_equal=True,
        public_wire_four_files_byte_equal=True, harness_transport_equal_after_path_relocation=True,
        harness_logic_equal_after_path_relocation=normalized_harness_equal,
        exact_work_equal=True, pinned_graphs_equal=graphs,
        final_per_canister_equal=True, primary_round_series_equal=True,
        latency_summary_objects_equal=a['latency'] == b['latency'],
        complete_millis_equal=a['complete_millis'] == b['complete_millis'],
        physical_calls_equal=a['physical_calls'] == b['physical_calls'],
        grown_memory_equal=a['grown_memory_after_drain'] == b['grown_memory_after_drain'],
        artifact_bytes_delta=b['artifact_bytes'] - a['artifact_bytes'],
        replicated_delta=delta(a['trace']['complete']['replicated'], b['trace']['complete']['replicated']),
        discarded_delta=delta(a['trace']['complete']['discarded'], b['trace']['complete']['discarded']),
        management_memory_delta=delta(a['management_memory_after_drain'], b['management_memory_after_drain']),
        complete_cycles_delta=b['complete_cycles'] - a['complete_cycles'],
        canonical_build_changed_fields=build_changes,
        changed_source_paths=[path for path in sorted(old_sources.keys() | new_sources.keys()) if old_sources.get(path) != new_sources.get(path)])
receipt['scope'] = ['One matched run per engine and revision; recorded latency summaries, not full distributions.',
                    'Instructions cover finished replicated entries including the ordinary maintenance tail; aborted/restarted DTS and scheduler-only charges are excluded.',
                    'Grown capacity is not live allocation or RSS; management totals include compiled module overhead.',
                    'Simulated IC time is not mainnet throughput. No build, Cargo, test suite or IC process was invoked by this reviewer.']
(OUT / 'final-numeric-comparison.json').write_text(json.dumps(receipt, indent=2) + '\n')
print('PASS', OUT / 'final-numeric-comparison.json', flush=True)
