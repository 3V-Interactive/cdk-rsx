#!/usr/bin/env python3
import os,sys,json,hashlib,shutil,subprocess,time,tarfile
from pathlib import Path
OUT=Path(__file__).resolve().parent; LIVE=Path('/srv/shared/code'); SRC=OUT/'source'; TOOLS=OUT/'tools'; records=[]
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def cp(s,d):
 d.parent.mkdir(parents=True,exist_ok=True); shutil.copy2(s,d);records.append({'source':str(s),'copy':str(d.relative_to(OUT)),'sha256':sha(s),'bytes':s.stat().st_size})
def tree(s,d,ext=None):
 for p in sorted(s.rglob('*')):
  if p.is_file() and not set(p.relative_to(s).parts)&{'node_modules','build','results','research','.git','__pycache__','target'} and (ext is None or p.suffix in ext):cp(p,d/p.relative_to(s))
def save(n,v):(OUT/n).write_text(json.dumps(v,indent=2)+'\n')
assert not SRC.exists() and not TOOLS.exists()
for name in ['src','generator','helpers','examples/reactor/fourcans','checks/support']:
 tree(LIVE/'takt'/name,SRC/'takt'/name)
for name in ['package.json','package-lock.json','mops.toml','convention.md','guide.md','AGENTS.md']:cp(LIVE/'takt'/name,SRC/'takt'/name)
for repo in ['reactor','rechain']:
 tree(LIVE/repo/'src',SRC/repo/'src')
 cp(LIVE/repo/'mops.toml',SRC/repo/'mops.toml')
tree(LIVE/'rechain/vendor/ic-certification/src',SRC/'rechain/vendor/ic-certification/src')
tree(LIVE/'motoko_experiments/plugins/packages/fast/src',SRC/'motoko_experiments/plugins/packages/fast/src')
for dep in ['core@2.6.2','base@0.9.8','mosup@0.1.1']:
 tree(LIVE/'takt/.mops'/dep,SRC/'takt/.mops'/dep)
bundle=Path('/home/devbox/.local/lib/motoko-compute')
for name in ['moc','mo-rts.wasm','mo-rts-debug.wasm','install.json']:cp(bundle/name,TOOLS/name)
for name in ['icwire','sha256','mutable-map','queue','history-ring']:tree(bundle/'plugins'/name,TOOLS/'plugins'/name)
cp(Path(shutil.which('didc')),TOOLS/'didc')
# Copy only the JS generator's installed dependency closure; no npm writes in neighbors.
seen=set()
def module(name):
 if name in seen:return
 seen.add(name); p=LIVE/'takt/node_modules'/name; tree(p,SRC/'takt/node_modules'/name)
 for child in json.loads((p/'package.json').read_text()).get('dependencies',{}):module(child)
for name in ['ajv','jsonc-parser']:module(name)
packages=[('fast','../motoko_experiments/plugins/packages/fast/src'),('core','.mops/core@2.6.2/src'),('mosup','.mops/mosup@0.1.1/src'),('n-reactor','../reactor/src'),('base','.mops/base@0.9.8/src'),('rechain','../rechain/src'),('ic-certification','../rechain/vendor/ic-certification/src'),('n-takt','src')]
(OUT/'bin').mkdir(); mops=OUT/'bin/mops';mops.write_text('#!/usr/bin/env python3\nimport sys\nassert sys.argv[1:]==["sources"]\nprint('+repr(' '.join(x for n,p in packages for x in ['--package',n,p]))+')\n');mops.chmod(0o755)
(OUT/'tmp').mkdir(); (OUT/'artifacts').mkdir()
heads={n:subprocess.check_output(['git','rev-parse','HEAD'],cwd=LIVE/n,text=True).strip() for n in ['takt','reactor','rechain']}
statuses={n:subprocess.check_output(['git','status','--short'],cwd=LIVE/n,text=True) for n in heads}
save('source-before.json',records);save('source-state.json',{'heads':heads,'status':statuses,'generator_dependencies':sorted(seen)})
assert all(sha(Path(x['source']))==sha(OUT/x['copy'])==x['sha256'] for x in records)
env={**os.environ,'PATH':str(OUT/'bin')+':'+str(TOOLS)+':'+os.environ['PATH'],'TAKT_MOC':str(TOOLS/'moc'),'MOTOKO_PLUGINS':str(TOOLS/'plugins'),'MOTOKO_ICWIRE_PLUGIN':str(TOOLS/'plugins/icwire'),'MOC_RELEASE_RTS':str(TOOLS/'mo-rts.wasm'),'MOC_DEBUG_RTS':str(TOOLS/'mo-rts-debug.wasm'),'TMPDIR':str(OUT/'tmp'),'PYTHONDONTWRITEBYTECODE':'1'}
start=time.monotonic(); command=['node','examples/reactor/fourcans/test/build.mjs']
with (OUT/'build.log').open('w') as f:status=subprocess.run(command,cwd=SRC/'takt',env=env,stdout=f,stderr=subprocess.STDOUT).returncode
changed=[{'copy':r['copy'],'before':r['sha256'],'after':sha(OUT/r['copy'])} for r in records if sha(OUT/r['copy'])!=r['sha256']]
livechanged=[r['source'] for r in records if sha(r['source'])!=r['sha256']]
assert not livechanged,livechanged
# Canonical generator may rewrite generated workflow files before the compiler.
assert all('/generated/' in r['copy'] or r['copy'].endswith('/Progress.mo') or '/inspection/' in r['copy'] for r in changed),changed
outputs={}
if status==0:
 for n in ['reactor_cell.wasm','reactor_cell.did','reactor_cell.idl.mjs','reactor_cell.most']:
  p=SRC/'takt/checks/build'/n;shutil.copy2(p,OUT/'artifacts'/n);outputs[n]={'sha256':sha(p),'bytes':p.stat().st_size}
receipt={'format':1,'heads':heads,'dirty_sources_captured':True,'compiler':subprocess.check_output([str(TOOLS/'moc'),'--version'],env=env,text=True).strip(),'command':command,'cwd':str(SRC/'takt'),'environment':{k:env[k] for k in ['TAKT_MOC','MOTOKO_PLUGINS','MOTOKO_ICWIRE_PLUGIN','MOC_RELEASE_RTS','MOC_DEBUG_RTS']},'source_inputs':len(records),'source_before_sha256':sha(OUT/'source-before.json'),'source_live_unchanged':True,'regenerated_changes':changed,'exitCode':status,'compileSeconds':time.monotonic()-start,'outputs':outputs,'wasmSha256':outputs.get('reactor_cell.wasm',{}).get('sha256')}
save('build.json',receipt)
if status:print((OUT/'build.log').read_text()[-8000:]);sys.exit(status)
with tarfile.open(OUT/'source-and-tools-provenance.tar.gz','w:gz') as tar:
 for r in records:
  if '/node_modules/' not in r['copy'] and not r['copy'].startswith('tools/'):tar.add(OUT/r['copy'],arcname=r['copy'])
save('source-after.json',[{'path':r['copy'],'sha256':sha(OUT/r['copy'])} for r in records])
print(json.dumps(receipt,indent=2))
