#!/usr/bin/env python3
"""Actual macro emission, canonical startup bytecode and scoped executions."""
from pathlib import Path
import argparse,datetime,fcntl,json,os,shutil,subprocess,sys,tomllib,uuid
import kani,native_witness,run_receipt,stable_authority

ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/startup-admission'
MANIFEST=Path(__file__).with_suffix('.toml')
HARNESS='actual_generated_admission_replaces_the_gate'

def output_dir(label):
    p=kani.TEMP/('startup-admission-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8])
    p.mkdir();(p/'temp').mkdir();return p

def sources():
    paths=[p for p in PROOFS.rglob('*') if p.is_file()]
    paths += [p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.patch','.nix')]
    paths += [ROOT/'tools/env.sh']
    names=subprocess.check_output(['git','-C',str(ROOT/'cdk-rsx'),'ls-files','ver1'],text=True).splitlines()
    paths += [ROOT/'cdk-rsx'/name for name in names if name.endswith(('.rs','.toml','.lock','.py','.json'))]
    return list(dict.fromkeys(paths))

def snapshot(paths):return {str(p.relative_to(ROOT)):kani.sha(p) for p in paths}

def native_stage(out):
    project=out/'project';project.mkdir()
    for source in (PROOFS/'native').iterdir():
        if source.is_file():
            value=source.read_text()
            if source.name in ('Cargo.toml','generate.rs'):
                value=value.replace('../../../../cdk-rsx/',str(ROOT/'cdk-rsx')+'/')
                kani.require(value.replace(str(ROOT/'cdk-rsx')+'/','../../../../cdk-rsx/')==source.read_text(),'Native source relocation changed more than paths')
            (project/source.name).write_text(value)
    return project

def native_build(out,before,paths):
    compiler=native_witness.compiler_identity();cargo=Path(compiler['path']).parent/'cargo'
    cargo_sha=native_witness.executable_hash(cargo)
    env,environment_sources=stable_authority.native_environment(out,Path(compiler['path']))
    project=native_stage(out)
    staged={'project/'+p.name:kani.sha(p) for p in project.iterdir() if p.is_file()}
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':staged,'compiler':compiler,'cargo':{'path':str(cargo),'sha256':cargo_sha},'environmentSources':environment_sources,'scope':'native actual SDK root generator and generated lifecycle; not a Wasm/IC theorem'})
    meta=subprocess.run([str(cargo),'metadata','--manifest-path',str(project/'Cargo.toml'),'--locked','--offline','--format-version','1'],cwd=project,env=env,text=True,capture_output=True,timeout=120)
    (out/'metadata.json').write_text(meta.stdout);(out/'metadata.stderr').write_text(meta.stderr)
    kani.require(meta.returncode==0,'Startup native metadata boundary: '+meta.stderr)
    graph=json.loads(meta.stdout);deps=stable_authority.dependency_snapshot(graph,project)
    (out/'dependencies.json').write_text(json.dumps(deps,indent=2)+'\n')
    sealed={p.name:kani.sha(p) for p in (out/'metadata.json',out/'metadata.stderr',out/'dependencies.json')}
    def unchanged():
        receipt.verify();kani.require(snapshot(paths)==before,'Startup source changed')
        kani.require(native_witness.compiler_identity()==compiler,'Startup compiler changed')
        native_witness.executable_hash(cargo,cargo_sha)
        kani.require(stable_authority.dependency_snapshot(graph,project)==deps,'Startup dependency source changed')
        kani.require(all(run_receipt.regular(Path(p)) and kani.sha(Path(p))==h for p,h in environment_sources.items()),'Startup environment changed')
        kani.require(all(run_receipt.regular(out/p) and kani.sha(out/p)==h for p,h in sealed.items()),'Startup artifact changed')
    def command(name,args,expected=0):
        unchanged()
        with (out/(name+'.stdout')).open('w') as stdout,(out/(name+'.stderr')).open('w') as stderr:
            r=subprocess.run(list(map(str,args)),cwd=project,env=env,stdout=stdout,stderr=stderr,timeout=180)
        unchanged();sealed.update({name+s:kani.sha(out/(name+s)) for s in ('.stdout','.stderr')})
        kani.require(r.returncode==expected,'Startup '+name+' failed: '+str(out/(name+'.stderr')))
        return r.returncode
    command('build-generator',[cargo,'build','--locked','--offline','--target',kani.PIN['target'],'--bin','startup-generate'])
    generator=out/'target'/kani.PIN['target']/'debug/startup-generate'
    sealed[str(generator.relative_to(out))]=native_witness.executable_hash(generator)
    generated=out/'generated'
    command('generate',[generator,generated])
    kani.require((out/'generate.stdout').read_text()=='STARTUP_GENERATED_OK\n','Wrong startup generator sentinel')
    for p in generated.iterdir():sealed[str(p.relative_to(out))]=kani.sha(p)
    env['STARTUP_GENERATED_ROOT']=str(generated/'root.rs')
    command('build-native',[cargo,'build','--locked','--offline','--target',kani.PIN['target'],'--bin','startup-native'])
    witness=out/'target'/kani.PIN['target']/'debug/startup-native'
    sealed[str(witness.relative_to(out))]=native_witness.executable_hash(witness)
    command('native',[witness]);kani.require((out/'native.stdout').read_text()=='STARTUP_NATIVE_OK\n' and not (out/'native.stderr').read_text(),'Startup native caller failed')
    unchanged()
    (out/'native.json').write_text(json.dumps({'factory':kani.git(ROOT,'rev-parse','HEAD'),'compiler':compiler,'sources':before,'artifacts':sealed,'compile_exit':0,'run_exit':0},indent=2)+'\n')
    return generated,unchanged

def frontend():
    run_receipt.checkout(ROOT);out=output_dir('frontend');paths=sources();before=snapshot(paths)
    generated,unchanged=native_build(out,before,paths)
    context='''struct Catalog;
impl Catalog { fn digest(&self, _: &[[u8;32]]) -> [u8;32] { [0x22;32] } }
const __CDK_RSX_SOURCE_CATALOG_0:Catalog=Catalog;
const __CDK_RSX_POLICIES:&[[u8;32]]=&[];
fn __cdk_rsx_catalog_digest()->[u8;32] { [0x11;32] }
'''
    (out/'main.rs').write_text(context+(generated/'admission.rs').read_text()+'\ninclude!('+json.dumps(str(PROOFS/'kani/admission.rs'))+');\nfn main(){}\n')
    tools=kani.kani_install.capture(kani.TEMP)
    env=kani.environment();env['CARGO_HOME']=str(kani.TEMP/'startup-kani-cargo-home');env['RUSTFLAGS']='--edition=2024 -A dead_code'
    cmd=[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'kani-target','-Z','unstable-options','--exact','--harness',HARNESS,'--harness-timeout','90s','--export-json',out/'result.json']
    print('STARTUP_FRONTEND',out,flush=True)
    with(out/'kani.log').open('w') as log:r=subprocess.run(list(map(str,cmd)),cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    unchanged();kani.kani_install.verify(tools,kani.TEMP)
    (out/'frontend.json').write_text(json.dumps({'child_exit':r.returncode,'toolIdentity':tools,'command':list(map(str,cmd)),'main_sha256':kani.sha(out/'main.rs'),'scope':'actual emitted admission/TLS with explicit fixed catalog-value context; frontend only until independently inventoried report admitted'},indent=2)+'\n')
    print('STARTUP_FRONTEND_RESULT',r.returncode,out,flush=True)

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('frontend',),default='frontend',nargs='?');args=parser.parse_args()
    try:
        with(kani.TEMP/'.startup-admission.lock').open('w') as lock:
            fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB);frontend()
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as e:
        print('Startup refused:',e,file=sys.stderr);sys.exit(1)
