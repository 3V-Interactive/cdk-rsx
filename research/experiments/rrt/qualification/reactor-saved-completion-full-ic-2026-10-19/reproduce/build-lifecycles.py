from pathlib import Path
import datetime, hashlib, json, os, subprocess, time
root=Path.cwd();base=Path('/srv/shared/code/icrustmem');folder=base/'rrt/tmp/perf-round3'
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
paths={str(p.relative_to(root)) for directory in ['ver1/crates','ver1/tools','rrt/crates','rrt/examples/reactor-probe','rrt/examples/takt-probe','rrt/tests/reactor-ic','rrt/tests/takt-ic'] for p in (root/directory).rglob('*') if p.is_file() and p.suffix in {'.rs','.toml','.json','.py','.sh','.ld'}}
paths.update(['rrt/Cargo.toml','rrt/Cargo.lock','ver1/Cargo.toml','ver1/Cargo.lock','ver1/.cargo/config.toml','ver1/rust-toolchain.toml','ver1/research/experiments/build-parallel/build-parallel.py','rrt/tmp/saved-completion-screen/build-lifecycles.py'])
inputs={p:sha(root/p) for p in sorted(paths)}
assert sha(root/'rrt/crates/cdk-rsx-reactor/src/transport.rs')=='9f2b866fd712a88524f78fa42bf9e85f06901234641eae6b443d3c7f031afeff'
assert not subprocess.check_output(['git','status','--porcelain'],text=True)
for family,variants in [('reactor',[('v1',None),('v2','revision-two')]),('takt',[('v1',None),('v2','revision-two'),('bad','incompatible'),('changed','changed-definition')])]:
 out=folder/f'saved-completion-{family}-lifecycle';out.mkdir(exist_ok=False)
 (out/'source-before.json').write_text(json.dumps(inputs,indent=2)+'\n')
 jobs=[]
 for label,feature in variants:
  f={'format':1,'package':f'rrt-{family}-probe','library':f'rrt_{family}_probe','feature_options':['--features',feature] if feature else [],'inputs':inputs}
  frozen=out/f'frozen-{label}.json';frozen.write_text(json.dumps(f,indent=2)+'\n')
  cmd=['python3','ver1/research/experiments/build-parallel/build-parallel.py','--manifest-path',f'rrt/examples/{family}-probe/Cargo.toml','--package',f'rrt-{family}-probe','--name',f'rrt-{family}-probe','--locked','--offline','--out-dir',str(out/label),'--native-target',str(base/'rrt/tmp/native-chat-target'),'--frozen-inputs',str(frozen),'--source-root',str(root),'--evidence',str(out/f'stages-{label}')]
  if feature:cmd+=['--features',feature]
  started=datetime.datetime.now(datetime.timezone.utc).isoformat();t=time.monotonic()
  print(json.dumps({'launched':family,'variant':label,'started_at':started,'command':cmd}),flush=True)
  with (out/f'build-{label}.log').open('wb') as log:r=subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT)
  changed=[p for p,h in inputs.items() if sha(root/p)!=h]
  job={'variant':label,'feature':feature,'command':cmd,'wall_seconds':time.monotonic()-t,'returncode':r.returncode,'changed_files':changed,'started_at':started}
  jobs.append(job)
  (out/'build-receipt.json').write_text(json.dumps({'runtime':'1ee070bf','fixture_commit':'9c3661ce','source_head':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),'source_files':len(inputs),'source_hashes':inputs,'jobs':jobs},indent=2)+'\n')
  print(json.dumps({'finished':family,**job}),flush=True)
  assert r.returncode==0 and not changed
 print(json.dumps({'family_complete':family,'variants':len(jobs)}),flush=True)
