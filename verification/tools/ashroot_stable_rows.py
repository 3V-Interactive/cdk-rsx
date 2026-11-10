#!/usr/bin/env python3
"""Actual stable row ownership adapters over an explicit affine Map contract."""
import native_sdk
from pathlib import Path
import argparse
import fcntl
import hashlib
import json
import subprocess
import sys
import tomllib
import uuid
import re
import ashroot_adapters as native_tools
import checkpoint_seal
import native_witness
import kani
import run_receipt
import generated_owners as lower
from rust_source import complete_item
ROOT = kani.ROOT
SDK = lower.SDK
ASH = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot'
STABLE=ASH/'src/backend/stable.rs'
BACKEND=ASH/'src/backend/mod.rs'
PROOFS = ROOT / 'verification/proofs/ashroot-stable-rows'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES={'replace':('positive.rs','actual_stable_put_moves_input_and_retires_displaced_owner'),'refusal':('positive.rs','actual_stable_refusal_retires_only_uninstalled_input'),'remove':('positive.rs','actual_stable_remove_preflights_snapshot_then_retires_actual_row'),'snapshot-negative':('negative.rs','negative_decoded_stable_snapshot_retires_actual_owner')}
NEGATIVES={'snapshot-negative':'NEGATIVE_CONTROL_STABLE_SNAPSHOT_RETIRES_OWNER'}
SCOPE=('native64 exact Ashroot stable get/put/remove and default edit_with/remove_with bodies under explicit u8-key/Row signatures; '
    'actual Hylix Owners/Owned/ContextLoan/using/TLS and natural token cleanup; truthful two-key Option owner-map law '
    'decodes independent inert snapshots and moves exact actual row descriptors; three fresh independent Box-byte resources '
    'allocated inside pending __produce with one-row one-edge pure codec and explicit retirement; no actual packed Map/Arena/Store '
    'or full DB/index/projection/ABI/Wasm/IC ownership refinement; default safety/unwind4 and90s cap')
SCOPES={'replace':'Actual approved edit/put with old snapshot and incoming Owned source token, displaced retirement and neighbor frame.'}

SCOPES['refusal']='Actual mode/fallible preparation refusal and natural incoming Owned disposal; old and neighbor ownership framed.'
SCOPES['remove']='Actual removal preflight/approval/refusal and exact old retirement, neighbor and complete loan cleanup.'
SCOPES['snapshot-negative']=SCOPES['replace']+' Exact false snapshot ownership claim; byte-identical positive helper.'


def scope_for(suite):
    return SCOPE + SCOPES[suite]



def context():
    source,fragments=lower.context()
    codec=(SDK/'cdk-rsx-engine-hylix/src/codec.rs').read_text()
    arena=(SDK/'cdk-rsx-engine-hylix/src/arena.rs').read_text()
    scalar=complete_item(codec,'macro_rules! scalars {')
    block=complete_item(arena,'impl Codec for Block {')
    block=replace_once(block,'cdk_rsx_source_policy::source_policy!("arena.rs")','[0;32]')
    module=(SDK/'cdk-rsx-collections/src/hylix/mod.rs').read_text()
    retire=complete_item(module,'pub fn retire<T: HylixValue>')
    source+='\nextern crate self as cdk_rsx_collections;\nmod hylix {pub(crate) use crate::{ownership,retire};}\n'
    source+='const CODEC_POLICY:[u8;32]=[0;32];\n'+scalar+'\nscalars!(u8,u64);\n'+block+'\n'+retire+'\n'
    fragments += [scalar,block,retire]
    backend=BACKEND.read_text();stable=STABLE.read_text()
    selected=[complete_item(backend,a) for a in ('#[derive(Clone, Copy)]\npub enum WriteMode','impl WriteMode {',
        '#[derive(Clone, Default)]\npub struct Resources',"pub struct Context<'a>","impl<'a> Context<'a>")]
    selected[1]=selected[1].replace('crate::Error','AppError').replace('Result<','AppResult<')
    fragments += selected
    source+='\n#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum AppError{DuplicatePrimary,MissingRow,Resource}\n'
    source+='\n'.join(selected)+'\ninclude!('+json.dumps(str(PROOFS/'kani/resources.rs'))+');\ninclude!('+json.dumps(str(PROOFS/'kani/map_law.rs'))+');\n'
    imp=complete_item(stable,'impl<R: HylixValue> RowStorage<Hylix> for R {')
    defaults=complete_item(backend,'pub trait RowStorage<E: Engine>')
    methods=[]
    for name,original in ((n,complete_item(imp,'    fn '+n)) for n in ('get','put','remove')):
        checked=specialize(original,name);verify_projection(checked,original,name)
        methods.append(checked);fragments.append(original)
    for name in ('edit_with','remove_with'):
        original=complete_item(defaults,'    fn '+name);checked=specialize(original,name);verify_projection(checked,original,name)
        methods.append(checked);fragments.append(original)
    map_source=(SDK/'cdk-rsx-collections/src/hylix/map.rs').read_text()
    imp_insert=complete_item(map_source,'impl<K: Key<K>, V: HylixValue> Map<K, V>')
    insert=complete_item(imp_insert,'    pub fn insert(')
    checked_insert=replace_once(insert,'pub fn insert(&mut self, key: K, value: V) -> Option<V>','fn insert(&mut self, key: Encoded<u8>, value: Row) -> Option<Row>')
    remove=complete_item(map_source,'    pub fn remove<Q: ?Sized>')
    checked_remove='fn remove(&mut self,key:&Encoded<u8>)->Option<Row> '+remove[remove.index('{'):]
    source+='\nimpl OwnerMap {\n'+checked_insert+'\n'+checked_remove+'\n}\n'
    fragments += [insert,remove]
    source+='\nimpl Row {\n'+'\n'.join(methods)+'\n}\n'
    return source,fragments

def specialize(original,name):
    source=original.replace('Self::Rows<I>','StableRows').replace("Self::Input<'a>","ownership::Owned<'a,Self>").replace('crate::Error','AppError')
    for a,b in (("<'a, I: PrimaryKey>","<'a>"),("<'a, I: PrimaryKey, T>","<'a,T>"),('<I: PrimaryKey, T>','<T>'),('<I: PrimaryKey>','')):
        source=source.replace(a,b)
    source=source.replace('key: I','key: u8')
    # Backend Result denotes Ashroot's error; the engine's Result stays intact.
    source=source.replace('Result<','AppResult<')
    return source



def verify_projection(selected, original, name):
    restored=selected.replace('AppResult<','Result<').replace('AppError','crate::Error')
    restored=restored.replace('StableRows','Self::Rows<I>').replace("ownership::Owned<'a,Self>","Self::Input<'a>").replace('key: u8','key: I')
    generics={'get':('<T>','<I: PrimaryKey, T>'),'put':("<'a>","<'a, I: PrimaryKey>"),
        'remove':('(','<I: PrimaryKey>('),'edit_with':("<'a,T>","<'a, I: PrimaryKey, T>"),'remove_with':('<T>','<I: PrimaryKey, T>')}
    old,new=generics[name]
    restored=replace_once(restored,'fn '+name+old,'fn '+name+new)
    require(restored==original,'stable row signature specialization inverse differs')


def sources():
    return list(dict.fromkeys([*lower.sources(),STABLE,BACKEND,Path(__file__),MANIFEST,
        *sorted(p for p in PROOFS.rglob('*') if p.is_file())]))


def manifest():
    value=tomllib.loads(MANIFEST.read_text())
    paths={str(path.relative_to(ROOT/'verification/proofs')):path for path in PROOFS.rglob('*') if path.is_file() or path.is_symlink()}
    require(set(value['files'])==set(paths),'physical proof input inventory differs')
    for name,path in paths.items():
        require(run_receipt.regular(path) and all(not parent.is_symlink() for parent in path.parents) and kani.sha(path)==value['files'][name],'proof source pin/nonregular input differs')
        require(re.search(r'\bkani\s*::\s*(assume|stub|stub_verified|requires|ensures|modifies)\b',path.read_text()) is None,'unchecked proof assumption or stub')
    return value


def staged(suite):
    source,fragments=context()
    source+='\ninclude!('+json.dumps(str(PROOFS/'kani/protocols.rs'))+');\n'
    source+='\n#[cfg(kani)]mod proofs{use super::*;include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');}\nfn main(){}\n'
    return {'main.rs':source.encode()},fragments


def body_files(kind='body'):
    files,_=staged('replace');source=files['main.rs'].decode()
    if kind=='body':source=replace_once(source,'cdk_rsx_collections::hylix::retire(old);','drop(old);')
    else:
        original=complete_item(source,'    fn get<T>')
        source=replace_once(source,original,replace_once(original,'key: u8','key: u16'))
    files['main.rs']=source.encode();return files

def check_control(output,kind):
    if kind=='body':verify_stage(output,'replace')
    else:
        imp=complete_item(STABLE.read_text(),'impl<R: HylixValue> RowStorage<Hylix> for R {')
        verify_projection(complete_item((output/'main.rs').read_text(),'    fn get<T>'),complete_item(imp,'    fn get'), 'get')


def expected_command(output, suite):
    return list(map(str, [kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target',
        '-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json',
        '--harness','proofs::'+SUITES[suite][1]]))


def body_control(kind="body"):
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    output = directory(kind)
    files = body_files(kind)
    for name, contents in files.items(): (output/name).write_bytes(contents)
    files = {name:kani.sha(output/name) for name in files}
    require(run_receipt.checkout(ROOT)==checkout,'checkout changed before body admission')
    receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':files,'control':kind})
    try:
        check_control(output,kind)
    except RuntimeError as error:
        require(str(error)=='Ashroot stable rows: '+('exact selected source changed' if kind=='body' else 'stable row signature specialization inverse differs'),'unrelated source/projection rejection')
        receipt.verify()
        require(snapshot(paths)==before,'body input changed')
        digest=seal(output,{'kind':'body','control':kind,'suite':'replace','status':'EXPECTED_SOURCE_REJECTION'})
        print('ASHROOT_STABLE_ROWS_BODY_REJECTION',output,digest,flush=True)
        return output,digest
    raise RuntimeError('changed actual displaced-owner retirement admitted')


def require(ok, message):
    kani.require(ok, 'Ashroot stable rows: ' + message)

def register():
    for suite, (_, name) in SUITES.items():
        kani.EXPECTED_HARNESSES['ashroot-stable-rows-' + suite] = {'proofs::' + name}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['ashroot-stable-rows-' + suite] = marker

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
    key = 'ashroot-stable-rows-' + suite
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
    output = kani.TEMP / ('ashroot-stable-rows-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output

def seal(output, record):
    require(not (output / 'completed.json').exists(), 'completion already exists')
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in output.iterdir() if path.is_file()}
    (output / 'completed.json').write_text(json.dumps({**record, 'artifacts': artifacts}, indent=2) + '\n')
    return kani.sha(output / 'completed.json')

def recorded_environment(output):
    return lower.selected_environment(output) | {'CARGO_HOME':str(kani.TEMP/'stable-rows-kani-cargo-home')}

def run(suite):
    register()
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    data = manifest()
    key = 'ashroot-stable-rows-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=data)
    tools = kani.kani_install.capture(kani.TEMP)
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed during authentication')
    output = directory(suite)
    files, fragments = stage(output, suite)
    (output/'temp').mkdir()
    env=recorded_environment(output)
    command = expected_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments], 'scope': scope_for(suite),
        'suite': suite, 'command': command, 'manifest_sha256': kani.sha(MANIFEST),
        'environment':env})
    print('Ashroot stable rows', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'process.json').write_text(json.dumps({'command': command, 'child_exit_code': result.returncode}, indent=2) + '\n')
    receipt.verify()
    require(snapshot(paths) == before, 'input changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)
    require(all(run_receipt.regular(output / name) for name in ('result.json', 'run.log')), 'missing formal output')
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, data)
    digest = seal(output, {'kind': 'kani', 'child_exit_code': result.returncode, 'summary': summary,
        'status': kani.result_status(key)})
    print(json.dumps({'suite': suite, 'output': str(output), 'completion_sha256': digest,
        'child_exit_code': result.returncode, 'summary': summary, 'status': kani.result_status(key)}), flush=True)
    return output, digest

def reconsume(output, expected_seal):
    output = Path(output)
    if (output/checkpoint_seal.NAME).exists():return reconsume_native(output,expected_seal)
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
        require(record['suite'] == 'replace' and record['status'] == 'EXPECTED_SOURCE_REJECTION'
            and record['control']==inputs['control'] and inputs['control'] in ('body','erasure'), 'body metadata changed')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
            for name, contents in body_files(inputs['control']).items()), 'body is not exact designated retirement mutation')
        try:
            check_control(output,inputs['control'])
        except RuntimeError as error:
            require(str(error) == 'Ashroot stable rows: '+('exact selected source changed' if inputs['control']=='body' else 'stable row signature specialization inverse differs'), 'wrong source/projection rejection')
            return record
        raise RuntimeError('body control was admitted')
    require(record['kind'] == 'kani', 'unknown completion kind')
    register()
    key = 'ashroot-stable-rows-' + inputs['suite']
    require(record['status'] == kani.result_status(key), 'result scope/status changed')
    _, fragments = staged(inputs['suite'])
    require(inputs['scope'] == scope_for(inputs['suite']) and inputs['manifest_sha256'] == kani.sha(MANIFEST)
        and inputs['sourceFragments'] == [hashlib.sha256(item.encode()).hexdigest() for item in fragments],
        'scope/fragment/manifest binding changed')
    require(inputs['command'] == expected_command(output, inputs['suite']), 'recorded command/profile changed')
    require(inputs['environment'] == recorded_environment(output), 'recorded environment/profile changed')
    verify_stage(output, inputs['suite'])
    kani.kani_install.verify(inputs['toolIdentity'], kani.TEMP)
    kani.validate_diagnostics((output / 'run.log').read_text())
    process = json.loads((output / 'process.json').read_text())
    require(process['command'] == inputs['command'] and process['child_exit_code'] == record['child_exit_code'],
        'actual process differs')
    summary = validate_report(json.loads((output / 'result.json').read_text()), inputs['suite'],
        record['child_exit_code'], manifest())
    require(summary == record['summary'], 'recorded summary differs from original report')
    return summary


NATIVE_CASES=(('engines','stable::nested_noncloneable_rows_transfer_reject_and_retire_exactly_once'),
 ('engines','stable::stable_primary_key_ranges_preserve_owners_at_extrema'),
 ('core_bulk','stable::stable_table_clear_retires_each_owned_payload_and_accepts_reuse'))
NATIVE_SCOPE=('Three finite actual full Ashroot Hylix Map/Store/Arena integration tests: nested owning rows read/refuse/replace/remove, primary-key extrema/neighbors and clear/reuse; plus five deterministic selected-adapter Map-law ownership histories and a post-approval lower insert failure through the actual fatal Map::insert/must and real token quarantine. Native64 only; no packed Map formal refinement, full arbitrary DB/index histories or rollback theorem.')
NATIVE_SENTINEL='ASHROOT_STABLE_ROWS_NATIVE_PASS 5 finite ownership histories; post-approval failure fatal and quarantined\n'

def native_sources():
    return list(dict.fromkeys([*sources(),*[ROOT/name for name in kani.git(ROOT,'ls-files','cdk-rsx/ver1/crates/cdk-rsx-ashroot').splitlines()]]))

def native_files():
    source,_=context()
    source+='\ninclude!('+json.dumps(str(PROOFS/'kani/protocols.rs'))+');\ninclude!('+json.dumps(str(PROOFS/'native/main.rs'))+');\n'
    return {'main.rs':source.encode(),'native-tests.json':(json.dumps(NATIVE_CASES,indent=2)+'\n').encode()}

def native_commands(output,cargo,compiler):
    base=['--manifest-path',str(ASH/'Cargo.toml'),'--locked','--offline']
    return {'version':[str(cargo),'--version'],'metadata':[str(cargo),'metadata',*base,'--format-version','1'],
        'build':[str(cargo),'test',*base,'--package','cdk-rsx-ashroot','--target',kani.PIN['target'],'--features','hylix','--no-run','--message-format=json','--test','engines','--test','core_bulk'],
        'projection-build':[str(compiler),'--edition=2024','-Cpanic=unwind',str(output/'main.rs'),'-o',str(output/'target/row-adapter-native')]}

def native_artifacts(output):
    rows=[json.loads(line) for line in (output/'build.stdout').read_text().splitlines()];artifacts={}
    for name in sorted({target for target,_ in NATIVE_CASES}):
        found=[r for r in rows if r.get('reason')=='compiler-artifact' and r.get('executable') and r.get('manifest_path')==str(ASH/'Cargo.toml') and r['target']['name']==name and r['target']['src_path']==str(ASH/'tests'/(name+'.rs')) and r['target']['kind']==['test'] and r['profile']['test'] is True]
        require(len(found)==1,'exact native test artifact missing');path=Path(found[0]['executable'])
        require(path.is_relative_to(output/'target'/kani.PIN['target']/'debug/build/cdk-rsx-ashroot'),'native artifact leaves owned content target')
        native_witness.executable_hash(path);artifacts[name]=path
    artifacts['projection']=output/'target/row-adapter-native';native_witness.executable_hash(artifacts['projection'])
    return artifacts

def validate_native(data,output):
    compiler=native_witness.compiler_identity();cargo=Path(compiler['path']).with_name('cargo');env,imports,sysroot=native_tools.native_environment(output,Path(compiler['path']));commands=native_commands(output,cargo,Path(compiler['path']))
    require(data['sources']==snapshot(native_sources()) and data['scope']==NATIVE_SCOPE and data['binaries']=={'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}} and data['commands']==commands and data['environment']==env and data['imports']==imports and data['sysroot']==sysroot and data['provisioned']==native_tools.physical_native() and data['tests']==[list(c) for c in NATIVE_CASES] and data['helper_environment']==native_tools.BASE,'native source/tool/command/environment declaration changed')
    files=native_files();require(data['staged']=={name:hashlib.sha256(value).hexdigest() for name,value in files.items()},'native staged inventory differs')
    require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==value for name,value in files.items()),'native exact source projection changed')
    native_tools.configuration(ASH,kani.TEMP/'product-cargo-home',allowed=[native_tools.SDK/'.cargo/config.toml'])
    for label,cap in (('version',30),('metadata',120),('build',180),('projection-build',30)):
        native_tools.process_record(output,label,commands[label],env,cap,ASH)
    artifacts=native_artifacts(output);deps=native_sdk.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),ASH)
    record=json.loads((output/'native.json').read_text())
    require(record=={'artifacts':{name:{'path':str(path.relative_to(output)),'sha256':native_witness.executable_hash(path)} for name,path in artifacts.items()},'dependencies':deps},'native exact artifact/dependencies changed')
    for i,(target,name) in enumerate(NATIVE_CASES):
        native_tools.process_record(output,'case-'+str(i),[str(artifacts[target]),'--exact',name],env,30,ASH);native_tools.native_case(output,i,name)
    native_tools.process_record(output,'case-3',[str(artifacts['projection'])],env,30,ASH)
    require((output/'case-3.stdout').read_text()==NATIVE_SENTINEL and not (output/'case-3.stderr').read_text(),'selected ownership/fatal native histories did not complete')
    allowed=set(files)|{'inputs.json','native.json',checkpoint_seal.NAME}
    for label in ('version','metadata','build','projection-build','case-0','case-1','case-2','case-3'):
        allowed.update(label+'.'+suffix for suffix in ('stdout','stderr','log','exit','process.json'))
    require({path.name for path in output.iterdir() if path.is_file() or path.is_symlink()}==allowed-{checkpoint_seal.NAME} | ({checkpoint_seal.NAME} if (output/checkpoint_seal.NAME).exists() else set()),'native artifact root population changed')
    return {**deps,**imports,**sysroot,compiler['path']:compiler['sha256'],str(cargo):data['binaries']['cargo']['sha256']}

@native_tools.controlled
def native():
    checkout=run_receipt.checkout(ROOT);manifest();before=snapshot(native_sources());provision=native_tools.physical_native();compiler=native_witness.compiler_identity();cargo=Path(compiler['path']).with_name('cargo');output=directory('native');(output/'temp').mkdir()
    files=native_files()
    for name,value in files.items():(output/name).write_bytes(value)
    env,imports,sysroot=native_tools.native_environment(output,Path(compiler['path']));commands=native_commands(output,cargo,Path(compiler['path']))
    data={**checkout,'sources':before,'scope':NATIVE_SCOPE,'staged':{name:kani.sha(output/name) for name in files},'binaries':{'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}},'commands':commands,'environment':env,'imports':imports,'sysroot':sysroot,'provisioned':provision,'tests':[list(c) for c in NATIVE_CASES],'helper_environment':dict(native_tools.BASE)}
    receipt=run_receipt.write(ROOT,output,data)
    def unchanged():
        receipt.verify();require(snapshot(native_sources())==before and native_tools.physical_native()==provision,'native source changed')
    print('ASHROOT_STABLE_ROWS_NATIVE',output,flush=True)
    for label,cap in (('version',30),('metadata',120),('build',180),('projection-build',30)):
        native_tools.execute(output,label,commands[label],env,cap,ASH);unchanged();native_tools.process_record(output,label,commands[label],env,cap,ASH)
    artifacts=native_artifacts(output)
    for i,(target,name) in enumerate(NATIVE_CASES):
        native_tools.execute(output,'case-'+str(i),[str(artifacts[target]),'--exact',name],env,30,ASH);unchanged()
    native_tools.execute(output,'case-3',[str(artifacts['projection'])],env,30,ASH);unchanged()
    (output/'native.json').write_text(json.dumps({'artifacts':{name:{'path':str(path.relative_to(output)),'sha256':native_witness.executable_hash(path)} for name,path in artifacts.items()},'dependencies':native_sdk.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),ASH)},indent=2)+'\n')
    external=validate_native(data,output);value=checkpoint_seal.capture(output,kind='ashroot-stable-rows-native',qualification={'integration_cases':3,'projected_histories':5,'fatal':True},external=external)
    print('ASHROOT_STABLE_ROWS_NATIVE_PASS',output,value,flush=True);return output,value

@native_tools.controlled
def reconsume_native(output,seal):
    data=json.loads((output/'inputs.json').read_text());checkout=run_receipt.checkout(ROOT)
    require(checkout=={key:data[key] for key in ('factory','sdk','factory_status','sdk_status')},'native checkout changed')
    record=checkpoint_seal.verify(output,seal,factory=checkout['factory'],sdk=checkout['sdk'],tools=data['binaries'])
    require(record['kind']=='ashroot-stable-rows-native' and record['qualification']=={'integration_cases':3,'projected_histories':5,'fatal':True} and record['external']==validate_native(data,output),'native reconstructed original qualification differs')
    return record['qualification']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'body', 'erasure', 'native', 'audit', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.ashroot-stable-rows.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'audit needs output and seal')
            print('ASHROOT_STABLE_ROWS_AUDIT_PASS', reconsume(args.output, args.seal_sha256))
            return
        outputs = []
        if args.suite in ('all', 'body'): outputs.append(body_control('body'))
        if args.suite in ('all', 'erasure'): outputs.append(body_control('erasure'))
        if args.suite in ('all','native'): outputs.append(native())
        selected = [suite for suite in SUITES if not suite.endswith('-research')]
        for suite in selected if args.suite == 'all' else ((args.suite,) if args.suite in SUITES else ()):
            outputs.append(run(suite))
        print(json.dumps([{'output': str(path), 'seal_sha256': value} for path, value in outputs], indent=2))

if __name__ == '__main__':
    try:
        main()
    except (RuntimeError,subprocess.CalledProcessError,subprocess.TimeoutExpired,BlockingIOError,ValueError,KeyError) as error:
        print('Ashroot stable rows refused:',error,file=sys.stderr)
        sys.exit(1)
