from pathlib import Path
import datetime,gzip,hashlib,json,os,shutil,subprocess,time
root=Path.cwd();base=Path('/srv/shared/code/icrustmem');folder=base/'rrt/tmp/perf-round4'
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
write=lambda p,v:Path(p).write_text(json.dumps(v,indent=2)+'\n')
folders=['ver1/crates','ver1/tools','rrt/crates','rrt/examples/reactor-probe','rrt/examples/takt-probe','rrt/tests/reactor-ic','rrt/tests/takt-ic','ver1/research/experiments/value-slot-ic','ver1/research/experiments/value-slot-abi-ic','ver1/research/experiments/partial-join-ic']
paths={str(p.relative_to(root)) for d in folders for p in (root/d).rglob('*') if p.is_file() and p.suffix in {'.rs','.toml','.lock','.json','.py','.sh','.mjs','.ld'} and not {'target','__pycache__'}.intersection(p.relative_to(root/d).parts)}
paths.update(['rrt/Cargo.toml','rrt/Cargo.lock','ver1/Cargo.toml','ver1/Cargo.lock','ver1/.cargo/config.toml','ver1/rust-toolchain.toml','ver1/research/experiments/build-parallel/build-parallel.py'])
inputs={p:sha(root/p) for p in sorted(paths)}
assert not subprocess.check_output(['git','status','--porcelain'],text=True)
control=base/'rrt/tmp/perf-round4/compact-values-lifecycle'
families=[('reactor','rrt/examples/reactor-probe/Cargo.toml','rrt-reactor-probe',[('v1',None),('v2','revision-two')]),('takt','rrt/examples/takt-probe/Cargo.toml','rrt-takt-probe',[('v1',None),('v2','revision-two'),('bad','incompatible'),('changed','changed-definition')]),('value','ver1/research/experiments/value-slot-ic/canister/Cargo.toml','value-slot-lifecycle',[('v1',None),('replacement','replacement-binary'),('incompatible','incompatible')]),('abi','ver1/research/experiments/value-slot-abi-ic/canister/Cargo.toml','value-slot-abi',[('new-small',None),('new-medium','medium-error')]),('partial','ver1/research/experiments/partial-join-ic/canister/Cargo.toml','partial-join-lifecycle',[('v1',None),('replacement','replacement-binary')])]
for family,manifest,package,variants in families[2:]:
 out=folder/f'final-compact-body-{family}-lifecycle';out.mkdir(exist_ok=False)
 write(out/'source-before.json',inputs)
 with gzip.open(out/'source-before.json.gz','wt') as f:json.dump({p:(root/p).read_text() for p in inputs},f)
 rows=[]
 if family=='abi':
  prior=json.loads((control/'build-receipt.json').read_text())
  for name in ['old-small','old-medium']:
   shutil.copytree(control/name,out/name)
   row=next(r for r in prior['artifacts'] if r['revision']==name)
   assert sha(out/name/(package+'.wasm'))==row['wasm_sha256']
   rows.append({**row,'reused_control':True,'canonical_source':str(control/name)})
 for label,feature in variants:
  frozen=out/f'frozen-{label}.json';write(frozen,{'format':1,'package':package,'library':package.replace('-','_'),'feature_options':['--features',feature] if feature else [],'inputs':inputs})
  command=['python3','ver1/research/experiments/build-parallel/build-parallel.py','--manifest-path',manifest,'--package',package,'--name',package,'--locked','--offline','--out-dir',str(out/label),'--native-target',str(base/'rrt/tmp/perf-round1/target-sdk'),'--frozen-inputs',str(frozen),'--source-root',str(root),'--evidence',str(out/f'stages-{label}')]
  if feature:command+=['--features',feature]
  t=time.monotonic();started=datetime.datetime.now(datetime.timezone.utc).isoformat()
  print(json.dumps({'launch':family,'variant':label,'started_at':started}),flush=True)
  with (out/f'build-{label}.log').open('wb') as log:r=subprocess.run(command,stdout=log,stderr=subprocess.STDOUT)
  changed=[p for p,h in inputs.items() if sha(root/p)!=h]
  row={'revision':label,'variant':label,'features':[feature] if feature else [],'command':command,'wall_seconds':time.monotonic()-t,'returncode':r.returncode,'changed_files':changed,'started_at':started}
  if r.returncode==0:
   stem=out/label/package
   row.update(wasm_sha256=sha(stem.with_suffix('.wasm')),wasm_bytes=stem.with_suffix('.wasm').stat().st_size,did_sha256=sha(stem.with_suffix('.did')))
   if family in ['value','abi','partial']:(out/label/'bindings.mjs').write_bytes(subprocess.check_output(['didc','bind',str(stem.with_suffix('.did')),'--target','js']))
  rows.append(row)
  receipt={'runtime':'623f8d6b9ef538bf9663b2638b386f5bee713348','fixture_source':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),'source_files':len(inputs),'source_hashes':inputs,'sources':{'candidate':{'root':str(root),'commit':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()},'old_controls':str(control)},'jobs':rows,'artifacts':rows,'source_unchanged':not changed,'status':'building','scope':'Exact final623 production with unchanged qualified fixtures; ABI-negative fixture copied verbatim fromd51b3aad. OldABI controls reused byhash; no compatibility implementation.'}
  write(out/'build-receipt.json',receipt);print(json.dumps({'finished':family,**row}),flush=True)
  assert r.returncode==0 and not changed
 receipt.update(status='built_with_unchanged_sources');write(out/'build-receipt.json',receipt)
 print(json.dumps({'family_complete':family,'canonical_variants':len(variants),'source_files':len(inputs)}),flush=True)
