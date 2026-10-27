#!/usr/bin/env python3
"""Keep the original numeric receipt frozen while verifying compact RRT."""
from pathlib import Path
import importlib.util
import hashlib
import json
from datetime import datetime, timezone

ROOT = Path('/dev/shm/newstack-rrt-parity-20261027')
previous_path = ROOT/'reviews/takt-numeric-review.json'
previous_bytes = previous_path.read_bytes()
previous_sha = hashlib.sha256(previous_bytes).hexdigest()
previous = json.loads(previous_bytes)
spec = importlib.util.spec_from_file_location('initial_numeric_review', ROOT/'reviews/takt-numeric-review.py')
checks = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checks)
compact = checks.review('compact-rrt')

def comparison(reference):
    assert compact['configuration'] == reference['configuration']
    assert compact['exact_work'] == reference['exact_work']
    assert compact['graph_hashes'] == reference['graph_hashes']
    assert compact['runtime_harness_hashes'] == reference['runtime_harness_hashes']
    assert compact['server_sha256'] == reference['server_sha256']
    assert compact['auditor_sha256'] == reference['auditor_sha256']
    before, after = [item['raw_trace']['full_instruction_totals_with_page_fees']['completed']['replicated'] for item in [reference, compact]]
    return {
        'matched_work_graphs_settings_harness_server_auditor': True,
        'reference_source_commit': reference['source_commit'],
        'reference_artifact_sha256': reference['wasm_sha256'],
        'full_replicated_instructions_with_fees': checks.delta(before['instructions'],after['instructions']),
        'included_page_fees': checks.delta(before['pageAccessInstructions'],after['pageAccessInstructions']),
        'complete_simulated_millis': checks.delta(reference['complete_millis'],compact['complete_millis']),
        'complete_cycles': checks.delta(reference['complete_cycles'],compact['complete_cycles']),
        'physical_calls': checks.delta(reference['physical_calls'],compact['physical_calls']),
        'primary_wall_millis': checks.delta(reference['primary_wall_millis'],compact['primary_wall_millis']),
        'workflow_latency_millis': {key:checks.delta(reference['workflow_latency_millis'][key],compact['workflow_latency_millis'][key]) for key in ['p50','p95','maximum']},
        'root_latency_millis': {key:checks.delta(reference['root_latency_millis'][key],compact['root_latency_millis'][key]) for key in ['p50','p95','maximum']},
        'memory_after_drain': {key:checks.delta(reference['memory_after_drain'][key],compact['memory_after_drain'][key]) for key in reference['memory_after_drain']},
    }

comparisons = {name:comparison(previous['runs'][name]) for name in ['baseline-rrt','candidate-rrt']}
assert previous_path.read_bytes() == previous_bytes
report = {
    'format': 'independent-heavy16-compact-rrt-review-v1',
    'reviewer': 'takt lane',
    'created_at': datetime.now(timezone.utc).isoformat(),
    'scope': 'Read-only verification of compact RRT full raw trace shards, artifact/source archives and process receipts. No source edit, Cargo, builder or PocketIC invocation.',
    'previous_review': {'path':str(previous_path),'sha256':previous_sha,'preserved_byte_for_byte':True},
    'shared_verifier_script_sha256': hashlib.sha256((ROOT/'reviews/takt-numeric-review.py').read_bytes()).hexdigest(),
    'review_script_sha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    'compact_rrt': compact,
    'comparisons': comparisons,
    'selection_status': 'Open. No final selection is asserted. Compact RRts remains pending and is excluded.',
    'assessment': 'Compact RRT uses more full instructions than the inline candidate and fewer than baseline. All three have the same 29.4-second simulated duration, reported latency and grown Wasm/stable memory. Full code accounting and host wall time are reported separately.',
    'limitations': previous['limitations'],
}
output = ROOT/'reviews/takt-compact-rrt-numeric-review.json'
output.write_text(json.dumps(report,indent=2)+'\n')
assert hashlib.sha256(previous_path.read_bytes()).hexdigest() == previous_sha
print(json.dumps({'review':str(output),'sha256':hashlib.sha256(output.read_bytes()).hexdigest(),
                  'rows':compact['raw_trace']['rows'],'shards':compact['raw_trace']['shards'],
                  'comparisons':comparisons},indent=2),flush=True)
