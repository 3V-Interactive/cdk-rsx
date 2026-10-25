from pathlib import Path
import concurrent.futures,datetime,hashlib,json,os,subprocess,time
base=Path('/srv/shared/code/icrustmem'); root=Path.cwd(); folder=base/'rrt/tmp/perf-round3'
built=folder/'saved-completion-chat-canonical'; ordinary=folder/'saved-completion-chat'; observer=folder/'saved-completion-chat-outer'
stem=built/'canonical/rrt-chat-canister'; server=base/'ver1/tmp/pocketic16/pocket-ic'
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
rec=lambda p:{'path':str(Path(p).resolve()),'bytes':Path(p).stat().st_size,'sha256':sha(p)}
write=lambda p,v:Path(p).write_text(json.dumps(v,indent=2)+'\n')
inputs=json.loads((built/'frozen-inputs.json').read_text())['inputs']
assert all(sha(root/p)==h for p,h in inputs.items())
assert stem.with_suffix('.did').read_bytes()==(base/'rrt/tmp/perf-round2/phase7-native-heads-chat-canonical/canonical/rrt-chat-canister.did').read_bytes()
oldlaunch=json.loads((base/'rrt/tmp/perf-round2/phase7-native-heads-chat-observer-100k-250/launch.json').read_text())
pins={p['path']:p['sha256'] for p in oldlaunch['control_harness_pins']}
assert all(sha(p)==h for p,h in pins.items())
regular=base/'rrt/bench/chat-rsx'; observed=Path(oldlaunch['cwd'])
for p in (regular/'bench').glob('*.mjs'): pins[str(p)]=sha(p)
for p in [regular/'scripts/package-artifact.mjs',regular/'scripts/verify-build.mjs']:pins[str(p)]=sha(p)
write(built/'harness-source-review.json',{'control_observer_harness_exact':True,'pins':pins})
subprocess.run(['node',str(regular/'scripts/package-artifact.mjs'),str(stem),str(ordinary),str(server),str(built/'source.json')],check=True)
instrument=base/'rrt/tmp/instruction-profile/instrument-target/x86_64-unknown-linux-gnu/release/rrt-message-instrument'
wasmtool=base/'rrt/tmp/instruction-profile/app-target/x86_64-unknown-linux-gnu/release/cdk-rsx-wasm'
observer.mkdir(exist_ok=False)
with (observer/'instrument.log').open('wb') as log:
 subprocess.run([str(instrument),str(ordinary/'chat.wasm'),str(observer/'chat.wasm'),str(observer/'observer-receipt.json')],stdout=log,stderr=subprocess.STDOUT,check=True)
r=json.loads((observer/'observer-receipt.json').read_text())
assert r['original_function_bodies_unchanged'] and r['data_memory_table_definitions_imports_unchanged']
assert r['input_sha256']==sha(ordinary/'chat.wasm') and r['output_sha256']==sha(observer/'chat.wasm')
assert r['original_candid_sha256']==sha(ordinary/'chat.did')
(observer/'chat.idl.mjs').write_bytes(subprocess.check_output(['didc','bind',str(observer/'chat.did'),'--target','js']))
with (observer/'check-candid.txt').open('wb') as log:
 subprocess.run([str(wasmtool),'check-candid',str(observer/'chat.wasm'),str(observer/'chat.did')],stdout=log,stderr=subprocess.STDOUT,check=True)
write(observer/'manifest.json',{'format':'rrt-chat-returning-entry-observer-v1','implementation':'cdk-rsx saved-completion1ee','scope':'Canonical source artifact with unchanged original bodies plus matched complete-entry observer overhead; use exact Chat outer harness.','canonicalArtifacts':json.loads((ordinary/'manifest.json').read_text())['canonical'],'sourceCanonicalManifest':rec(ordinary/'manifest.json'),'observerReceipt':rec(observer/'observer-receipt.json'),'observer':r,'instrumenter':rec(instrument),'wasmTool':rec(wasmtool),'server':rec(server),'outputs':[rec(observer/f'chat.{s}') for s in ['wasm','did','idl.mjs']]})
write(built/'package-receipt.json',{'ordinary':rec(ordinary/'chat.wasm'),'observer':rec(observer/'chat.wasm'),'source_guarded':len(inputs),'fresh_native_did_equal_87e_control':True,'observer_original_bodies_unchanged':True})
def run(suffix,command,cwd,artifact):
 out=folder/f'saved-completion-chat-{suffix}';out.mkdir(exist_ok=False)
 launch={'command':command,'cwd':str(cwd),'artifact':str(artifact),'wasm_sha256':sha(artifact/'chat.wasm'),'runtime_commit':'1ee070bf','frozen_chat_source':'25a7f926','started_at':datetime.datetime.now(datetime.timezone.utc).isoformat(),'compilation_performed':False,'scope':'Fresh canonical candidate, exact qualified Chat recipe; separate PIC servers. Ordinary and observer may run concurrently; host wall is not a sequential speed comparison.'}
 write(out/'launch.json',launch);start=time.monotonic()
 with (out/'run.log').open('wb') as log: status=subprocess.run(command,cwd=cwd,stdout=log,stderr=subprocess.STDOUT).returncode
 changed=[p for p,h in pins.items() if sha(p)!=h]+[str(root/p) for p,h in inputs.items() if sha(root/p)!=h]
 result={**launch,'returncode':status,'wall_seconds':time.monotonic()-start,'changed_inputs':changed,'source_guarded':len(inputs),'harness_guarded':len(pins)}
 write(out/'process-receipt.json',result);print(json.dumps({'finished':suffix,**result}),flush=True)
 assert status==0 and not changed,result
suffix='correctness';out=folder/f'saved-completion-chat-{suffix}'
run(suffix,['node','bench/correctness.mjs',f'--build-dir={ordinary}',f'--results-dir={out}',f'--pocket-ic={server}'],regular,ordinary)
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
 futures=[]
 for suffix,cwd,artifact in [('ordinary-100k-250',regular,ordinary),('observer-100k-250',observed,observer)]:
  out=folder/f'saved-completion-chat-{suffix}'
  command=[x for x in oldlaunch['command'] if not x.startswith('--build-dir=') and not x.startswith('--results-dir=')]+[f'--build-dir={artifact}',f'--results-dir={out}']
  futures.append(pool.submit(run,suffix,command,cwd,artifact))
 for future in concurrent.futures.as_completed(futures):future.result()
