#!/usr/bin/env python3
"""Actual Store decoded-record cache over one explicit lawful byte owner."""
from pathlib import Path
import argparse
import fcntl
import hashlib
import json
import subprocess
import sys
import tomllib
import uuid
import os
import checkpoint_seal
import native_witness
import stable_authority
import hashlib
import kani
import run_receipt
import store_records as lower
from provider_resource import complete_item
ROOT = kani.ROOT
SDK = lower.SDK
STORE = lower.STORE
PROOFS = ROOT / 'verification/proofs/store-dirty'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES={'guard':('positive.rs','actual_public_write_guard_decodes_miss_and_holds_native_loan'),'flush':('positive.rs','actual_guarded_edit_joins_dirty_flush_and_clean_retry'),'failure':('positive.rs','actual_miss_error_releases_native_loan_and_allows_retry'),'decode-negative':('negative.rs','negative_public_miss_never_decodes'),'dirty-negative':('negative.rs','negative_natural_write_drop_discards_dirty_edit')}
NEGATIVES={'decode-negative':'NEGATIVE_CONTROL_STORE_DIRTY_MISS_DECODE','dirty-negative':'NEGATIVE_CONTROL_STORE_DIRTY_DROP_DISCARD'}
SCOPE=('native64 actual Hylix public Write guard and ModuleRef native loan bodies, actual complete get miss/cache hit '
    'with provider callback entry replaced by supplied initialized exclusive Storage borrow; one genuine typed retained-directory '
    'Record cell, actual Context/Active retained through observations, original typed owner pointer, concrete inert-Drop two-byte '
    'Codec/Row with one supplied nested block and exterior neighbor; Global allocator with numeric range observer; '
    'no full provider TLS, Context natural Drop/finish, Arena/Nyxus containment, ABI/Wasm/IC theorem')
SCOPES={'flush':'Actual true miss/public Write edit/native guard Drop followed by exact Buffered.flush body with caller Storage entry and repeated clean flush; no finish loop/provider TLS; unwind4, observer7, memcmp36.', 'guard':'Actual new decoder/get/publication/dirty Write guard chain, mutation and direct native/cached borrow observation, natural guard Drop; unwind4, observer7, checked32-byte memcmp36.'}

SCOPES['failure']='Actual failed get-miss after public native guard acquisition, native/DataMut loan release, empty-cache refusal and successful same-frame retry; unwind4, observer7, memcmp36.'
SCOPES['decode-negative']=SCOPES['guard']+' Exact false no-decode claim over the byte-identical positive helper.'
SCOPES['dirty-negative']=SCOPES['guard']+' Exact false dirty-discard claim over the byte-identical positive helper.'


def scope_for(suite):
    return SCOPE + SCOPES[suite]



def context():
    source,fragments=lower.context()
    source=replace_once(source,'alloc::Global as Nyxus,','')
    placeholder='mod cdk_rsx_engine_nyxus { pub fn contains(_: std::ops::Range<usize>) -> bool { panic!("physical containment outside supplied conversion seam") } }'
    source=replace_once(source,placeholder,'include!('+json.dumps(str(ROOT/'verification/proofs/store-children/kani/allocator.rs'))+');')
    original=(STORE/'hylix.rs').read_text()
    added=[complete_item(original,anchor) for anchor in (
        'pub unsafe trait ModuleMemory:', 'pub struct Write<', 'impl<T: HylixValue, RecordValue: HylixValue> Deref for Write<',
        'impl<T: HylixValue, RecordValue: HylixValue> DerefMut for Write<')]
    methods=complete_item(original,'impl FrameRecords {')
    get=complete_item(methods,'fn get<T: HylixValue>')
    get_in=replace_once(get,'fn get<T: HylixValue>(&self, block: Block)','fn selected_get_in<T: HylixValue>(&self, block: Block, storage:&dyn Storage)')
    get_in=replace_once(get_in,'with_storage_read(|storage| load(storage, block))','load(storage, block)')
    added += ['impl FrameRecords {\n'+get_in+'\n}']
    for name in ('write',):
        selected=complete_item(original,'pub fn '+name+"<'a, M:")
        signature=selected[:selected.index('{')]
        selected=replace_once(selected,'pub fn '+name+'<','pub fn selected_'+name+'_in<')
        selected=replace_once(selected,'    key: &MemoryKey<M>,\n','    key: &MemoryKey<M>,\n    storage: &dyn Storage,\n')
        selected=replace_once(selected,'.get::<M::HylixData>(record.block)?','.selected_get_in::<M::HylixData>(record.block,storage)?')
        added.append(selected);fragments.append(complete_item(original,'pub fn '+name+"<'a, M:"))
    fragments += [get,*added]
    scope_module=complete_item(source,'mod scope {')
    source=replace_once(source,scope_module,scope_module[:-1]+'\ninclude!('+json.dumps(str(PROOFS/'kani/scope.rs'))+');\n}')
    module=complete_item(source,'mod hylix {')
    source=replace_once(source,module,module[:-1]+'\n'+'\n'.join(added)+'\ninclude!('+json.dumps(str(PROOFS/'kani/observations.rs'))+');\n}')
    return source,fragments


def sources(native=False):
    paths=list(dict.fromkeys([Path(__file__),MANIFEST,ROOT/'verification/proofs/store-children/kani/allocator.rs',*lower.sources(), SDK/'cdk-rsx-engine-hylix/src/codec.rs',
        *sorted(path for path in PROOFS.rglob('*') if path.is_file())]))

    if native:
        paths += [ROOT/'tools/env.sh',ROOT/'cdk-rsx/ver1/tools/env.sh',ROOT/'cdk-rsx/ver1/.cargo/config.toml']
        paths += [ROOT/'cdk-rsx'/name for name in kani.git(ROOT/'cdk-rsx','ls-files','ver1').splitlines() if name.endswith(('.rs','.toml','.lock'))]
    return list(dict.fromkeys(paths))


def staged(suite):
    source, fragments = context()
    tail = '\n#[cfg(kani)] mod proofs {use super::*; use cdk_rsx_engine_hylix::{Error as EngineError,Result as EngineResult};\n'
    for file in ('storage.rs','support.rs',SUITES[suite][0]):
        tail += 'include!(' + json.dumps(str(PROOFS/'kani'/file)) + ');\n'
    tail += '}\n'
    old = complete_item(source, 'mod hylix {')
    new = old[:-1] + tail + '}\n'
    source = replace_once(source, old, new)
    source += '\nfn main() {}\n'
    return {'main.rs': source.encode()}, fragments


def body_files():
    files,_=staged('guard')
    files['main.rs']=replace_once(files['main.rs'].decode(),'    entry.dirty.set(true);','    entry.dirty.set(false);').encode()
    return files


def expected_command(output, suite):
    return list(map(str, [kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target',
        '-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json',
        '--harness','hylix::proofs::'+SUITES[suite][1], '--cbmc-args','--unwindset',','.join(('memcmp.0:36','_RNvCs92CoSSnyEbs_4main16observe_allocate.0:7','_RNvCs92CoSSnyEbs_4main18observe_deallocate.0:7','_RNvNtCs92CoSSnyEbs_4main20cdk_rsx_engine_nyxus8contains.0:7'))]))


def body_control():
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    output = directory('guard-body')
    files = body_files()
    for name, contents in files.items(): (output/name).write_bytes(contents)
    files = {name:kani.sha(output/name) for name in files}
    require(run_receipt.checkout(ROOT)==checkout,'checkout changed before body admission')
    receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':files,'control':'resealed actual guard dirty publication'})
    try:
        verify_stage(output,'guard')
    except RuntimeError as error:
        require(str(error)=='Store dirty: exact selected source changed','unrelated body rejection')
        receipt.verify()
        require(snapshot(paths)==before,'body input changed')
        digest=seal(output,{'kind':'body','suite':'guard','status':'EXPECTED_SOURCE_REJECTION'})
        print('STORE_DIRTY_BODY_REJECTION',output,digest,flush=True)
        return output,digest
    raise RuntimeError('changed guard publication body admitted')


def require(ok, message):
    kani.require(ok, 'Store dirty: ' + message)

def register():
    for suite, (_, name) in SUITES.items():
        kani.EXPECTED_HARNESSES['store-dirty-' + suite] = {'hylix::proofs::' + name}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['store-dirty-' + suite] = marker

def replace_once(source, old, new):
    require(source.count(old) == 1, 'source anchor changed: ' + old)
    return source.replace(old, new)

def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}

def stage(output, suite):
    files, fragments = staged(suite)
    for name, contents in files.items():
        (output / name).write_bytes(contents)
    return {name: kani.sha(output / name) for name in files}, fragments

def verify_stage(output, suite):
    files, _ = staged(suite)
    require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
        for name, contents in files.items()), 'exact selected source changed')

def validate_report(report, suite, code, manifest):
    key = 'store-dirty-' + suite
    summary = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
        designated = [item for rows in required.values() for item in rows
            if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks']
            if check['status'] == 'Failure']
        require(len(designated) == len(failed) == 1 and
            kani.kani_obligations.check_identity(failed[0]) == designated[0], 'negative failed away from designated assertion')
    return summary

def directory(label):
    output = kani.TEMP / ('store-dirty-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output

def seal(output, record):
    require(not (output / 'completed.json').exists(), 'completion already exists')
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in output.iterdir() if path.is_file()}
    (output / 'completed.json').write_text(json.dumps({**record, 'artifacts': artifacts}, indent=2) + '\n')
    return kani.sha(output / 'completed.json')

def recorded_environment():
    kani.environment()  # Existing installation readiness only; never inherit its ambient environment.
    return {'CARGO_HOME': str(kani.TEMP / 'store-dirty-kani-cargo-home'),
        'RUSTFLAGS': '--edition=2024 -A dead_code --check-cfg=cfg(test)',
        'RUSTUP_HOME': str(kani.TEMP / 'rustup'), 'RUSTUP_TOOLCHAIN': kani.PIN['rust_toolchain'],
        'RUSTUP_AUTO_INSTALL': '0', 'CARGO_BUILD_JOBS': '1', 'CARGO_NET_OFFLINE': 'true',
        'KANI_HOME': str(kani.TEMP / kani.PIN['home_dir']),
        'RUSTC': str(kani.KANI / 'toolchain/bin/rustc'),
        'CARGO': str(kani.KANI / 'toolchain/bin/cargo'),
        'PATH': str(kani.KANI / 'toolchain/bin') + ':/run/current-system/sw/bin:/usr/bin:/bin',
        'PYTHONDONTWRITEBYTECODE': '1', 'LANG': 'C', 'LC_ALL': 'C', 'TZ': 'UTC'}

def run(suite):
    register()
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    manifest = tomllib.loads(MANIFEST.read_text())
    key = 'store-dirty-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed during authentication')
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = recorded_environment()
    command = expected_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments], 'scope': scope_for(suite),
        'suite': suite, 'command': command, 'manifest_sha256': kani.sha(MANIFEST),
        'environment': env})
    print('Store dirty', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'process.json').write_text(json.dumps({'command': command, 'child_exit_code': result.returncode}, indent=2) + '\n')
    receipt.verify()
    require(snapshot(paths) == before, 'input changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)
    require(all(run_receipt.regular(output / name) for name in ('result.json', 'run.log')), 'missing formal output')
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    digest = seal(output, {'kind': 'kani', 'child_exit_code': result.returncode, 'summary': summary,
        'status': kani.result_status(key)})
    print(json.dumps({'suite': suite, 'output': str(output), 'completion_sha256': digest,
        'child_exit_code': result.returncode, 'summary': summary, 'status': kani.result_status(key)}), flush=True)
    return output, digest

def reconsume(output, expected_seal):
    output = Path(output)
    require(run_receipt.regular(output / 'completed.json') and kani.sha(output / 'completed.json') == expected_seal,
        'completion seal changed')
    record = json.loads((output / 'completed.json').read_text())
    expected_artifacts = {'main.rs', 'inputs.json'} if record['kind'] == 'body' else {
        'main.rs', 'inputs.json', 'run.log', 'result.json', 'process.json'}
    require(set(record['artifacts']) == expected_artifacts, 'artifact inventory changed')
    require(all(run_receipt.regular(output / name) and kani.sha(output / name) == value
        for name, value in record['artifacts'].items()), 'sealed artifact changed')
    inputs = json.loads((output / 'inputs.json').read_text())
    require(run_receipt.checkout(ROOT) == {key: inputs[key] for key in ('factory', 'sdk', 'factory_status', 'sdk_status')},
        'checkout changed')
    require(snapshot(sources()) == inputs['sources'], 'source changed')
    run_receipt.verify_staged(output, inputs['staged'])
    if record['kind'] == 'body':
        require(record['suite'] == 'guard' and record['status'] == 'EXPECTED_SOURCE_REJECTION'
            and inputs['control'] == 'resealed actual guard dirty publication', 'body metadata changed')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
            for name, contents in body_files().items()), 'body is not exact designated guard-dirty mutation')
        try:
            verify_stage(output, record['suite'])
        except RuntimeError as error:
            require(str(error) == 'Store dirty: exact selected source changed', 'wrong body rejection')
            return record
        raise RuntimeError('body control was admitted')
    require(record['kind'] == 'kani', 'unknown completion kind')
    register()
    key = 'store-dirty-' + inputs['suite']
    require(record['status'] == kani.result_status(key), 'result scope/status changed')
    _, fragments = staged(inputs['suite'])
    require(inputs['scope'] == scope_for(inputs['suite']) and inputs['manifest_sha256'] == kani.sha(MANIFEST)
        and inputs['sourceFragments'] == [hashlib.sha256(item.encode()).hexdigest() for item in fragments],
        'scope/fragment/manifest binding changed')
    require(inputs['command'] == expected_command(output, inputs['suite']), 'recorded command/profile changed')
    require(inputs['environment'] == recorded_environment(), 'recorded environment/profile changed')
    verify_stage(output, inputs['suite'])
    kani.kani_install.verify(inputs['toolIdentity'], kani.TEMP)
    kani.validate_diagnostics((output / 'run.log').read_text())
    process = json.loads((output / 'process.json').read_text())
    require(process['command'] == inputs['command'] and process['child_exit_code'] == record['child_exit_code'],
        'actual process differs')
    summary = validate_report(json.loads((output / 'result.json').read_text()), inputs['suite'],
        record['child_exit_code'], tomllib.loads(MANIFEST.read_text()))
    require(summary == record['summary'], 'recorded summary differs from original report')
    return summary

def process(output,label,command,environment,cap):
    with (output/(label+'.stdout')).open('wb') as stdout,(output/(label+'.stderr')).open('wb') as stderr:
        child=subprocess.Popen(command,cwd=output,env=dict(environment),stdout=stdout,stderr=stderr,start_new_session=True)
        capped=False
        try:code=child.wait(timeout=cap)
        except subprocess.TimeoutExpired:
            capped=True
            for sig in (signal.SIGTERM,signal.SIGKILL):
                try:os.killpg(child.pid,sig)
                except ProcessLookupError:pass
                if sig==signal.SIGTERM:
                    try:child.wait(timeout=5)
                    except subprocess.TimeoutExpired:pass
            code=child.wait()
    record={'command':command,'cwd':str(output),'environment':dict(environment),'returncode':code,
            'capped':capped,'timeout_seconds':cap}
    (output/(label+'-process.json')).write_text(json.dumps(record,indent=2)+'\n')
    (output/(label+'.log')).write_bytes((output/(label+'.stdout')).read_bytes()+(output/(label+'.stderr')).read_bytes())
    kani.require(not capped,'Store dirty '+label+' exceeded its cap; unqualified output retained')
    return code


def process_record(output,label,command,cap,environment):
    record=json.loads((output/(label+'-process.json')).read_text())
    kani.require(type(record.get('returncode')) is int and record=={'command':command,'returncode':record['returncode'],
        'capped':False,'timeout_seconds':cap,'cwd':str(output),'environment':environment},'Store dirty process command/exit/settings changed')
    return record['returncode']

BASE_ENVIRONMENT={'PATH':'/run/current-system/sw/bin:/usr/bin:/bin','LANG':'C.UTF-8','LC_ALL':'C.UTF-8','TZ':'UTC','RUSTUP_AUTO_INSTALL':'0','GIT_CONFIG_NOSYSTEM':'1','GIT_CONFIG_GLOBAL':'/dev/null'}
NATIVE=PROOFS/'native'
NATIVE_CASES=[0,1,255]
NATIVE_SCOPE='finite native64 complete-SDK public Store/Arena lifecycle; actual write/read alias guards, ordinary callback Err finishes dirty writes, subsequent successful writes/queries and natural native Core/provider teardown; native symbolic test tags, no ABI/IC or arbitrary lifecycle theorem'
def native_staged():
    files={p.name:p.read_bytes() for p in NATIVE.iterdir() if p.is_file()}
    old='../../../../cdk-rsx/';raw=files['Cargo.toml'].decode();require(raw.count(old)==3,'native SDK anchors changed')
    value=raw.replace(old,str(ROOT/'cdk-rsx')+'/');require(value.replace(str(ROOT/'cdk-rsx')+'/',old)==raw,'native relocation changed nonpath bytes');files['Cargo.toml']=value.encode();return files

def native_tools():
    compiler=native_witness.compiler_identity();cargo=(Path(compiler['path']).parent/'cargo').resolve()
    return cargo,{'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}}
def native_commands(output,cargo):return [
    [str(cargo),'metadata','--manifest-path',str(output/'project/Cargo.toml'),'--locked','--offline','--format-version','1'],
    [str(cargo),'build','--manifest-path',str(output/'project/Cargo.toml'),'--locked','--offline','--target',kani.PIN['target'],'--bin','store-dirty-witness','--message-format=json']]
def native_artifact(output):
    rows=[json.loads(line) for line in (output/'build.stdout').read_text().splitlines()]
    cases=[r for r in rows if r.get('reason')=='compiler-artifact' and r.get('executable') and r.get('manifest_path')==str(output/'project/Cargo.toml') and r['target']['name']=='store-dirty-witness' and r['target']['src_path']==str(output/'project/main.rs') and r['target']['kind']==['bin'] and r['profile']['test'] is False]
    require(len(cases)==1,'native artifact population drift');binary=Path(cases[0]['executable']);require(binary==output/'target'/kani.PIN['target']/'debug/store-dirty-witness','native artifact escaped owned target');return binary

def native_declaration(output,current,tools,environment,env_sources):
    files=native_staged();cargo=Path(tools['cargo']['path'])
    return {**current,'sources':snapshot(sources(native=True)),'staged':{'project/'+n:hashlib.sha256(data).hexdigest() for n,data in files.items()},'binaries':tools,'suite':'native','scope':NATIVE_SCOPE,'commands':native_commands(output,cargo),'environment':environment,'environmentSources':env_sources,'cwd':str(output),'target':kani.PIN['target'],'cases':NATIVE_CASES,'helper_environment':BASE_ENVIRONMENT}
def verify_native_stage(output):require(all(run_receipt.regular(output/'project'/n) and (output/'project'/n).read_bytes()==data for n,data in native_staged().items()),'native canonical source relocation changed')
def native_case(output,index,value,binary,environment):
    code=process_record(output,'case-'+str(index),[str(binary),str(value)],30,environment)
    require(code==0 and (output/('case-'+str(index)+'.stdout')).read_text()=='STORE_STORE_DIRTY_NATIVE_OK\n' and not (output/('case-'+str(index)+'.stderr')).read_text(),'native owning ChildMap history failed')

def native_run():
    current=run_receipt.checkout(ROOT);paths=sources(native=True);before=snapshot(paths);cargo,tools=native_tools()
    require(run_receipt.checkout(ROOT)==current,'native checkout changed during tool authentication')
    output=kani.TEMP/('store-dirty-native-'+uuid.uuid4().hex[:8]);output.mkdir();(output/'temp').mkdir()
    for n,data in native_staged().items():p=output/'project'/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
    environment,env_sources=stable_authority.native_environment(output,Path(tools['compiler']['path']))
    receipt=run_receipt.write(ROOT,output,native_declaration(output,current,tools,environment,env_sources));print('STORE_DIRTY_NATIVE_RUN',output,flush=True)
    deps=None
    for label,command in zip(('metadata','build'),native_commands(output,cargo)):
        code=process(output,label,command,environment,180);require(code==0,'native '+label+' failed');receipt.verify();require(snapshot(paths)==before,'native input drift');verify_native_stage(output)
        if label=='metadata':deps=stable_authority.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),output/'project')
    binary=native_artifact(output)
    for index,value in enumerate(NATIVE_CASES):process(output,'case-'+str(index),[str(binary),str(value)],environment,30);native_case(output,index,value,binary,environment)
    require(native_tools()==(cargo,tools),'native tool drift');require(snapshot(paths)==before,'native source drift');receipt.verify()
    require(stable_authority.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),output/'project')==deps,'native dependency drift')
    (output/'dependencies.json').write_text(json.dumps(deps,indent=2)+'\n')
    external={**deps,**env_sources,tools['compiler']['path']:tools['compiler']['sha256'],str(cargo):tools['cargo']['sha256']}
    qualification={'cases':NATIVE_CASES,'build_exits':[0,0],'case_exits':[0,0,0]}
    seal=checkpoint_seal.capture(output,kind='store-dirty-native',qualification=qualification,external=external);print('STORE_DIRTY_NATIVE_PASS',output,seal,flush=True);return output,seal

def native_audit(output,seal):
    current=run_receipt.checkout(ROOT);cargo,tools=native_tools();record=checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=tools)
    environment,env_sources=stable_authority.native_environment(output,Path(tools['compiler']['path']))
    require(record['kind']=='store-dirty-native' and json.loads((output/'inputs.json').read_text())==native_declaration(output,current,tools,environment,env_sources),'native source/profile declaration drift')
    verify_native_stage(output)
    for label,command in zip(('metadata','build'),native_commands(output,cargo)):require(process_record(output,label,command,180,environment)==0,'native build exit drift')
    deps=stable_authority.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),output/'project')
    require(json.loads((output/'dependencies.json').read_text())==deps and record['external']=={**deps,**env_sources,tools['compiler']['path']:tools['compiler']['sha256'],str(cargo):tools['cargo']['sha256']},'native dependency closure drift')
    binary=native_artifact(output)
    for index,value in enumerate(NATIVE_CASES):native_case(output,index,value,binary,environment)
    require(record['qualification']=={'cases':NATIVE_CASES,'build_exits':[0,0],'case_exits':[0,0,0]},'native summary drift')
    require(run_receipt.checkout(ROOT)==current and native_tools()==(cargo,tools),'native source/tools changed during audit')
    checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=tools);print('STORE_DIRTY_NATIVE_AUDIT_PASS',output,seal,flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'body', 'native', 'audit', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.store-dirty.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'audit needs output and seal')
            native_audit(args.output,args.seal_sha256) if json.loads((args.output/'inputs.json').read_text()).get('suite')=='native' else print('STORE_DIRTY_AUDIT_PASS',reconsume(args.output,args.seal_sha256))
            return
        outputs = []
        if args.suite in ('all', 'body'): outputs.append(body_control())
        selected = [suite for suite in SUITES if not suite.endswith('-research')]
        for suite in selected if args.suite == 'all' else ((args.suite,) if args.suite in SUITES else ()):
            outputs.append(run(suite))
        if args.suite in ('all','native'):outputs.append(native_run())
        print(json.dumps([{'output': str(path), 'seal_sha256': value} for path, value in outputs], indent=2))

if __name__ == '__main__':
    os.environ.clear();os.environ.update(BASE_ENVIRONMENT)
    try:
        main()
    except (RuntimeError,subprocess.CalledProcessError,subprocess.TimeoutExpired,BlockingIOError,ValueError,KeyError) as error:
        print('Store dirty refused:',error,file=sys.stderr)
        sys.exit(1)
