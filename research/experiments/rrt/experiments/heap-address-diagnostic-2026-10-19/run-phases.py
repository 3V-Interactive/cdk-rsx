"""N100 binary-only discriminator; original benchmark results remain primary."""
from pathlib import Path
import hashlib, json, os, shutil, subprocess, sys, time

MAIN = Path('/srv/shared/code/icrustmem')
assert sys.argv[1:] in [[], ['allocation'], ['headers']]
allocation = bool(sys.argv[1:])
headers = sys.argv[1:] == ['headers']
OUT = MAIN / ('rrt/tmp/perf-round3/heap-preview-allocator-headers' if headers else 'rrt/tmp/perf-round3/heap-preview-allocation' if allocation else 'rrt/tmp/perf-round3/heap-preview-phases')
TARGET = MAIN / 'rrt/tmp/perf-round1/sdk-app-target/x86_64-unknown-linux-gnu/release'
ROOT = Path(__file__).resolve().parents[4]
OUT.mkdir(exist_ok=False)
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
inputs = {
    'control': MAIN / 'rrt/tmp/perf-round2/native-map-sdk-app/inputs/rsx-heap.original.wasm',
    'grouped': MAIN / 'rrt/tmp/perf-round3/sdk-cache-groups-app/inputs/rsx-heap.original.wasm',
}
original_hashes = {str(p): sha(p) for p in inputs.values()}
source_paths = list(Path(__file__).parent.glob('*.rs')) + [Path(__file__), Path(__file__).with_name('Cargo.toml'), Path(__file__).with_name('Cargo.lock'), ROOT / 'bench/app-scenarios/runner/src/main.rs', ROOT / 'bench/app-scenarios/protocol/src/lib.rs', ROOT / 'bench/four-way/instrument/src/lib.rs']
source_hashes = {str(p): sha(p) for p in source_paths}
for name in ['preview-phases', 'preview-phase-runner']:
    shutil.copy2(TARGET / name, OUT / name)
commands = []
def run(command, log, env=None):
    started = time.monotonic()
    with (OUT / log).open('wb') as stream:
        status = subprocess.run(command, cwd=ROOT, env=env, stdout=stream, stderr=subprocess.STDOUT).returncode
    commands.append(dict(command=command, log=log, exit=status, wallSeconds=time.monotonic()-started))
    assert status == 0, commands[-1]

controls = []
for label, source in inputs.items():
    output = OUT / (label + '.wasm')
    run([str(OUT / 'preview-phases'), str(source), str(output)] + sys.argv[1:], label + '-instrument.log')
    receipt = json.loads(output.with_suffix('.instructions.json').read_text())
    assert receipt['input_sha256'] == original_hashes[str(source)]
    assert (receipt['only_original_body_change_is_preview_checkpoints'] or headers and receipt['allocator_register_capture_has_no_added_memory_loads']) and receipt['all_other_original_bodies_exact']
    assert receipt['import_data_memory_table_custom_sections_unchanged']
    controls.append(dict(name='rsx-heap-' + label, wasm=str(output), original=str(source), receipt=str(output.with_suffix('.instructions.json')), target='wasm64-unknown-unknown', memory64=True, persistent=False))
(OUT / 'controls.json').write_text(json.dumps(controls, indent=2) + '\n')
env = dict(os.environ, BENCH_SIZES='100', BENCH_TRIALS='3', BENCH_JOBS='2', APP_SCENARIOS_ARCHIVE=str(OUT), POCKET_IC_BIN=str(MAIN / 'ver1/tmp/pocketic16/pocket-ic'), TMPDIR=str(MAIN / 'tmp/p3phase'))
if allocation: env['PREVIEW_ALLOCATION_PROBE'] = '1'
Path(env['TMPDIR']).mkdir(parents=True, exist_ok=True)
run([str(OUT / 'preview-phase-runner')], 'run.log', env)
assert all(sha(Path(p)) == h for p, h in original_hashes.items())
assert all(sha(Path(p)) == h for p, h in source_hashes.items())
results = json.loads((OUT / 'results.json').read_text())
assert results['status'] == 'passed' and results['sizes'] == [100] and results['trials'] == 3
arms = {c['control'].removeprefix('rsx-heap-'): c for c in results['cohorts']}
assert set(arms) == {'control', 'grouped'}
rows = []
labels = ['prelude', 'decode_arguments', 'business_body_and_argument_cleanup', 'reply_preparation', 'reply_serialize', 'reply_publish_and_buffer_cleanup', 'teardown']
for before, after in zip(arms['control']['samples'], arms['grouped']['samples']):
    for k in ['case', 'trial', 'operations', 'actions', 'outcomes', 'inspection_before', 'inspection_after', 'memory_before', 'memory_after']:
        assert before[k] == after[k], k
    if headers:
        names = ['remove_calls', 'arena_self', 'removed_block_address', 'executed_head_store_address', 'executed_nonsplit_successor_address', 'path_top1_bin2']
        rows.append(dict(case=before['case'], trial=before['trial'], wholeDelta=after['whole_instructions']-before['whole_instructions'], noopDelta=after['noop_instructions']-before['noop_instructions'], captures={name: dict(control=before['preview_phases'][i], grouped=after['preview_phases'][i], controlRegion=before['preview_phases'][i]>>16, groupedRegion=after['preview_phases'][i]>>16) for i,name in enumerate(names)}))
        continue
    if allocation:
        a, b = before['preview_phases'], after['preview_phases']
        assert a[0] < a[1] < a[3] < a[4] < before['whole_instructions']
        assert b[0] < b[1] < b[3] < b[4] < after['whole_instructions']
        pointers = {name: dict(control=a[i], grouped=b[i], controlRegion=a[i]>>16, groupedRegion=b[i]>>16) for name,i in [('stock', 2), ('argument', 5)]}
        p, q = [0,a[0],a[1],a[3],a[4],before['whole_instructions']], [0,b[0],b[1],b[3],b[4],after['whole_instructions']]
        names = ['before_stock_allocation', 'stock_allocation', 'business_remainder', 'argument_release', 'after_argument_release']
    else:
        pointers = None
        p, q = [0] + before['preview_phases'] + [before['whole_instructions']], [0] + after['preview_phases'] + [after['whole_instructions']]
        names = labels
    rows.append(dict(case=before['case'], trial=before['trial'], wholeDelta=after['whole_instructions']-before['whole_instructions'], noopDelta=after['noop_instructions']-before['noop_instructions'], pointers=pointers, phases=[dict(phase=name, control=p[i+1]-p[i], grouped=q[i+1]-q[i], delta=(q[i+1]-q[i])-(p[i+1]-p[i])) for i,name in enumerate(names)]))
receipt = dict(diagnosticOnly=True, sourceHashes=source_hashes, originalHashes=original_hashes, sourceAndOriginalArtifactsUnchanged=True, commands=commands, tools={n: sha(OUT/n) for n in ['preview-phases', 'preview-phase-runner']}, pocketIcSha256=sha(Path(env['POCKET_IC_BIN'])), environment={k: env[k] for k in ['BENCH_SIZES', 'BENCH_TRIALS', 'BENCH_JOBS', 'POCKET_IC_BIN', 'TMPDIR']}, resultsSha256=sha(OUT/'results.json'), rows=rows, limits='Binary checkpoints add counter calls/global writes and alter block precharging. The interval labels include surrounding inlined setup/cleanup. No exact primary benchmark decomposition is claimed.')
(OUT / 'receipt.json').write_text(json.dumps(receipt, indent=2)+'\n')
print(json.dumps(rows, indent=2))
