from pathlib import Path
import subprocess,json,hashlib,shutil
base=Path('/dev/shm/newstack-takt-ux-20261027');root=base/'apps'
messages=[json.loads(x) for x in (base/'logs/generator-final-artifact.jsonl').read_text().splitlines() if x.startswith('{')]
exe=Path(next(m['executable'] for m in messages if m.get('reason')=='compiler-artifact' and m.get('target',{}).get('name')=='takt-gen' and m.get('executable')))
cli=base/'bin/takt-gen-final';shutil.copy2(exe,cli)
rows=[]
def run(name,args,expected):
 p=subprocess.run([str(cli),*args],cwd=root,capture_output=True,text=True)
 (base/f'logs/{name}.log').write_text(p.stdout+p.stderr)
 assert p.returncode==expected,(name,p.returncode,p.stderr[-3000:])
 row={'case':name,'returncode':p.returncode,'log_sha256':hashlib.sha256((p.stdout+p.stderr).encode()).hexdigest()};rows.append(row)
 return p.stdout+p.stderr
manifest='rrt/bench/fourcans/Cargo.toml'
check=['check-project','--manifest-path',manifest,'--','--offline','--locked','--target','x86_64-unknown-linux-gnu']
run('check-project-real-app',check,0)
p=root/'rrt/bench/fourcans/src/workflows/local/local.takt.json';saved=p.read_bytes()
try:
 d=json.loads(saved);d['Types']['Operations']='O.MisspelledOperations';p.write_text(json.dumps(d,indent=2)+'\n')
 result=run('check-project-missing-symbol',check,1)
 assert 'local.takt.json:' in result and '/Types/Operations:' in result and 'unresolved import' in result,result[-6000:]
finally:p.write_bytes(saved)
run('check-project-restored-app',check,0)
# Scaffolding is create-only even when it is invoked twice.
out=base/'smoke/src/workflows/local';out.mkdir(parents=True,exist_ok=True)
doc=out/'local.takt.json';doc.write_bytes(saved)
run('scaffold-first',['scaffold',str(doc),'--scope','crate::workflows::local'],0)
files={str(p.relative_to(out)):p.read_bytes() for p in out.rglob('*') if p.is_file()}
run('scaffold-second',['scaffold',str(doc),'--scope','crate::workflows::local'],0)
assert files=={str(p.relative_to(out)):p.read_bytes() for p in out.rglob('*') if p.is_file()}
assert b'compile_error!' in (out/'memory/v1.rs').read_bytes()
(base/'smoke-authoring.json').write_text(json.dumps({'status':'PASS','cli_sha256':hashlib.sha256(cli.read_bytes()).hexdigest(),'cases':rows,'scaffold_files':sorted(files)},indent=2)+'\n')
print('PASS',len(rows),'authoring command cases')
