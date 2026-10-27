#!/usr/bin/env python3
"""Verify compact RRts and record measured evidence for the selected pair."""
from pathlib import Path
import importlib.util
import hashlib
import json
import subprocess
from datetime import datetime, timezone

ROOT = Path('/dev/shm/newstack-rrt-parity-20261027')
prior_paths = [ROOT/'reviews/takt-numeric-review.json', ROOT/'reviews/takt-compact-rrt-numeric-review.json']
prior_bytes = {str(path):path.read_bytes() for path in prior_paths}
prior_hashes = {path:hashlib.sha256(data).hexdigest() for path,data in prior_bytes.items()}
initial, compact_rrt_review = [json.loads(prior_bytes[str(path)]) for path in prior_paths]
spec = importlib.util.spec_from_file_location('initial_numeric_review', ROOT/'reviews/takt-numeric-review.py')
checks = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checks)
compact_rrts = checks.review('compact-rrts')

def compare(before, after):
    for key in ['configuration','exact_work','graph_hashes','runtime_harness_hashes','server_sha256','auditor_sha256']:
        assert before[key] == after[key], key
    b,a=[row['raw_trace']['full_instruction_totals_with_page_fees']['completed']['replicated'] for row in [before,after]]
    return {
        'matched_work_graphs_settings_harness_server_auditor':True,
        'full_replicated_instructions_with_fees':checks.delta(b['instructions'],a['instructions']),
        'included_page_fees':checks.delta(b['pageAccessInstructions'],a['pageAccessInstructions']),
        'complete_simulated_millis':checks.delta(before['complete_millis'],after['complete_millis']),
        'complete_cycles':checks.delta(before['complete_cycles'],after['complete_cycles']),
        'physical_calls':checks.delta(before['physical_calls'],after['physical_calls']),
        'primary_wall_millis':checks.delta(before['primary_wall_millis'],after['primary_wall_millis']),
        'workflow_latency_millis':{key:checks.delta(before['workflow_latency_millis'][key],after['workflow_latency_millis'][key]) for key in ['p50','p95','maximum']},
        'root_latency_millis':{key:checks.delta(before['root_latency_millis'][key],after['root_latency_millis'][key]) for key in ['p50','p95','maximum']},
        'queue_delay_millis':{key:checks.delta(before['queue_delay_millis'][key],after['queue_delay_millis'][key]) for key in ['p50','p95','maximum']},
        'memory_after_drain':{key:checks.delta(before['memory_after_drain'][key],after['memory_after_drain'][key]) for key in before['memory_after_drain']},
    }

def git_raw(*args):
    return subprocess.check_output(['git','-C',str(ROOT/'compact'),*args])

def git(*args):
    return git_raw(*args).strip()

selected_commit=git('rev-parse','c8e09f9a').decode()
source_mapping={}
for family,measured in [('rrt',initial['runs']['candidate-rrt']),('rrts',compact_rrts)]:
    relative=f'{family}/crates/'+('cdk-rsx-takt' if family=='rrt' else 'cdk-rsx-rrts-takt')+'/src/engine.rs'
    selected_engine=hashlib.sha256(git_raw('show',f'{selected_commit}:{relative}')).hexdigest()
    artifact_name='candidate-rrt' if family=='rrt' else 'compact-rrts'
    manifest=checks.load(ROOT/'artifacts'/artifact_name/'manifest.json')
    source,=[row for row in manifest['sources'] if row['path'].endswith('/'+relative)]
    assert selected_engine == source['sha256']
    trees={}
    for path in [f'{family}/crates',f'{family}/bench/fourcans','crypto','tools']:
        old=git('rev-parse',f"{measured['source_commit']}:{path}").decode()
        current=git('rev-parse',f'{selected_commit}:{path}').decode()
        assert old == current, path
        trees[path]=current
    sdk=git('rev-parse',f'{selected_commit}:cdk-rsx').decode()
    assert sdk == git('rev-parse',f"{measured['source_commit']}:cdk-rsx").decode() == '33f54b62b46a6693ff6e193a752e052eaa124884'
    source_mapping[family]={'measured_source_commit':measured['source_commit'],'measured_artifact_sha256':measured['wasm_sha256'],
                            'selected_engine_source_sha256':selected_engine,'matching_library_benchmark_crypto_and_tool_trees':trees,
                            'sdk_gitlink':sdk,'scope':'Source equality is checked. No new throughput measurement for the qualification commit is asserted.'}

report={
    'format':'independent-heavy16-selected-pair-review-v1',
    'reviewer':'takt lane',
    'created_at':datetime.now(timezone.utc).isoformat(),
    'scope':'Compact RRts full raw-trace/receipt verification plus selection comparison using the previously verified baseline, inline and compact RRT receipts. No builds, PocketIC or source edits.',
    'preserved_prior_reviews':[{'path':path,'sha256':digest,'preserved_byte_for_byte':True} for path,digest in prior_hashes.items()],
    'review_script_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    'shared_verifier_script_sha256':hashlib.sha256((ROOT/'reviews/takt-numeric-review.py').read_bytes()).hexdigest(),
    'compact_rrts':compact_rrts,
    'compact_rrts_vs_baseline':compare(initial['runs']['baseline-rrts'],compact_rrts),
    'compact_rrts_vs_inline':compare(initial['runs']['candidate-rrts'],compact_rrts),
    'selected_pair':{
        'selection_reported_by_root':{'rrt':'inline optional state','rrts':'boxed optional payload bounds'},
        'qualification_source_commit':selected_commit,
        'source_mapping':source_mapping,
        'rrt':{'measured_run':'candidate-rrt','artifact_sha256':initial['runs']['candidate-rrt']['wasm_sha256'],
               'vs_baseline':initial['comparisons']['rrt'],
               'compact_alternative_vs_inline':compact_rrt_review['comparisons']['candidate-rrt'],
               'assessment':'Inline has the lowest observed full instruction total among the three measured RRT artifacts. The simulated duration and reported latency/logical Wasm-stable memory match; this single-run evidence does not establish statistical significance.'},
        'rrts':{'measured_run':'compact-rrts','artifact_sha256':compact_rrts['wasm_sha256'],
                'assessment':'Boxed bounds has lower full instructions and a lower root p95 than baseline, with one additional 600ms completion round, higher median/maximum latency and greater stable memory. This is an explicit tradeoff, not blanket nonregression.'},
        'final_native_and_actual_ic_qualification':'Reported running by root; this numeric review does not assert their completion.'},
    'limitations':initial['limitations']+['Selected source equality does not turn a prior artifact receipt into a fresh measurement. Numbers remain attached to the exact measured Wasm SHA256.'],
}
for path,data in prior_bytes.items():assert Path(path).read_bytes()==data
output=ROOT/'reviews/takt-final-selection-numeric-review.json'
output.write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({'review':str(output),'sha256':hashlib.sha256(output.read_bytes()).hexdigest(),
                  'raw_rows':compact_rrts['raw_trace']['rows'],'raw_shards':compact_rrts['raw_trace']['shards'],
                  'compact_rrts_vs_baseline':report['compact_rrts_vs_baseline'],
                  'selected_source_commit':selected_commit},indent=2),flush=True)
