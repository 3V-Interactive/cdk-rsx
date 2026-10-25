#!/usr/bin/env python3
import hashlib, json, os, pathlib, shutil, subprocess
root = pathlib.Path(__file__).resolve().parent
repo = root.parents[3]
bundle = pathlib.Path('/home/devbox/.local/lib/motoko-compute')
plugins = pathlib.Path('/srv/shared/code/motoko_experiments/plugins')
core = pathlib.Path('/srv/shared/code/takt/.mops/core@2.6.2/src')
digest = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
stage = root / 'sources'
for name in ['Map', 'Queue']:
    (stage/'fast').mkdir(exist_ok=True)
    shutil.copy2(plugins/f'packages/fast/src/{name}.mo', stage/f'fast/{name}.mo')
if not (stage/'core').exists(): shutil.copytree(core, stage/'core')
for name in ['mutable-map', 'queue']:
    if not (stage/'plugins'/name).exists(): shutil.copytree(bundle/'plugins'/name, stage/'plugins'/name)
    if not (stage/'plugin-source'/name).exists(): shutil.copytree(plugins/'plugins'/name, stage/'plugin-source'/name, ignore=shutil.ignore_patterns('_out'))
env = dict(os.environ, MOC_RELEASE_RTS=str(bundle/'mo-rts.wasm'), MOC_DEBUG_RTS=str(bundle/'mo-rts-debug.wasm'))
before = {str(p):digest(p) for p in [bundle/'moc',bundle/'mo-rts.wasm',bundle/'mo-rts-debug.wasm']}
source = {str(p.relative_to(root)):digest(p) for p in stage.rglob('*') if p.is_file()}
commands=[]
for name, plugin in [('map','mutable-map'),('queue','queue')]:
    command=[str(bundle/'moc'),'--enhanced-orthogonal-persistence','--plugin',str(stage/'plugins'/plugin),'--package','fast',str(stage/'fast'),'--package','core',str(stage/'core'),str(stage/f'{name}.mo'),'-o',str(root/'artifacts'/f'mofast-{name}.wasm')]
    subprocess.run(command,env=env,check=True)
    commands.append(command)
assert all(digest(pathlib.Path(p))==h for p,h in before.items())
assert all(digest(root/p)==h for p,h in source.items())
report={'commands':commands,'compiler_version':subprocess.check_output([str(bundle/'moc'),'--version'],text=True).strip(),'rts_environment':{k:env[k] for k in ['MOC_RELEASE_RTS','MOC_DEBUG_RTS']},'compiler_hashes':before,'source_hashes':source,'artifact_hashes':{str(p.relative_to(root)):digest(p) for p in (root/'artifacts').glob('*.wasm')}}
(root/'build.json').write_text(json.dumps(report,indent=2)+'\n')
