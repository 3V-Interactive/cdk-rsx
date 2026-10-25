from pathlib import Path
import datetime, hashlib, json, os, shutil, subprocess, time

base = Path('/srv/shared/code/icrustmem')
root = Path.cwd()
folder = base/'rrt/tmp/perf-round4'
built = folder/'final-compact-body-fourcans-canonical'
ordinary = folder/'final-compact-body-fourcans'
observer = folder/'final-compact-body-fourcans-outer'
name = 'rrt-fourcans-canister'
stem = built/'canonical'/name
sha = lambda p: hashlib.sha256(Path(p).read_bytes()).hexdigest()
record = lambda p: {'path':str(Path(p).resolve()),'bytes':Path(p).stat().st_size,'sha256':sha(p)}
write = lambda p,v: Path(p).write_text(json.dumps(v,indent=2)+'\n')
guard = json.loads((built/'process-receipt.json').read_text())
assert guard['returncode'] == 0 and guard['changed_files'] == []
inputs = json.loads((built/'frozen-inputs.json').read_text())['inputs']
assert all(sha(root/p) == h for p,h in inputs.items())
did_control = base/'rrt/tmp/perf-round3/join-results-fourcans-canonical/canonical'/f'{name}.did'
assert stem.with_suffix('.did').read_bytes() == did_control.read_bytes()
source = {'snapshot':'source-before.json.gz','snapshot_sha256':sha(built/'source-before.json.gz'),
          'files':list(inputs), 'capturedAt':guard['started_at'],
          'scope':'All frozen source/build inputs before compilation at623f8d6b; compactbb14/af0 plus body7e+584+44b on selected8b, excluding held candidates. Fixtures/research are separate commits.'}
write(built/'source.json',source)
write(built/'source-build-receipt.json', {
    'source_snapshot_sha256':source['snapshot_sha256'],'source_files':len(inputs),
    'source_unchanged_during_build':True,'wasm_sha256':sha(stem.with_suffix('.wasm')),
    'body_runtime':['7e7f9601','584133b4','44babe7b'],'frozen_composite':'623f8d6b','selected_runtime_base':'8b239b71',
    'fresh_native_did_equal_87e_control':True})
server = base/'ver1/tmp/pocketic16/pocket-ic'
instrument = base/'rrt/tmp/instruction-profile/instrument-target/x86_64-unknown-linux-gnu/release/rrt-message-instrument'
wasmtool = built/'qualified-wasm-tool'
review = json.loads((base/'rrt/tmp/perf-round2/phase7-fourcans-native-terminal/harness-source-review.json').read_text())
assert all(sha(p['path']) == p['sha256'] for p in review['files'])
extra = [base/'rrt/bench/fourcans-rsx/bench/benchmark.mjs',
         base/'rrt/bench/fourcans-rsx/scripts/heavy-screen.py',
         base/'rrt/bench/fourcans-rsx/scripts/package-artifact.mjs',
         base/'rrt/bench/chat-rsx/scripts/verify-build.mjs']
harness_inputs = {p['path']:p['sha256'] for p in review['files']}
harness_inputs.update({str(p):sha(p) for p in extra})
write(built/'harness-source-review.json', {**review, 'extra_frozen_files':[record(p) for p in extra],
    'same_qualified16_pins':True, 'all_pinned_before_packaging':True})
subprocess.run(['node',str(base/'rrt/bench/fourcans-rsx/scripts/package-artifact.mjs'),
                str(stem),str(ordinary),str(server),str(built/'source.json')],check=True)
observer.mkdir(exist_ok=False)
with (observer/'instrument.log').open('wb') as log:
    subprocess.run([str(instrument),str(ordinary/'reactor_cell.wasm'),str(observer/'reactor_cell.wasm'),str(observer/'observer-receipt.json')],stdout=log,stderr=subprocess.STDOUT,check=True)
receipt = json.loads((observer/'observer-receipt.json').read_text())
assert receipt['original_function_bodies_unchanged'] and receipt['data_memory_table_definitions_imports_unchanged']
assert receipt['input_sha256'] == sha(ordinary/'reactor_cell.wasm')
assert receipt['output_sha256'] == sha(observer/'reactor_cell.wasm')
assert receipt['original_candid_sha256'] == sha(ordinary/'reactor_cell.did')
(observer/'reactor_cell.idl.mjs').write_bytes(subprocess.check_output(['didc','bind',str(observer/'reactor_cell.did'),'--target','js']))
with (observer/'check-candid.txt').open('wb') as log:
    subprocess.run([str(wasmtool),'check-candid',str(observer/'reactor_cell.wasm'),str(observer/'reactor_cell.did')],stdout=log,stderr=subprocess.STDOUT,check=True)
(observer/'inspect.json').write_bytes(subprocess.check_output([str(wasmtool),'inspect',str(observer/'reactor_cell.wasm')]))
write(observer/'manifest.json', {
    'format':'rrt-fourcans-returning-entry-observer-v1',
    'implementation':'cdk-rsx compact Native values plus body256 and private IndirectMap records; complete returning-entry observer',
    'scope':'Canonical source artifact with unchanged original function bodies plus matched observer overhead; separate short diagnostic screen, not full qualification.',
    'sourceCanonicalManifest':record(ordinary/'manifest.json'),
    'canonicalArtifacts':json.loads((ordinary/'manifest.json').read_text())['canonical'],
    'observerReceipt':record(observer/'observer-receipt.json'),
    'observer':receipt,'instrumenter':record(instrument),'wasmTool':record(wasmtool),'server':record(server),
    'outputs':[record(observer/f'reactor_cell.{s}') for s in ['wasm','did','idl.mjs']]})
write(built/'package-receipt.json', {'ordinary':record(ordinary/'reactor_cell.wasm'),
    'observer':record(observer/'reactor_cell.wasm'),'source_guarded':len(inputs),
    'fresh_native_did_equal_87e_control':True,'observer_original_bodies_unchanged':True})
