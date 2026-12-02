#!/usr/bin/env python3
"""Actual macro emission, canonical startup bytecode and scoped executions."""
import native_sdk
from pathlib import Path
import argparse,datetime,fcntl,json,os,shlex,shutil,subprocess,sys,tempfile,tomllib,uuid
import kani,native_witness,run_receipt,stable_authority
import minima_targets

ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/startup-admission'
MANIFEST=Path(__file__).with_suffix('.toml')
HARNESS='actual_generated_admission_replaces_the_gate'
NEGATIVE='negative_generated_admission_accepts_unknown_digest'
NODE_SETTINGS=('NODE_OPTIONS','NODE_PATH','NODE_COMPILE_CACHE','NODE_V8_COVERAGE')
ENV_SETTINGS=('CARGO_BUILD_JOBS','CARGO_HOME','CARGO_TARGET_DIR','TMPDIR','RUSTUP_AUTO_INSTALL','RUSTUP_HOME','RUSTC','RUSTFLAGS','CARGO_BUILD_FINGERPRINT','CARGO_UNSTABLE_CHECKSUM_FRESHNESS','LD_LIBRARY_PATH')
WRAPPER_CASES=(('install',124,False),('install-reject',1,True),('current',134,False),('reject',1,True),('restore-failure',13,True),('bad-bootstrap',0,True),('bad-clean',0,True))
IC_CHECKS=(
    'private root descriptor carries constructor limits; valid oversized integer tuple rejects before decoding',
    'generated defaults admit populated exact-artifact KEEP',
    'changed custom policy and undeclared source reject before app restoration; old values remain live',
    'callback error after converted app save restores old root layout and child mutation',
    'declared owner conversion publishes V2 catalog; downgrade rejects at admission and V2 KEEP remains writable',
)
IC_REFUSALS=('constructor byte budget','bad-policy','undeclared-source','late callback error','published target rejects downgrade')
HOST_FILES=frozenset(('wire-runtime.mts','wire-codec.mts','wire-runtime.mjs','wire-codec.mjs'))

def clear_node_options(env):
    for name in NODE_SETTINGS:env.pop(name,None)
    return {name:env.get(name) for name in NODE_SETTINGS}

def isolate_pic_state(env,out):
    # PocketIC uses Unix sockets beneath TMPDIR; deep worktree paths exceed
    # SUN_LEN. mkdtemp creates one private, fresh short parent owned by this run.
    state=Path(tempfile.mkdtemp(prefix='rsx-pic-',dir='/tmp'))
    (out/'pocketic-state.json').write_text(json.dumps({'path':str(state),'uid':state.stat().st_uid,
        'mode':oct(state.stat().st_mode & 0o777),'created_by':'tempfile.mkdtemp','cleanup':'retain until owned-process audit'},indent=2)+'\n')
    env.pop('RRT_PIC_SERVER_URL',None);env['RRT_PIC_STATE_DIR']=str(state)
    return {'RRT_PIC_SERVER_URL':None,'RRT_PIC_STATE_DIR':str(state)}

def validate_wrapper_result(record):
    expected=[{'width':width,'name':name,'trace':trace,'trapped':trapped} for width in (32,64) for name,trace,trapped in WRAPPER_CASES]
    kani.require(type(record) is dict and set(record)=={'cases'} and record['cases']==expected,'Emitted wrapper exact execution inventory changed')
    kani.require(all(type(case['width']) is int and type(case['trace']) is int and type(case['trapped']) is bool for case in record['cases']),'Emitted wrapper outcome types changed')

def validate_ic_result(record):
    kani.require(type(record) is dict and set(record)=={'status','checks','failures','server','ownedInstance','artifacts','runner_sha256'}
        and record['status']=='PASS' and record['checks']==list(IC_CHECKS),'Matching-target exact check inventory changed')
    failures=record['failures']
    kani.require(type(failures) is list and len(failures)==len(IC_REFUSALS)
        and all(type(f) is dict and set(f)=={'name','message'} and f['name']==name and type(f['message']) is str and f['message'] for f,name in zip(failures,IC_REFUSALS)),
        'Matching-target exact refusal inventory changed')

def host_runtime_snapshot(directory):
    kani.require(directory.is_dir() and not directory.is_symlink() and {p.name for p in directory.iterdir()}==HOST_FILES
        and all(run_receipt.regular(directory/name) for name in HOST_FILES),'Generated IC host file inventory changed')
    return {name:kani.sha(directory/name) for name in sorted(HOST_FILES)}

def verify_host_runtime(directory,expected):
    kani.require(host_runtime_snapshot(directory)==expected,'Generated IC host bytes changed')

def prepare_host_runtime(out, env, unchanged, node, tool):
    directory = out / 'wire-runtime'
    directory.mkdir()
    runtime = str(directory / 'wire-runtime.mjs')
    node_sha = native_witness.executable_hash(node)
    tool_sha = native_witness.executable_hash(tool)
    command = [str(tool), 'wire-runtime-js', str(directory), '--node', str(node)]
    with (out / 'host-runtime.stdout').open('w') as stdout, (out / 'host-runtime.stderr').open('w') as stderr:
        prepared = subprocess.run(command, cwd=ROOT, env=env, stdout=stdout, stderr=stderr, timeout=30)
    unchanged()
    kani.require(prepared.returncode == 0, 'Generic IC host runtime generation failed')
    producer = json.loads((out / 'host-runtime.stdout').read_text())
    kani.require(producer['node']['path'] == str(node) and producer['node']['sha256'] == node_sha
                 and producer['outputs'] == [runtime, str(directory / 'wire-codec.mjs')],
                 'Generic IC host producer identity changed')
    files = host_runtime_snapshot(directory)
    env['CDK_RSX_WIRE_RUNTIME'] = runtime

    def verify():
        kani.require(env.get('CDK_RSX_WIRE_RUNTIME') == runtime, 'Generated IC host runtime selection changed')
        verify_host_runtime(directory, files)
        native_witness.executable_hash(tool, tool_sha)
        native_witness.executable_hash(node, node_sha)

    verify()
    return {'tool': {'path': str(tool), 'sha256': tool_sha}, 'node': producer['node'],
            'directory': str(directory), 'files': files, 'command': command, 'child_exit': prepared.returncode}, verify

def verify_runtime_files(files):
    kani.require(all(run_receipt.regular(Path(p)) and kani.sha(Path(p))==h for p,h in files.items()),'PocketIC runtime files changed')

def output_dir(label):
    p=kani.TEMP/('startup-admission-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8])
    p.mkdir();(p/'temp').mkdir();return p

def sources():
    paths=[p for p in PROOFS.rglob('*') if p.is_file()]
    paths += [p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.patch','.nix')]
    paths += [ROOT/'tools/env.sh']
    paths += [ROOT/'tests/Cargo.toml',ROOT/'tests/Cargo.lock']
    paths += [p for p in (ROOT/'tests/canisters/root-authoring-probe').rglob('*') if p.is_file()]
    paths += [p for p in (ROOT/'tests/pocketic').iterdir() if p.is_file() and p.suffix in ('.mjs','.json')]
    names=subprocess.check_output(['git','-C',str(ROOT/'cdk-rsx'),'ls-files','.'],text=True).splitlines()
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
    env,environment_sources=native_sdk.native_environment(out,Path(compiler['path']))
    project=native_stage(out)
    staged={'project/'+p.name:kani.sha(p) for p in project.iterdir() if p.is_file()}
    invocation_environment={name:env.get(name) for name in ENV_SETTINGS}
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':staged,'compiler':compiler,'cargo':{'path':str(cargo),'sha256':cargo_sha},'environmentSources':environment_sources,'invocationEnvironment':invocation_environment,'scope':'native actual SDK root generator and generated lifecycle; fresh Store callback, not retained reopen/conversion or a Wasm/IC theorem'})
    meta=subprocess.run([str(cargo),'metadata','--manifest-path',str(project/'Cargo.toml'),'--locked','--offline','--format-version','1'],cwd=project,env=env,text=True,capture_output=True,timeout=120)
    (out/'metadata.json').write_text(meta.stdout);(out/'metadata.stderr').write_text(meta.stderr)
    kani.require(meta.returncode==0,'Startup native metadata boundary: '+meta.stderr)
    graph=json.loads(meta.stdout);deps=native_sdk.dependency_snapshot(graph,project)
    (out/'dependencies.json').write_text(json.dumps(deps,indent=2)+'\n')
    sealed={p.name:kani.sha(p) for p in (out/'metadata.json',out/'metadata.stderr',out/'dependencies.json')}
    def unchanged():
        receipt.verify();kani.require(snapshot(paths)==before,'Startup source changed')
        kani.require(native_witness.compiler_identity()==compiler,'Startup compiler changed')
        native_witness.executable_hash(cargo,cargo_sha)
        kani.require(native_sdk.dependency_snapshot(graph,project)==deps,'Startup dependency source changed')
        kani.require(all(run_receipt.regular(Path(p)) and kani.sha(Path(p))==h for p,h in environment_sources.items()),'Startup environment changed')
        kani.require({name:env.get(name) for name in ENV_SETTINGS}==invocation_environment,'Startup invocation environment changed')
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
    sealed['native.json']=kani.sha(out/'native.json')
    return generated,unchanged

def kani_source(generated,suite):
    context='''struct Catalog;
impl Catalog { fn digest(&self, _: &[[u8;32]]) -> [u8;32] { [0x22;32] } }
const __CDK_RSX_SOURCE_CATALOG_0:Catalog=Catalog;
const __CDK_RSX_POLICIES:&[[u8;32]]=&[];
fn __cdk_rsx_catalog_digest()->[u8;32] { [0x11;32] }
'''
    emitted=(generated/'admission.rs').read_text()
    if suite=='body':
        anchor='__CDK_RSX_ADMITTED . set (accepted)'
        kani.require(emitted.count(anchor)==1,'Generated gate body-control anchor changed')
        emitted=emitted.replace(anchor,'__CDK_RSX_ADMITTED . set (true)')
    return context+emitted+'\ninclude!('+json.dumps(str(PROOFS/'kani/admission.rs'))+');\nfn main(){}\n'

def kani_run(out,generated,unchanged,suite,frontend_only=False):
    out.mkdir();(out/'main.rs').write_text(kani_source(generated,suite))
    key='startup-admission-'+('semantic' if suite=='semantic' else 'decision' if suite=='positive' else 'body')
    harness=NEGATIVE if suite=='semantic' else HARNESS
    kani.EXPECTED_HARNESSES[key]={harness}
    marker='NEGATIVE_GENERATED_UNKNOWN_DIGEST_ACCEPTED' if suite=='semantic' else 'GENERATED_ADMISSION_GATE_EQUALS_DECISION'
    if suite!='positive':kani.NEGATIVE_CONTROLS[key]=marker
    manifest=tomllib.loads(MANIFEST.read_text())
    required=kani.kani_obligations.required(key,{harness},manifest=manifest)
    tools=kani.kani_install.capture(kani.TEMP)
    env=kani.environment();env['CARGO_HOME']=str(kani.TEMP/'startup-kani-cargo-home');env['RUSTFLAGS']='--edition=2024 -A dead_code'
    cmd=[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'kani-target','-Z','unstable-options','--exact','--harness',harness,'--harness-timeout','90s','--export-json',out/'result.json']
    emitted_sha=kani.sha(generated/'admission.rs');main_sha=kani.sha(out/'main.rs')
    print('STARTUP_KANI',suite,out,flush=True)
    with(out/'kani.log').open('w') as log:r=subprocess.run(list(map(str,cmd)),cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    unchanged();kani.kani_install.verify(tools,kani.TEMP)
    kani.require(kani.sha(out/'main.rs')==main_sha and kani.sha(generated/'admission.rs')==emitted_sha,'Generated admission input changed')
    kani.validate_diagnostics((out/'kani.log').read_text())
    report=json.loads((out/'result.json').read_text());summary=kani.validate_report(report,key,r.returncode,manifest=manifest)
    if suite!='positive':
        designated=[o for group in required.values() for o in group if o.category=='assertion' and o.description==kani.kani_obligations.normalized(json.dumps(marker))]
        failures=[c for result in report['verification_results']['results'] for c in result['checks'] if c['status']=='Failure']
        kani.require(len(designated)==len(failures)==1 and kani.kani_obligations.check_identity(failures[0])==designated[0],'Generated decision negative failed away from designated obligation')
    result={'child_exit':r.returncode,'toolIdentity':tools,'command':list(map(str,cmd)),'main_sha256':main_sha,'generated_sha256':emitted_sha,'summary':summary,'frontend_only':frontend_only,'scope':'actual emitted admission/TLS with explicit fixed catalog-value context; no generic catalog hash or complete lifecycle theorem'}
    (out/'qualification.json').write_text(json.dumps(result,indent=2)+'\n')
    print('STARTUP_KANI_PASS',suite,json.dumps(summary),out,flush=True);return result

def wrappers(out,generated,unchanged):
    node=Path(shutil.which('node')).resolve();node_sha=native_witness.executable_hash(node)
    env=native_witness.environment(Path(native_witness.compiler_identity()['path']))
    node_settings=clear_node_options(env)
    host=PROOFS/'wrappers.mjs';results=[]
    for kind,width in [('positive',None),('guard',32),('reorder',32),('guard',64),('reorder',64)]:
        label='wrapper-'+kind+('' if width is None else str(width));cmd=[str(node),str(host),str(generated),kind]+([] if width is None else [str(width)])
        with(out/(label+'.stdout')).open('w') as stdout,(out/(label+'.stderr')).open('w') as stderr:
            ran=subprocess.run(cmd,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=30)
        unchanged();native_witness.executable_hash(node,node_sha)
        stdout=(out/(label+'.stdout')).read_text();stderr=(out/(label+'.stderr')).read_text()
        if kind=='positive':
            kani.require(ran.returncode==0 and stdout=='STARTUP_WRAPPERS_OK\n' and not stderr,'Actual emitted wrapper execution failed: '+stderr)
            validate_wrapper_result(json.loads((generated/'wrapper-execution.json').read_text()))
        else:
            marker='NEGATIVE_EMITTED_ACCEPTANCE_GUARD' if kind=='guard' else 'NEGATIVE_EMITTED_RESTORE_BEFORE_ADMISSION'
            kani.require(ran.returncode==1 and not stdout and stderr.count(marker)==1 and stderr.count('AssertionError')==1,'Emitted body control failed away from designated semantic assertion')
        results.append({'mode':kind,'width':width,'child_exit':ran.returncode,'command':cmd})
    return {'node':{'path':str(node),'sha256':node_sha},'nodeSettings':node_settings,'runs':results}

def ic(out,unchanged,pocket_ic):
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
        verify_runtime_files(runtime_files);native_witness.executable_hash(binary,runtime_record['binary']['sha256'])
        native_witness.executable_hash(launcher,launcher_sha)
        kani.require(launcher.read_text()==launcher_body,'PocketIC child-only launcher changed')
    verify_runtime()
    dependencies=(ROOT/'tests/pocketic/node_modules').resolve(strict=True);dep_sha=minima_targets.tree_hash(dependencies)
    compiler=Path(native_witness.compiler_identity()['path']);env,environment_sources=native_sdk.native_environment(out,compiler)
    node_settings=clear_node_options(env)
    pic_settings=isolate_pic_state(env,out)
    def verify_host_environment():
        kani.require({name:env.get(name) for name in NODE_SETTINGS}==node_settings
            and {name:env.get(name) for name in pic_settings}==pic_settings and env.get('LD_LIBRARY_PATH') is None,
            'Isolated IC host environment changed')
    verify_host_environment()
    invocation_environment={name:env.get(name) for name in ENV_SETTINGS}
    version_command=[str(launcher),'--version']
    with(out/'pic-version.stdout').open('w') as stdout,(out/'pic-version.stderr').open('w') as stderr:
        preflight=subprocess.run(version_command,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=30)
    verify_runtime();verify_host_environment()
    kani.require(preflight.returncode==0 and (out/'pic-version.stdout').read_text()=='pocket-ic-server 16.1.0\n'
        and not (out/'pic-version.stderr').read_text(),'Pinned PocketIC isolated launcher preflight failed')
    smoke_command=[str(Path(shutil.which('node')).resolve()),str(PROOFS/'smoke.mjs'),str(ROOT),str(launcher),str(out/'server-smoke'),str(Path(pic_settings['RRT_PIC_STATE_DIR'])/'smoke')]
    with(out/'server-smoke.stdout').open('w') as stdout,(out/'server-smoke.stderr').open('w') as stderr:
        smoke=subprocess.run(smoke_command,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=300)
    verify_runtime();verify_host_environment()
    shutil.copyfile(server_stderr,out/'smoke-server.stderr')
    kani.require(smoke.returncode==0,'Owned PocketIC create/tearDown preflight failed')
    smoke_result=json.loads((out/'server-smoke/diagnostic.json').read_text())
    kani.require(smoke_result['created'] is True and smoke_result['deleted'] is True and smoke_result['error'] is None,
        'Owned PocketIC preflight did not create and tear down its instance')
    artifacts=out/'artifacts';artifacts.mkdir();exits=[]
    for name,features in [('v1',None),('v2','v2'),('bad-policy','bad-policy'),('undeclared-source','undeclared-source'),('trap-after-save','trap-after-save')]:
        cmd=[sys.executable,str(ROOT/'cdk-rsx/tools/build-app.py'),'--manifest-path',str(ROOT/'tests/Cargo.toml'),'--package','root-authoring-probe-canister','--out-dir',str(artifacts),'--name',name,'--wasm-target','wasm64-unknown-unknown','--offline','--locked']
        if features:cmd+=['--features',features]
        print('STARTUP_IC_BUILD',name,flush=True)
        with(out/('ic-build-'+name+'.stdout')).open('w') as stdout,(out/('ic-build-'+name+'.stderr')).open('w') as stderr:
            built=subprocess.run(cmd,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=600)
        unchanged();kani.require(built.returncode==0,'Canonical IC build boundary: '+str(out/('ic-build-'+name+'.stderr')))
        exits.append({'name':name,'child_exit':built.returncode,'command':cmd})
    result=ROOT/'tests/tmp'/('startup-admission-'+uuid.uuid4().hex[:8]);result.parent.mkdir(exist_ok=True)
    node=Path(shutil.which('node')).resolve()
    wire_runtime,verify_host=prepare_host_runtime(out,env,unchanged,node,artifacts/'v1.wasm-tool')
    invocation_environment['CDK_RSX_WIRE_RUNTIME']=env['CDK_RSX_WIRE_RUNTIME']
    verify_runtime();verify_host_environment()
    cmd=[str(node),str(ROOT/'tests/pocketic/root-authoring-lifecycle.mjs'),'--source-root='+str(ROOT),'--output='+str(result),'--pocket-ic='+str(launcher)]
    for name in ('v1','v2','bad-policy','undeclared-source','trap-after-save'):cmd+=['--'+name+'='+str(artifacts/name)]
    print('STARTUP_POCKETIC',result,flush=True)
    with(out/'ic.stdout').open('w') as stdout,(out/'ic.stderr').open('w') as stderr:
        ran=subprocess.run(cmd,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=300)
    unchanged();verify_host();verify_runtime();verify_host_environment();minima_targets.verify_dependencies(ROOT/'tests/pocketic/node_modules',dependencies,dep_sha)
    kani.require(ran.returncode==0,'Matching-target root lifecycle failed: '+str(out/'ic.stderr'))
    record=json.loads((result/'result.json').read_text());validate_ic_result(record)
    kani.require(record['runner_sha256']==kani.sha(ROOT/'tests/pocketic/root-authoring-lifecycle.mjs') and record['server']=={'path':str(launcher),'sha256':launcher_sha},'Matching-target runner/server identity changed')
    return {'builds':exits,'run_exit':ran.returncode,'command':cmd,'output':str(result),'result_sha256':kani.sha(result/'result.json'),'node':{'path':str(node),'sha256':wire_runtime['node']['sha256']},'nodeSettings':node_settings,'nodeModules':{'path':str(dependencies),'sha256':dep_sha},'pocketIc':{'path':str(binary),'sha256':kani.sha(binary)},'environmentSources':environment_sources,'invocationEnvironment':invocation_environment,'canonicalRustupHome':str(ROOT/'cdk-rsx/.rustup'),
        'wireRuntime':wire_runtime,
        'runtime':{'packet':str(packet),'files':runtime_files,'selection':runtime_record,'launcher':{'path':str(launcher),'body':launcher_body,'sha256':launcher_sha},'serverStderr':{'path':str(server_stderr),'sha256':kani.sha(server_stderr)},'shell':str(shell),'preflight':{'command':version_command,'child_exit':preflight.returncode},'serverSmoke':{'command':smoke_command,'child_exit':smoke.returncode,'result':smoke_result}},'pocketIcSettings':pic_settings,
        'stateOwnership':json.loads((out/'pocketic-state.json').read_text())}

def run(action,pocket_ic=None):
    run_receipt.checkout(ROOT);out=output_dir(action);paths=sources();before=snapshot(paths)
    generated,unchanged=native_build(out,before,paths)
    result={'factory':kani.git(ROOT,'rev-parse','HEAD'),'sdk':kani.git(ROOT/'cdk-rsx','rev-parse','HEAD'),'sources':before,'native_record_sha256':kani.sha(out/'native.json')}
    if action in ('frontend','all'):
        result['kani']={suite:kani_run(out/('kani-'+suite),generated,unchanged,suite,action=='frontend') for suite in (('positive',) if action=='frontend' else ('positive','semantic','body'))}
    if action in ('all','wrappers'):result['wrappers']=wrappers(out,generated,unchanged)
    if action in ('all','ic'):
        kani.require(pocket_ic is not None,'Explicit existing --pocket-ic is required')
        result['ic']=ic(out,unchanged,pocket_ic)
    unchanged()
    result['artifacts']={str(p.relative_to(out)):kani.sha(p) for p in out.rglob('*') if p.is_file() and not p.is_relative_to(out/'target') and 'kani-target' not in p.parts}
    (out/'qualification.json').write_text(json.dumps(result,indent=2)+'\n')
    print('STARTUP_QUALIFIED',action,out,'record_sha256='+kani.sha(out/'qualification.json'),flush=True)

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('frontend','native','wrappers','ic','all'),default='all',nargs='?');parser.add_argument('--pocket-ic',type=Path);args=parser.parse_args()
    try:
        with(kani.TEMP/'.startup-admission.lock').open('w') as lock:
            fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB);run(args.action,args.pocket_ic)
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as e:
        print('Startup refused:',e,file=sys.stderr);sys.exit(1)
