#!/usr/bin/env python3
"""Independent read-only Python aggregation of four completed Heavy16 runs."""
from pathlib import Path
import base64
import gzip
import hashlib
import json
import re
from datetime import datetime, timezone

ROOT = Path('/dev/shm/newstack-rrt-parity-20261027')
FIELDS = ['executions', 'instructions', 'pageAccessInstructions', 'access64', 'dirty64', 'errors']
EXPECTED = dict(ingressSubmitted=18000, ingressRejected=0, rootWorkflows=18000,
                childWorkflows=1200, totalWorkflows=19200, workflowSteps=594000,
                taskAttempts=202800, processedEndpointMessages=180000,
                dispatches=27600, wireItems=360000, reofferedFrames=0,
                verifiedCanonicalBlocks=1024, traps=0)

def sha(data): return hashlib.sha256(data).hexdigest()
def load(path): return json.loads(path.read_bytes())
def logical_source(path):
    match=re.search(r'/(rrt|rrts|tests|cdk-rsx)/',path)
    assert match, path
    return path[match.start()+1:]
def blank(): return dict.fromkeys(FIELDS, 0)
def add(target, values):
    for key in FIELDS: target[key] += values[key]
def count_ranges(ranges, limit):
    end_prior, total = -1, 0
    for a, b in ranges:
        a, b = int(a), int(b)
        assert 0 <= a < b <= limit and a >= end_prior
        total += b-a
        end_prior = b
    return total

def review(name):
    directory, artifacts = ROOT/'results'/name, ROOT/'artifacts'/name
    result_path, = directory.glob('heavy-sustained*.json')
    packet, audit = load(result_path), load(directory/'heavy16-audit.json')
    launch, receipt, manifest = load(directory/'launch.json'), load(directory/'process-receipt.json'), load(artifacts/'manifest.json')
    assert len(packet['runs']) == 1 and audit['status'] == 'PASS'
    run, metadata = packet['runs'][0], packet['manifest']
    assert receipt['returncode'] == 0 and receipt['source_unchanged'] and receipt['changed_inputs'] == []
    assert receipt['runner_sha256'] == launch['runner_sha256']
    assert sha(result_path.read_bytes()) == audit['result_sha256']
    assert sha((artifacts/'manifest.json').read_bytes()) == launch['manifest_sha256']
    assert manifest['wasmSha256'] == metadata['wasmSha256'] == launch['wasm_sha256'] == audit['artifact_sha256']
    assert manifest['server']['sha256'] == metadata['pocketIcSha256'] == launch['server_sha256']
    auditor_bytes = Path(launch['auditor']['path']).read_bytes()
    assert sha(auditor_bytes) == launch['auditor']['sha256'] == audit['auditor_sha256']
    assert launch['source_before'][launch['auditor']['path']] == audit['auditor_sha256']
    graph_hashes = json.loads(re.search(rb'const graphHashes=(\{.*?\});', auditor_bytes, re.S)[1])
    assert len(graph_hashes) == 7
    for row in metadata['harness']:
        data = row['source'].encode()
        assert len(data) == row['bytes'] and sha(data) == row['sha256']
        assert launch['source_before'][row['path']] == row['sha256']
    loader, = [row for row in metadata['harness'] if row['path'].endswith('/native-memory-trace.mjs')]
    assert loader['sha256'] == audit['loader_sha256']
    assert len({logical_source(row['path']) for row in metadata['harness']}) == len(metadata['harness'])
    for row in manifest['outputs']:
        data = (artifacts/Path(row['path']).name).read_bytes()
        assert len(data) == row['bytes'] and sha(data) == row['sha256']
    sources = load(artifacts/'reactor_cell.source-before.json')
    assert sources == manifest['sources']
    assert sha(json.dumps(sources, ensure_ascii=False, separators=(',', ':')).encode()) == audit['source_closure_sha256']
    archive = json.loads(gzip.decompress((artifacts/'reactor_cell.source-archive.json.gz').read_bytes()))
    assert archive['commit'] == manifest['commit'] == audit['source_commit']
    assert [{'path':archive['recorded_build_root']+row['path'], 'bytes':row['bytes'], 'sha256':row['sha256']} for row in archive['files']] == sources
    archived_graphs = {}
    family = audit['implementation_family']
    for row in archive['files']:
        data = base64.b64decode(row['contents_base64'], validate=True)
        assert len(data) == row['bytes'] and sha(data) == row['sha256']
        native_path = re.sub(r'^rrts/', 'rrt/', row['path'])
        if native_path in graph_hashes:
            assert sha(data) == graph_hashes[native_path]
            archived_graphs[native_path] = sha(data)
    assert len(archived_graphs) == 7
    assert manifest['sourceUnchangedDuringBuild'] and manifest['canonicalBuild']['source_unchanged_during_build']
    assert manifest['canonicalBuild']['runtime'] == 'typed-root'
    assert manifest['canonicalBuild']['profile'] == {'lto':'thin', 'codegen_units':1, 'opt_level':3, 'panic':'abort'}
    for key, expected in EXPECTED.items(): assert int(run[key]) == expected
    assert len(run['perCanister']) == 16
    for row in run['perCanister']:
        assert row['retryBytesMatch'] is True and row['reclaimPending'] is False
        for key in ['rejected','pending','eventWaits','queuedRequests']: assert int(row[key]) == 0
        for key in ['outgoing','incoming','completions','activeCalls']: assert int(row['transport'][key]) == 0
        for key in ['ready','callbackUnits','permits','immediateArmed']: assert int(row['scheduler'][key]) == 0
        for key in ['failed','failedExecutions']: assert int(row['workflow'][key]) == 0
        for key in ['callFailures','duplicateFrames']: assert int(row['metrics'][key]) == 0
    for path, expected in [(('admitted',),18000),(('workflow','succeeded'),19200),(('workflow','completed'),594000),
                           (('workflow','attempts'),202800),(('metrics','acceptedFrames'),360000),(('total',),27600)]:
        def value(row):
            for key in path: row=row[key]
            return int(row)
        assert sum(map(value,run['perCanister'])) == expected
    for key in ['sentBatches','receivedBatches','acknowledgements']:
        assert sum(int(row['metrics'][key]) for row in run['perCanister']) == int(run['physicalCalls'])
    tail = run['maintenanceTail']
    assert tail['finished'] is True and tail['reason'] is None and tail['traps'] == []
    assert tail['samples'][-1]['quiescent'] == [True]*16
    assert list(map(int, tail['certifiedThrough'])) == [1724]*16
    assert tail['storeReclamationAfter'] == [False]*16
    trace_root = directory/'memory-trace/1000load-1024batch'
    indexes = {phase:load(trace_root/phase/'index.json') for phase in ['primary','completed']}
    totals = {phase:{bucket:blank() for bucket in ['replicated','discarded']} for phase in indexes}
    seen, shards, raw_bytes, compressed_bytes = set(), 0, 0, 0
    statuses, dispositions, functions = {}, {}, {}
    for cell, file in enumerate(indexes['completed']['files']):
        primary = indexes['primary']['files'][cell]
        assert file['canisterId'] == primary['canisterId']
        assert file['shards'][:len(primary['shards'])] == primary['shards']
        prior = -1
        per_cell = {phase:{bucket:blank() for bucket in ['replicated','discarded']} for phase in indexes}
        for index, shard in enumerate(file['shards']):
            compressed = (trace_root/'shards'/Path(shard['path']).name).read_bytes()
            raw = gzip.decompress(compressed)
            assert sha(compressed) == shard['gzipSha256'] and sha(raw) == shard['rawSha256'] and len(raw) == shard['rawBytes']
            trace = json.loads(raw)
            assert trace['format_version'] == 2 and int(trace['wasm_page_size']) == 65536
            assert trace['server_generation'] == indexes['completed']['identity']['serverGeneration']
            assert trace['server_binary_hash'] == metadata['pocketIcSha256']
            assert trace['truncated'] is False and int(trace['dropped_executions']) == int(trace['dropped_instructions']) == 0
            assert trace['dropped_instructions_incomplete'] is False
            summary = {bucket:blank() for bucket in ['replicated','discarded']}
            for row in trace['executions']:
                sequence, instructions, fees = int(row['sequence_number']), int(row['instructions']), int(row['page_access_instructions'])
                assert sequence > prior and sequence not in seen
                prior = sequence; seen.add(sequence)
                assert row['module_hash_kind'] == 'installed_uncompressed_sha256' and row['module_hash'] == manifest['wasmSha256']
                assert row.get('detail_truncated') is not True
                assert row['attempt'].get('instructions_available') is not False and row['attempt'].get('memory_details_available') is not False
                pages = int(row['wasm_memory_size'])
                access, dirty = count_ranges(row['accessed_pages'],pages), count_ranges(row['dirty_pages'],pages)
                assert fees == 80000*(access+dirty) and fees <= instructions
                assert all(any(int(a)<=int(start) and int(end)<=int(b) for a,b in row['accessed_pages']) for start,end in row['dirty_pages'])
                measured = row['dirty_pages_tracked'] and 'query' not in row['api_type'].lower() and 'inspect' not in row['api_type'].lower() and not row['api_type'].lower().startswith('composite ')
                values = dict(executions=1,instructions=instructions,pageAccessInstructions=fees,access64=access,dirty64=dirty,errors=int(row['outcome']=='error'))
                bucket = 'replicated' if measured else 'discarded'
                add(summary[bucket],values)
                if measured: add(functions.setdefault(row['function'],blank()),values)
                status=row['attempt'].get('status');statuses[status]=statuses.get(status,0)+1
                disposition=row['disposition'].get('state');dispositions[disposition]=dispositions.get(disposition,0)+1
            for bucket in summary:
                assert summary[bucket] == shard[bucket]
                add(per_cell['completed'][bucket],summary[bucket])
                if index < len(primary['shards']): add(per_cell['primary'][bucket],summary[bucket])
            shards += 1;raw_bytes += len(raw);compressed_bytes += len(compressed)
        for phase in indexes:
            for bucket in summary:
                assert per_cell[phase][bucket] == indexes[phase]['files'][cell][bucket]
                add(totals[phase][bucket],per_cell[phase][bucket])
    for phase in indexes:
        for bucket in totals[phase]: assert totals[phase][bucket] == indexes[phase][bucket]
    assert totals['primary'] == audit['primary'] and totals['completed'] == audit['complete']
    assert len(seen) == audit['checked_trace_rows'] and functions == audit['functions']
    assert {key:totals['completed']['replicated'][key]-totals['primary']['replicated'][key] for key in FIELDS} == audit['tail']
    assert totals['completed']['replicated']['errors'] == 0
    def memory(packet):
        return {'total_memory_size':sum(int(row['memory_size']) for row in packet['rows']),
                **{key:sum(int(row['memory_metrics'][key]) for row in packet['rows']) for key in packet['rows'][0]['memory_metrics']}}
    after, before = memory(run['resourcesAfterDrain']), memory(run['resourcesBefore'])
    assert {key:after[key] for key in audit['memory_after_drain']} == audit['memory_after_drain']
    assert run['completedWithMaintenance']['simulatedMillis'] == audit['complete_millis']
    assert run['completedWithMaintenance']['cyclesCharged'] == audit['complete_cycles']
    return dict(status='PASS',result_path=str(result_path),result_sha256=sha(result_path.read_bytes()),
                audit_sha256=sha((directory/'heavy16-audit.json').read_bytes()),source_commit=audit['source_commit'],family=family,
                wasm_sha256=manifest['wasmSha256'],server_sha256=metadata['pocketIcSha256'],auditor_sha256=audit['auditor_sha256'],
                source_closure_sha256=audit['source_closure_sha256'],source_files=len(sources),outputs_verified=len(manifest['outputs']),
                runtime_harness_hashes={logical_source(row['path']):row['sha256'] for row in metadata['harness']},graph_hashes=archived_graphs,
                process_receipt=receipt,configuration=metadata['configuration'],exact_work=EXPECTED,
                raw_trace={'shards':shards,'rows':len(seen),'raw_bytes':raw_bytes,'compressed_bytes':compressed_bytes,'attempt_statuses':statuses,'dispositions':dispositions,
                           'full_instruction_totals_with_page_fees':totals,'functions':functions},
                primary_millis=audit['primary_millis'],complete_millis=audit['complete_millis'],complete_cycles=audit['complete_cycles'],
                primary_wall_millis=audit['primary_wall_millis'],physical_calls=audit['physical_calls'],
                workflow_latency_millis=audit['workflow_latency_millis'],root_latency_millis=audit['root_latency_millis'],queue_delay_millis=audit['queue_delay_millis'],
                memory_before=before,memory_after_drain=after,tail_quiescent=True)

def delta(before,after): return {'baseline':before,'candidate':after,'delta':after-before,'percent':(after/before-1)*100 if before else None}

if __name__ == '__main__':
    report={'format':'independent-heavy16-numeric-review-v1','reviewer':'takt lane','created_at':datetime.now(timezone.utc).isoformat(),
            'scope':'Read-only recomputation from frozen artifacts, full raw gzip trace shards and receipts; no Cargo, build, PocketIC or source edits.',
            'runs':{},'comparisons':{},'compact_status':'not measured; excluded from this review',
            'limitations':['One run per revision/family; this is not a statistical confidence estimate.',
                           'Instructions include the recorded page-access fee; primary plus normal maintenance tail is the comparison scope.',
                           'Finished replicated entries exclude aborted DTS attempts and scheduler-only accounting. Query/inspection rows are retained separately.',
                           'Memory values are grown logical IC memory and code/metadata accounting, not live payload, RSS or peak resident memory.',
                           'Simulated IC duration and latency differ from host wall time and are not mainnet throughput predictions.',
                           'Observed deltas alone establish no causal attribution to individual source changes.',
                           'Process receipts prove successful benchmark child exit and unchanged guarded inputs; they contain no explicit server-PID termination field.']}
    for name in ['baseline-rrt','candidate-rrt','baseline-rrts','candidate-rrts']:
        report['runs'][name]=review(name)
        print('Reviewed',name,report['runs'][name]['raw_trace']['rows'],'raw rows',flush=True)
    for family in ['rrt','rrts']:
        before,after=[report['runs'][prefix+'-'+family] for prefix in ['baseline','candidate']]
        assert before['configuration']==after['configuration'] and before['exact_work']==after['exact_work']
        assert before['graph_hashes']==after['graph_hashes'] and before['server_sha256']==after['server_sha256'] and before['auditor_sha256']==after['auditor_sha256']
        assert before['runtime_harness_hashes']==after['runtime_harness_hashes']
        b,a=[row['raw_trace']['full_instruction_totals_with_page_fees']['completed']['replicated'] for row in [before,after]]
        report['comparisons'][family]={
            'same_work_graphs_configuration_server_auditor_harness':True,
            'full_replicated_instructions_with_fees':delta(b['instructions'],a['instructions']),
            'included_page_fees':delta(b['pageAccessInstructions'],a['pageAccessInstructions']),
            'instructions_per_completed_step':{'baseline':b['instructions']/594000,'candidate':a['instructions']/594000},
            'complete_simulated_millis':delta(before['complete_millis'],after['complete_millis']),
            'complete_cycles':delta(before['complete_cycles'],after['complete_cycles']),
            'primary_wall_millis':delta(before['primary_wall_millis'],after['primary_wall_millis']),
            'physical_calls':delta(before['physical_calls'],after['physical_calls']),
            'memory_after_drain':{key:delta(before['memory_after_drain'][key],after['memory_after_drain'][key]) for key in before['memory_after_drain']},
            'workflow_latency_millis':{key:delta(before['workflow_latency_millis'][key],after['workflow_latency_millis'][key]) for key in ['p50','p95','maximum']},
            'root_latency_millis':{key:delta(before['root_latency_millis'][key],after['root_latency_millis'][key]) for key in ['p50','p95','maximum']},
            'instruction_and_simulated_latency_check_pass':a['instructions']<=b['instructions'] and after['complete_millis']<=before['complete_millis'] and all(after['workflow_latency_millis'][key]<=before['workflow_latency_millis'][key] for key in ['p50','p95','maximum']),
            'logical_wasm_and_stable_memory_check_pass':all(after['memory_after_drain'][key]<=before['memory_after_drain'][key] for key in ['wasm_memory_size','stable_memory_size']),
            'code_accounting_check_pass':after['memory_after_drain']['wasm_binary_size']<=before['memory_after_drain']['wasm_binary_size'],
            'assessment':('Same simulated duration and reported latency percentiles; lower full instructions; unchanged Wasm/stable logical memory, larger code accounting.' if family=='rrt' else
                          'Lower full instructions but longer simulated duration, higher p50/p95 latency and greater stable memory; broad performance nonregression is not established.')}
    server=Path(load(ROOT/'artifacts/baseline-rrt/manifest.json')['server']['path'])
    server_hash=hashlib.sha256()
    with server.open('rb') as stream:
        for chunk in iter(lambda:stream.read(4*1024*1024),b''): server_hash.update(chunk)
    assert {row['server_sha256'] for row in report['runs'].values()} == {server_hash.hexdigest()}
    report['frozen_server_binary_verification']={'path':str(server),'bytes':server.stat().st_size,'sha256':server_hash.hexdigest(),'status':'PASS'}
    report['review_script_sha256']=sha(Path(__file__).read_bytes())
    output=ROOT/'reviews/takt-numeric-review.json'
    output.write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps({'review':str(output),'comparisons':report['comparisons']},indent=2),flush=True)
