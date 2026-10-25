#!/usr/bin/env python3
"""Independent read-only audit of the round-12 existing-feature profile run."""
import collections
import base64
import gzip
import hashlib
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[3]
RUN = ROOT / 'research/experiments/2026-10-19-page-locality/runs/rrt-compute-profile-500m-complete'
arguments = sys.argv[1:]
verify_live = '--verify-live' in arguments
arguments = [arg for arg in arguments if arg != '--verify-live']
assert len(arguments) <= 1, 'usage: profile-audit.py [RUN_DIR] [--verify-live]'
if arguments:
    RUN = Path(arguments[0]).resolve()
sha = lambda b: hashlib.sha256(b).hexdigest()
load = lambda p: json.loads(p.read_text())
result_file, = RUN.glob('heavy-*.json')
packet = load(result_file)
result = packet['runs'][0]
launch = load(RUN / 'launch.json')
receipt = load(RUN / 'process-receipt.json')
assert receipt['returncode'] == 0 and receipt['source_unchanged'] and not receipt['changed_inputs']
build_dir = Path(__file__).resolve().parent / 'profile-build'
manifest = load(build_dir / 'manifest.json')
assert sha((build_dir / 'manifest.json').read_bytes()) == launch['manifest_sha256']
wasm_record, = [row for row in manifest['outputs'] if Path(row['path']).name == 'reactor_cell.wasm']
assert wasm_record['sha256'] == launch['wasm_sha256'] == packet['manifest']['wasmSha256']
assert manifest['server']['sha256'] == launch['server_sha256'] == packet['manifest']['pocketIcSha256']
for row in packet['manifest']['harness']:
    encoded = row['source'].encode()
    assert sha(encoded) == row['sha256'] and len(encoded) == row['bytes']
    if row['path'] in launch['source_before']:
        assert row['sha256'] == launch['source_before'][row['path']]
build = load(build_dir / 'launch.json')
build_receipt = load(build_dir / 'source-build-receipt.json')
assert build_receipt['returncode'] == 0 and build_receipt['source_unchanged_during_build']
assert not build_receipt['changed_inputs'] and build_receipt['wasm_sha256'] == launch['wasm_sha256']
snapshot = ROOT / 'research/experiments/2026-10-20-motoko-current/rsx/build/source-before.json.gz'
assert sha(snapshot.read_bytes()) == build['source_snapshot_sha256'] == build_receipt['source_snapshot_sha256']
saved_sources = json.loads(gzip.decompress(snapshot.read_bytes()))
assert saved_sources['commit'] == 'f95f065138bb4cbecb6191f958a0b16e83a7d470'
assert len(saved_sources['files']) == len(build['inputs'])
for row in saved_sources['files']:
    assert sha(base64.b64decode(row['contents_base64'], validate=True)) == row['sha256'] == build['inputs'][row['path']]
assert build['environment']['CARGO_BUILD_FINGERPRINT'] == 'content'
assert build['environment']['CARGO_UNSTABLE_CHECKSUM_FRESHNESS'] == 'true'
assert load(build_dir / 'rrt-fourcans-canister.build.json') == manifest['canonicalBuild']
assert manifest['canonicalBuild']['features'] == ['instruction-profile']
assert sha((build_dir / 'source-build-receipt.json').read_bytes()) == manifest['sourceBuildReceipt']['metadata']['sha256']
if verify_live:
    for path, digest in launch['source_before'].items():
        assert sha(Path(path).read_bytes()) == digest, path
    for path, digest in build['inputs'].items():
        assert sha((Path(build['cwd']) / path).read_bytes()) == digest, path
expected = dict(ingressSubmitted=18000, ingressRejected=0, rootWorkflows=18000,
                childWorkflows=1200, totalWorkflows=19200, workflowSteps=594000,
                taskAttempts=202800, processedEndpointMessages=180000,
                dispatches=27600, wireItems=360000, reofferedFrames=0,
                verifiedCanonicalBlocks=1024, traps=0)
assert all(int(result[k]) == v for k, v in expected.items())
assert len(result['perCanister']) == 16
for row in result['perCanister']:
    assert row['retryBytesMatch'] and row['reclaimPending'] is False
    assert all(int(row[k]) == 0 for k in ['rejected', 'queuedRequests', 'pending', 'eventWaits'])
    assert all(int(row['transport'][k]) == 0 for k in ['outgoing', 'incoming', 'completions', 'activeCalls'])
    assert all(int(row['scheduler'][k]) == 0 for k in ['ready', 'callbackUnits', 'permits', 'immediateArmed'])
    assert int(row['workflow']['failed']) == int(row['workflow']['failedExecutions']) == 0
    assert int(row['metrics']['callFailures']) == int(row['metrics']['duplicateFrames']) == 0
tail = result['maintenanceTail']
assert tail['finished'] and not tail['traps']
assert all(int(v) == 1724 for v in tail['certifiedThrough'])
assert tail['samples'][-1]['quiescent'] == [True] * 16
assert tail['storeReclamationBefore'] == tail['storeReclamationAfter'] == [False] * 16

def blank():
    return dict(executions=0, instructions=0, pageAccessInstructions=0, access64=0, dirty64=0, errors=0)

def add(acc, entry):
    def count(ranges):
        previous = 0
        total = 0
        for a, b in ranges:
            assert previous <= a < b <= entry['wasm_memory_size']
            previous = b
            total += b - a
        return total
    accessed, dirty = count(entry['accessed_pages']), count(entry['dirty_pages'])
    for a, b in entry['dirty_pages']:
        assert any(c <= a and b <= d for c, d in entry['accessed_pages'])
    assert entry['page_access_instructions'] == 80000 * (accessed + dirty)
    assert entry['page_access_instructions'] <= entry['instructions']
    values = [1, entry['instructions'], entry['page_access_instructions'], accessed, dirty,
              int(entry['outcome'] == 'error')]
    for key, value in zip(acc, values):
        acc[key] += value

trace_dir = RUN / 'memory-trace/1000load-1024batch'
indexes = {phase: load(trace_dir / phase / 'index.json') for phase in ['primary', 'completed']}
totals = {phase: {'replicated': blank(), 'discarded': blank()} for phase in indexes}
functions = collections.defaultdict(blank)
seen = set()
for primary, complete in zip(indexes['primary']['files'], indexes['completed']['files']):
    assert primary['canisterId'] == complete['canisterId']
    compressed = (trace_dir / 'completed' / Path(complete['path']).name).read_bytes()
    raw = gzip.decompress(compressed)
    assert sha(compressed) == complete['gzipSha256']
    assert sha(raw) == complete['rawSha256'] and len(raw) == complete['rawBytes']
    trace = json.loads(raw)
    assert trace['wasm_page_size'] == 65536
    per_file = {phase: {'replicated': blank(), 'discarded': blank()} for phase in indexes}
    previous = -1
    for entry in trace['executions']:
        sequence = entry['sequence_number']
        assert sequence > previous and sequence not in seen
        previous = sequence
        seen.add(sequence)
        measured = entry['api_type'] in ['update', 'reply callback', 'reject callback', 'global timer', 'heartbeat']
        bucket = 'replicated' if measured else 'discarded'
        add(per_file['completed'][bucket], entry)
        if measured:
            add(functions[entry['function']], entry)
        if sequence <= primary['lastSequence']:
            add(per_file['primary'][bucket], entry)
    for phase, indexed in [('primary', primary), ('completed', complete)]:
        for bucket in ['replicated', 'discarded']:
            assert per_file[phase][bucket] == indexed[bucket], (phase, complete['canisterId'], bucket)
            for key, value in per_file[phase][bucket].items():
                totals[phase][bucket][key] += value
for phase, index in indexes.items():
    for bucket in ['replicated', 'discarded']:
        assert totals[phase][bucket] == index[bucket]
assert {k: totals['completed']['replicated'][k] - totals['primary']['replicated'][k]
        for k in blank()} == result['nativeMemoryTrace']['tail']

operations = collections.defaultdict(lambda: {part: dict(count=0, instructions=0) for part in ['entry', 'body', 'exit']})
phases = collections.defaultdict(lambda: dict(count=0, instructions=0))
profile = result['instructionProfile']
for before, after, row in zip(profile['before'], profile['after'], profile['rows']):
    assert before['canister'] == after['canister'] == row['canister']
    for old, new, delta in zip(before['snapshot']['operations'], after['snapshot']['operations'], row['operations']):
        name = old[0]['tag']
        assert name == new[0]['tag'] == delta['operation']
        assert len({int(delta[part]['count']) for part in ['entry', 'body', 'exit']}) == 1
        for part in ['entry', 'body', 'exit']:
            for key in ['count', 'instructions']:
                value = int(new[1][part][key]) - int(old[1][part][key])
                assert value == int(delta[part][key]) >= 0
                operations[name][part][key] += value
    for old, new, delta in zip(before['snapshot']['phases'], after['snapshot']['phases'], row['phases']):
        name = old[0]['tag']
        assert name == new[0]['tag'] == delta['phase']
        for key in ['count', 'instructions']:
            value = int(new[1][key]) - int(old[1][key])
            assert value == int(delta[key]) >= 0
            phases[name][key] += value
entry_exit = sum(parts[part]['instructions'] for parts in operations.values() for part in ['entry', 'exit'])
bodies = sum(parts['body']['instructions'] for parts in operations.values())
report = dict(status='PASS', result_sha256=sha(result_file.read_bytes()), artifact_sha256=launch['wasm_sha256'],
              recorded_original_run_guard_inputs=len(launch['source_before']), checked_embedded_harness_sources=len(packet['manifest']['harness']),
              checked_archived_build_inputs=len(build['inputs']), checked_trace_rows=len(seen), live_sources_verified=verify_live,
              exact_work=expected, totals=totals, primary_profile_operations=operations,
              primary_profile_phases=phases, primary_operations_entry_exit=entry_exit,
              primary_operations_bodies=bodies,
              primary_native_outside_operation_spans=totals['primary']['replicated']['instructions']-entry_exit-bodies,
              completed_functions=dict(sorted(functions.items(), key=lambda row: -row[1]['instructions'])),
              primary_rounds=result['rounds'], tail_rounds=tail['rounds'],
              observed_complete_instruction_change_percent=(totals['completed']['replicated']['instructions']/386486115834-1)*100,
              caveats=['Spans are primary only, inclusive of incurred page charges and observer cost.',
                       'Nested phases overlap operations; operation sums require the reviewed disjoint call graph.',
                       'One diagnostic run, changed scheduling; no pure CPU or causal subsystem attribution.',
                       'Historical replay validates archived artifact/server hash records and original unchanged-source receipts; optional --verify-live rechecks original files.',
                       'Source/server hash guard checked; server/source binary correspondence not reproduced.'])
print(json.dumps(report, indent=2))
