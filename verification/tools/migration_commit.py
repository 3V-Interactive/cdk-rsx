#!/usr/bin/env python3
"""Source-bound installed migration publication/rollback qualification."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, os, shlex, shutil, subprocess, sys, tomllib, uuid
import kani, native_witness, run_receipt, stable_authority, startup_admission as startup
from provider_resource import complete_item
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/migration-commit'
MANIFEST=Path(__file__).with_suffix('.toml')
HARNESS='actual_emitted_restore_publishes_only_after_callback_success'
NEGATIVE='negative_callback_error_publishes_target'
BODY='negative_emitted_restore_discards_callback_error'
NODE=Path('/nix/store/zv7jk9knz9g176az3rcm8wyxc68nms8a-nodejs-slim-24.22.1/bin/node')
NODE_SHA='fa212ff7a43ae43fd69ff0bbb40a5dea37a26f952e4af79cb4b0ff60b5d3a2b5'
IC_CHECKS=(
 'populated V1 KEEP preserves all mixed-engine rows and the exact shared stable image',
 'two late failures after owner conversion, app save and completed dirty frame restore V1 values, identities and every stable byte',
 'V1 to V2 preserves every key, scalar and nested byte owner while adding specified fields and removing obsolete owners',
 'successful target catalog publication rejects V1 and preserves the installed V2 state',
 'converted V2 survives populated KEEP and remains writable with stable owner identity and query purity')
IC_REFUSALS=('late migration failure 1','late migration failure 2','published V2 rejects downgrade')
GUARDS={
 'store-convert':('cdk-rsx-store/src/scope.rs','    fn convert<M: ModuleMemory, N: ModuleMemory>('),
 'store-write':('cdk-rsx-store/src/scope.rs','pub(crate) fn execute_write<R>('),
 'store-finish':('cdk-rsx-store/src/scope.rs','    fn finish(&self)'),
 'actor-upgrade':('cdk-rsx-store/src/lib.rs','    pub fn upgrade<N: ModuleMemory>('),
 'store-root-upgrade':('cdk-rsx-store/src/backend.rs','    pub(crate) fn upgrade_root<M: ModuleMemory, N: ModuleMemory>('),
 'store-hylix-write':('cdk-rsx-store/src/backend.rs','    fn hylix_write<R>('),
 'native-quarantine':('cdk-rsx-store/src/backend.rs',"impl Drop for ConversionGuard<'_>"),
 'records-finish':('cdk-rsx-store/src/hylix.rs','    pub(crate) fn finish(&self)'),
 'provider-using':('cdk-rsx-engine-hylix/src/context.rs','pub fn using<R>('),
 'provider-working':('cdk-rsx-engine-hylix/src/context.rs','struct WorkingFrame'),
 'provider-discard':('cdk-rsx-engine-hylix/src/context.rs','impl Drop for WorkingFrame'),
 'root-post-upgrade':('cdk-rsx/src/lib.rs','        pub extern "C" fn __cdk_rsx_post_upgrade()'),
 'root-checked-fatal':('cdk-rsx-macros/src/root.rs','            fn __cdk_rsx_checked<R>('),
}
def digest(text):return hashlib.sha256(text.encode()).hexdigest()
def source_fragments():
    result={}
    for name,(path,signature) in GUARDS.items():
        result[name]=complete_item((ROOT/'cdk-rsx/ver1/crates'/path).read_text(),signature)
    return result

def validate_guards(fragments):
    expected=tomllib.loads(MANIFEST.read_text())['source_guards']
    kani.require(set(expected)==set(GUARDS)==set(fragments),'Migration source guard inventory changed')
    kani.require(all(digest(value)==expected[name] for name,value in fragments.items()),'Migration source body guard changed')

def validate_ic_result(record):
    kani.require(type(record) is dict and set(record)=={'status','checks','failures','snapshots','boundary','stable','server','ownedInstance','artifacts','runner_sha256'}
        and record['status']=='PASS' and record['checks']==list(IC_CHECKS),'Migration installed exact check inventory changed')
    failures=record['failures']
    kani.require(type(failures) is list and len(failures)==len(IC_REFUSALS) and all(type(f) is dict and set(f)=={'name','message'}
        and f['name']==name and type(f['message']) is str and f['message'] for f,name in zip(failures,IC_REFUSALS)), 'Migration installed refusal inventory changed')
    kani.require([s['phase'] for s in record['snapshots']]==['old-populated','converted','fresh-work'],'Migration installed snapshot inventory changed')

def sources():
    paths=startup.sources()
    paths += [p for p in PROOFS.rglob('*') if p.is_file()]
    paths += [p for p in (ROOT/'tests/canisters/engine-composition-probe').rglob('*') if p.is_file()]
    paths += [ROOT/'verification/docs/workstreams/migration-commit-batch10.md']
    return list(dict.fromkeys(paths))

def native(out,unchanged):
    compiler=native_witness.compiler_identity();cargo=Path(compiler['path']).parent/'cargo'
    env,environment_sources=stable_authority.native_environment(out,Path(compiler['path']));env['CARGO_BUILD_JOBS']='2'
    cargo_sha=native_witness.executable_hash(cargo)
    project=out/'project';project.mkdir();staged={}
    for p in (PROOFS/'native').iterdir():
        if p.name=='main.rs':continue
        body=p.read_text()
        if p.name=='generate.rs':body=body.replace('../../../../cdk-rsx/',str(ROOT/'cdk-rsx')+'/')
        (project/p.name).write_text(body);staged['project/'+p.name]=kani.sha(project/p.name)
    receipt=run_receipt.write(ROOT,out,{'sources':unchanged.sources,'staged':staged,'compiler':compiler,'cargo':{'path':str(cargo),'sha256':cargo_sha},'environmentSources':environment_sources})
    sealed={};commands=[]
    def verify():
        unchanged();receipt.verify();kani.require(native_witness.compiler_identity()==compiler,'Migration compiler changed');native_witness.executable_hash(cargo,cargo_sha)
        kani.require(all(run_receipt.regular(Path(p)) and kani.sha(Path(p))==h for p,h in environment_sources.items()),'Migration environment source changed')
        kani.require(all(run_receipt.regular(out/p) and kani.sha(out/p)==h for p,h in sealed.items()),'Migration staged output changed')
    def command(label,args,expected=0,cwd=ROOT):
        verify()
        with(out/(label+'.stdout')).open('w') as stdout,(out/(label+'.stderr')).open('w') as stderr:
            result=subprocess.run(list(map(str,args)),cwd=cwd,env=env,stdout=stdout,stderr=stderr,timeout=180)
        verify();sealed.update({label+s:kani.sha(out/(label+s)) for s in ('.stdout','.stderr')})
        commands.append({'name':label,'command':list(map(str,args)),'exit':result.returncode})
        kani.require(result.returncode==expected,'Migration '+label+' failed: '+str(out/(label+'.stderr')))
    command('metadata',[cargo,'metadata','--manifest-path',project/'Cargo.toml','--locked','--offline','--format-version','1'])
    graph=json.loads((out/'metadata.stdout').read_text());dependencies=stable_authority.dependency_snapshot(graph,project)
    command('generator-build',[cargo,'build','--manifest-path',project/'Cargo.toml','--locked','--offline','--target',kani.PIN['target']])
    generator=out/'target'/kani.PIN['target']/'debug/migration-generate';sealed[str(generator.relative_to(out))]=native_witness.executable_hash(generator)
    generated=out/'generated';command('generate',[generator,generated])
    kani.require((out/'generate.stdout').read_text()=='MIGRATION_GENERATED_OK\n','Migration generator sentinel changed')
    (generated/'context.rs').write_bytes((PROOFS/'kani/context.rs').read_bytes())
    (generated/'main.rs').write_bytes((PROOFS/'native/main.rs').read_bytes())
    fragments=source_fragments();validate_guards(fragments)
    for name,text in {'finish':"impl Context<'_> {\n"+fragments['store-finish']+'\n}','write':fragments['store-write'],
        'working':fragments['provider-working']+'\n'+fragments['provider-discard'],'using':fragments['provider-using']}.items():
        (generated/(name+'.rs')).write_text(text+'\n')
    for p in generated.iterdir():sealed[str(p.relative_to(out))]=kani.sha(p)
    command('native-compile',[compiler['path'],'--edition=2024','-Cpanic=unwind',generated/'main.rs','-o',generated/'native'])
    sealed[str((generated/'native').relative_to(out))]=native_witness.executable_hash(generated/'native')
    command('native-run',[generated/'native'])
    kani.require((out/'native-run.stdout').read_text()=='MIGRATION_NATIVE_OK\n' and not (out/'native-run.stderr').read_text(),'Migration native sentinel/diagnostics changed')
    kani.require(stable_authority.dependency_snapshot(graph,project)==dependencies,'Migration generator dependency source changed')
    verify()
    return generated,verify,{'commands':commands,'compiler':compiler,'cargo_sha256':cargo_sha,'dependencies':dependencies,'environmentSources':environment_sources,'artifacts':sealed}

def kani_source(generated,suite):
    lifecycle=(generated/'lifecycle.rs').read_text()
    anchor='reopen () ? ;'
    if suite=='body':
        kani.require(lifecycle.count(anchor)==1,'Migration generated body anchor changed')
        lifecycle=lifecycle.replace(anchor,'let _ = reopen () ;')
    return 'include!('+json.dumps(str(PROOFS/'kani/context.rs'))+');\n'+lifecycle+'\ninclude!('+json.dumps(str(PROOFS/'kani/commit.rs'))+');\nfn main(){}\n'

def formal(out,generated,verify,suite):
    out.mkdir();(out/'main.rs').write_text(kani_source(generated,suite));main_sha=kani.sha(out/'main.rs')
    key='migration-commit-'+suite;harness=NEGATIVE if suite=='semantic' else BODY if suite=='body' else HARNESS
    kani.EXPECTED_HARNESSES[key]={harness}
    marker='NEGATIVE_CALLBACK_ERROR_PUBLISHED' if suite=='semantic' else 'NEGATIVE_EMITTED_RESTORE_LOST_CALLBACK_ERROR'
    if suite!='positive':kani.NEGATIVE_CONTROLS[key]=marker
    manifest=tomllib.loads(MANIFEST.read_text())
    if suite!='semantic':
        # Explicit independent helper inventory: the actual emitted app guard
        # plus the controlled digest leaf must both remain reachable assertions.
        emitted=str(out/'main.rs')
        manifest['files'][emitted]=main_sha
        manifest['suites'][key][harness].append(emitted+'::__cdk_rsx_publish_root')
    required=kani.kani_obligations.required(key,{harness},manifest=manifest)
    tool=kani.kani_install.capture(kani.TEMP);env=kani.environment();env['CARGO_HOME']=str(kani.TEMP/'migration-kani-cargo-home');env['RUSTFLAGS']='--edition=2024 -A dead_code'
    cmd=[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'kani-target','-Z','unstable-options','--exact','--harness',harness,'--harness-timeout','90s','--export-json',out/'result.json']
    with(out/'kani.log').open('w') as log:ran=subprocess.run(list(map(str,cmd)),cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    verify();kani.kani_install.verify(tool,kani.TEMP);kani.require(kani.sha(out/'main.rs')==main_sha,'Migration formal input changed')
    kani.validate_diagnostics((out/'kani.log').read_text());report=json.loads((out/'result.json').read_text());summary=kani.validate_report(report,key,ran.returncode,manifest=manifest)
    if suite!='positive':
        designated=[o for obligations in required.values() for o in obligations if o.category=='assertion' and o.description==kani.kani_obligations.normalized(json.dumps(marker))]
        failures=[c for result in report['verification_results']['results'] for c in result['checks'] if c['status']=='Failure']
        kani.require(len(designated)==len(failures)==1 and kani.kani_obligations.check_identity(failures[0])==designated[0],'Migration formal control failed away from designated assertion')
    return {'child_exit':ran.returncode,'summary':summary,'toolIdentity':tool,'command':list(map(str,cmd)),'main_sha256':main_sha}

def ic(out,unchanged,pocket_ic):
    native_witness.executable_hash(NODE,NODE_SHA)
    binary=pocket_ic.resolve(strict=True)
    kani.require(kani.sha(binary)=='9930ca48c613a019fb8d9bda9ffb39c204907e9244ca960508a84eee9e9af1f4','Unexpected provisioned PocketIC binary')
    runtime=kani.TEMP/'pocketic-runtime';packet=runtime/'runtime.json'
    kani.require(run_receipt.regular(packet),'Root-provisioned PocketIC runtime packet required')
    runtime_record=json.loads(packet.read_text());library_path=runtime/'lib'
    kani.require(runtime_record['binary']=={'path':str(binary),'sha256':kani.sha(binary)}
        and runtime_record['libraryPath']==str(library_path) and not library_path.is_symlink()
        and {p.name for p in library_path.iterdir()}=={'libunwind.so.8'}
        and kani.sha(library_path/'libunwind.so.8')==runtime_record['copiedFrom']['sha256'],
        'PocketIC runtime selection changed')
    runtime_files={str(p):kani.sha(p) for p in runtime.rglob('*') if p.is_file()}
    runtime_files.update(runtime_record['libraries']);runtime_files[runtime_record['copiedFrom']['path']]=runtime_record['copiedFrom']['sha256']
    shell=Path('/bin/sh').resolve(strict=True);runtime_files[str(shell)]=native_witness.executable_hash(shell)
    launcher=out/'pocketic-launcher'
    server_stderr=out/'pocketic-server.stderr'
    launcher_body='#!/bin/sh\nexport LD_LIBRARY_PATH='+shlex.quote(str(library_path))+'\nexec '+shlex.quote(str(binary))+' "$@" 2>'+shlex.quote(str(server_stderr))+'\n'
    launcher.write_text(launcher_body);launcher.chmod(0o755);launcher_sha=native_witness.executable_hash(launcher)
    def verify_runtime():
        startup.verify_runtime_files(runtime_files);native_witness.executable_hash(binary,runtime_record['binary']['sha256'])
        native_witness.executable_hash(launcher,launcher_sha)
        kani.require(launcher.read_text()==launcher_body,'PocketIC child-only launcher changed')
    verify_runtime()
    dependencies=(ROOT/'tests/pocketic/node_modules').resolve(strict=True);dep_sha=startup.minima_targets.tree_hash(dependencies)
    compiler=Path(native_witness.compiler_identity()['path']);env,environment_sources=stable_authority.native_environment(out,compiler)
    env['CARGO_BUILD_JOBS']='2'
    node_settings=startup.clear_node_options(env)
    pic_settings=startup.isolate_pic_state(env,out)
    def verify_host_environment():
        kani.require({name:env.get(name) for name in startup.NODE_SETTINGS}==node_settings
            and {name:env.get(name) for name in pic_settings}==pic_settings and env.get('LD_LIBRARY_PATH') is None,
            'Isolated IC host environment changed')
    verify_host_environment()
    invocation_environment={name:env.get(name) for name in startup.ENV_SETTINGS}
    version_command=[str(launcher),'--version']
    with(out/'pic-version.stdout').open('w') as stdout,(out/'pic-version.stderr').open('w') as stderr:
        preflight=subprocess.run(version_command,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=30)
    verify_runtime();verify_host_environment()
    kani.require(preflight.returncode==0 and (out/'pic-version.stdout').read_text()=='pocket-ic-server 16.1.0\n'
        and not (out/'pic-version.stderr').read_text(),'Pinned PocketIC isolated launcher preflight failed')
    smoke_command=[str(NODE),str(startup.PROOFS/'smoke.mjs'),str(ROOT),str(launcher),str(out/'server-smoke'),str(Path(pic_settings['RRT_PIC_STATE_DIR'])/'smoke')]
    with(out/'server-smoke.stdout').open('w') as stdout,(out/'server-smoke.stderr').open('w') as stderr:
        smoke=subprocess.run(smoke_command,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=300)
    verify_runtime();verify_host_environment()
    shutil.copyfile(server_stderr,out/'smoke-server.stderr')
    kani.require(smoke.returncode==0,'Owned PocketIC create/tearDown preflight failed')
    smoke_result=json.loads((out/'server-smoke/diagnostic.json').read_text())
    kani.require(smoke_result['created'] is True and smoke_result['deleted'] is True and smoke_result['error'] is None,
        'Owned PocketIC preflight did not create and tear down its instance')
    artifacts=out/'artifacts';artifacts.mkdir();exits=[]
    for name,features in [('v1',None),('v2','v2'),('fail-migration','fail-migration')]:
        cmd=[sys.executable,str(ROOT/'cdk-rsx/ver1/tools/build-app.py'),'--manifest-path',str(ROOT/'tests/Cargo.toml'),'--package','engine-composition-probe-canister','--out-dir',str(artifacts),'--name',name,'--wasm-target','wasm64-unknown-unknown','--offline','--locked']
        if features:cmd+=['--features',features]
        print('MIGRATION_IC_BUILD',name,flush=True)
        with(out/('ic-build-'+name+'.stdout')).open('w') as stdout,(out/('ic-build-'+name+'.stderr')).open('w') as stderr:
            built=subprocess.run(cmd,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=600)
        unchanged();kani.require(built.returncode==0,'Canonical IC build boundary: '+str(out/('ic-build-'+name+'.stderr')))
        exits.append({'name':name,'child_exit':built.returncode,'command':cmd})
    result=ROOT/'tests/tmp'/('migration-commit-'+uuid.uuid4().hex[:8]);result.parent.mkdir(exist_ok=True)
    node=NODE;node_sha=native_witness.executable_hash(node)
    helper=ROOT/'cdk-rsx/ver1/tools/wire_runtime.py';helper_sha=kani.sha(helper)
    tool=artifacts/'v1.wasm-tool';tool_sha=native_witness.executable_hash(tool)
    generated_host=ROOT/'tests/pocketic/.generated'
    generation=[sys.executable,str(helper),'--wasm-tool',str(tool),'--out-dir',str(generated_host),'--node',str(node)]
    with(out/'host-runtime.stdout').open('w') as stdout,(out/'host-runtime.stderr').open('w') as stderr:
        prepared=subprocess.run(generation,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=30)
    unchanged();kani.require(prepared.returncode==0,'Generic IC host runtime generation failed')
    producer=json.loads((out/'host-runtime.stdout').read_text())
    kani.require(producer['node']['path']==str(node) and producer['node']['sha256']==node_sha
        and producer['outputs']==[str(generated_host/'wire-runtime.mjs'),str(generated_host/'wire-codec.mjs')],
        'Generic IC host producer identity changed')
    host_files=startup.host_runtime_snapshot(generated_host)
    def verify_host():
        startup.verify_host_runtime(generated_host,host_files);native_witness.executable_hash(tool,tool_sha)
        native_witness.executable_hash(node,node_sha);kani.require(kani.sha(helper)==helper_sha,'IC host generator source changed')
    verify_host();verify_runtime();verify_host_environment()
    cmd=[str(node),str(ROOT/'tests/pocketic/engine-composition-migration.mjs'),'--source-root='+str(ROOT),'--output='+str(result),'--pocket-ic='+str(launcher)]
    for name in ('v1','v2','fail-migration'):cmd+=['--'+name+'='+str(artifacts/name)]
    print('MIGRATION_POCKETIC',result,flush=True)
    with(out/'ic.stdout').open('w') as stdout,(out/'ic.stderr').open('w') as stderr:
        ran=subprocess.run(cmd,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=300)
    unchanged();verify_host();verify_runtime();verify_host_environment();startup.minima_targets.verify_dependencies(ROOT/'tests/pocketic/node_modules',dependencies,dep_sha)
    native_witness.executable_hash(node,node_sha)
    kani.require(ran.returncode==0,'Matching-target root lifecycle failed: '+str(out/'ic.stderr'))
    record=json.loads((result/'result.json').read_text());validate_ic_result(record)
    kani.require(record['runner_sha256']==kani.sha(ROOT/'tests/pocketic/engine-composition-migration.mjs') and record['server']=={'path':str(launcher),'sha256':launcher_sha},'Matching-target runner/server identity changed')
    return {'builds':exits,'run_exit':ran.returncode,'command':cmd,'output':str(result),'result_sha256':kani.sha(result/'result.json'),'node':{'path':str(node),'sha256':node_sha},'nodeSettings':node_settings,'nodeModules':{'path':str(dependencies),'sha256':dep_sha},'pocketIc':{'path':str(binary),'sha256':kani.sha(binary)},'environmentSources':environment_sources,'invocationEnvironment':invocation_environment,'canonicalRustupHome':str(ROOT/'cdk-rsx/ver1/.rustup'),
        'wireRuntime':{'generator':{'path':str(helper),'sha256':helper_sha},'tool':{'path':str(tool),'sha256':tool_sha},'node':producer['node'],'directory':str(generated_host),'files':host_files,'command':generation,'child_exit':prepared.returncode},
        'runtime':{'packet':str(packet),'files':runtime_files,'selection':runtime_record,'launcher':{'path':str(launcher),'body':launcher_body,'sha256':launcher_sha},'serverStderr':{'path':str(server_stderr),'sha256':kani.sha(server_stderr)},'shell':str(shell),'preflight':{'command':version_command,'child_exit':preflight.returncode},'serverSmoke':{'command':smoke_command,'child_exit':smoke.returncode,'result':smoke_result}},'pocketIcSettings':pic_settings,
        'stateOwnership':json.loads((out/'pocketic-state.json').read_text())}

def run(action,pocket_ic):
    run_receipt.checkout(ROOT);out=kani.TEMP/('migration-commit-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+uuid.uuid4().hex[:8]);out.mkdir();(out/'temp').mkdir()
    paths=sources();before=startup.snapshot(paths);identity=run_receipt.checkout(ROOT)
    def unchanged():
        kani.require(startup.snapshot(paths)==before,'Migration source changed during qualification')
        kani.require(run_receipt.checkout(ROOT)==identity,'Migration checkout changed during qualification')
    unchanged.sources=before
    fragments=source_fragments();validate_guards(fragments)
    generated,verify,native_record=native(out,unchanged)
    result={'checkout':identity,'sources':before,'source_guards':{name:digest(value) for name,value in fragments.items()},'native':native_record}
    if action in ('all','formal'):result['formal']={suite:formal(out/('kani-'+suite),generated,verify,suite) for suite in ('positive','semantic','body')}
    if action in ('all','ic'):
        kani.require(pocket_ic is not None,'Explicit existing --pocket-ic required')
        result['ic']=ic(out,verify,pocket_ic)
    verify()
    result['artifacts']={str(p.relative_to(out)):kani.sha(p) for p in out.rglob('*') if p.is_file() and not p.is_relative_to(out/'target') and 'kani-target' not in p.parts}
    (out/'qualification.json').write_text(json.dumps(result,indent=2)+'\n')
    print('MIGRATION_QUALIFIED',action,out,'record_sha256='+kani.sha(out/'qualification.json'),flush=True)
if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('native','formal','ic','all'),default='all',nargs='?');parser.add_argument('--pocket-ic',type=Path);args=parser.parse_args()
    try:
        with(kani.TEMP/'.migration-commit.lock').open('w') as lock:
            fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB);run(args.action,args.pocket_ic)
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as error:
        print('Migration refused:',error,file=sys.stderr);sys.exit(1)
