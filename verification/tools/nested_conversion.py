#!/usr/bin/env python3
"""Actual recursive Nested conversion over a supplied real typed-owner forest."""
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

import kani
import run_receipt
import store_conversion as lower
from provider_resource import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/nested-conversion'
MANIFEST = Path(__file__).with_suffix('.toml')
STORE = lower.STORE
SDK = lower.SDK
SUITES = {'adopt-research': ('adopt.rs','actual_child_map_adopts_the_exact_owning_index'), 'index': ('index.rs','actual_post_owner_checks_move_exact_key_allocation'), 'phase': ('phase.rs','actual_child_commit_preserves_target_and_rewrites_pending'), 'retire': ('retire.rs','checked_pending_target_retires_real_nonunit_owner'), 'commit-dynamic-research': ('dynamic.rs','actual_dynamic_target_dispatch_research')}
SUITES.update({'key-negative':('negative.rs','negative_moved_key_retires_with_old_source'),
 'retire-negative':('negative.rs','negative_checked_target_drop_is_omitted'),
 'dispatch-negative':('dispatch_negative.rs','negative_precommit_callback_cannot_use_target_specialization')})
NEGATIVES={'key-negative':'NEGATIVE_CONTROL_NESTED_KEY_RETIRED',
 'retire-negative':'NEGATIVE_CONTROL_NESTED_TARGET_DROP',
 'dispatch-negative':'popped pending callback equals the exact typed dispatch specialization'}
BASE_SCOPE = ('Conditional native64 retained-directory Store and actual ChildMap whole-index transfer over a supplied '
    'mid-conversion prestate with real typed Global-as-Nyxus allocations, original typed observation pointers, '
    'one owning Key payload and child data payload; exact source actual Context/Active and ChildMap adopt_from; '
    'old/new distinct parent Data layouts and same moved Box payload are fixture-supplied before child phase; '
    'no actual full Context.convert prefix/history, complete frame/natural Context destruction, provider, '
    'Nyxus allocator, native Core registry, Wasm ABI/IC or general arbitrary child-tree theorem')

SCOPES={
 'adopt-research':BASE_SCOPE+' EXPERIMENTAL_UNQUALIFIED intact owner/fixture/construction join.',
 'index':('Conditional native64 actual post-owner-check tail of ChildMap.adopt_from; actual RefCell loans, '
    'target-empty refusal and std BTreeMap swap, one real Key payload Box and original typed pointer; '
    'same validated owner/distinct source prefix supplied, opaque child Identity grants no child-memory permission; '
    'actual empty source destruction, target index retained, Global/std/Ord/compiler/verifier leaves; '
    'no owner/directory-prefix refinement, complete adopt caller/history, target Drop, child retirement, '
    'full Context/provider frame, Nyxus, native Core registry, Wasm/IC theorem; unwind4.'),
}
SCOPES['commit-dynamic-research']=('EXPERIMENTAL_UNQUALIFIED native64 original dynamic Pending dispatch joined '
 'to the exact child-commit suffix over supplied initialized typed target and nonunit empty old/new ChildMaps; '
 'real Global Boxes/native TLS/retained directory, no whole constructor/converter prefix, populated child recursion, '
 'natural Context/provider completion, native Core/Nyxus/Wasm/IC theorem; global4, memcmp32-byte bound36.')
SCOPES['phase']=('Conditional native64 exact Context.convert suffix from old-children Drop through target state '
 'publication and Pending.destroy rewrite; supplied typed post-data-construction target owns a real Box payload, '
 'distinct old/new Data types, empty nonunit ChildMaps and one source pending entry; real original typed payload '
 'pointer observes retained ownership; Global/std/native TLS/retained-directory leaves; borrowed Context retained '
 'only through boundary assertions, no full constructor/converter prefix, pending dispatch/drain, populated recursion, '
 'natural Context/provider completion, native Core/Nyxus/Wasm/IC theorem; global4 with four-byte memcmp bound5.')
SCOPES['retire']=('Separate conditional native64 one-owner pending-step consumer over supplied initialized NewParent '
 'cell, original typed Box payload and empty nonunit ChildMap; exact source pending pop and release with explicitly '
 'checked fn_addr_eq static-call projection; no general function-address/indirect-call refinement theorem is imported; native uses original dynamic callback; actual target and payload '
 'Drop/Global deallocation and stale-binding refusal, neighbor preservation; Context retained through assertions; '
 'directory and Store retained, no proof of a shared trace with phase, converter history, populated recursion, complete Context/provider, native '
 'Core/Nyxus/Wasm/IC theorem; global2 and checked 32-byte memcmp bound36.')

SCOPES['key-negative']=SCOPES['index']+' Exact false source-key retirement claim; shared positive helper.'
SCOPES['retire-negative']=SCOPES['retire']+' Exact false target destructor omission claim; shared positive helper.'
SCOPES['dispatch-negative']=('Negative native64 guard-refusal-only fixture: real initialized NewParent Box and deliberately incorrect/precommit source callback; exact pending pop then checked static-dispatch equality must fail before target consumption. No reachable full conversion history, retirement or general indirect-call refinement theorem; global2, checked memcmp bound36.')

def scope_for(suite):return SCOPES[suite]


def require(ok, message):
    kani.require(ok, 'Nested conversion: ' + message)


def register():
    for suite, (_, name) in SUITES.items():
        kani.EXPECTED_HARNESSES['nested-conversion-' + suite] = {'proofs::' + name}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['nested-conversion-' + suite] = marker


def replace_once(source, old, new):
    require(source.count(old) == 1, 'source anchor changed: ' + old)
    return source.replace(old, new)


def context():
    source, fragments = lower.context()
    source=replace_once(source, "#![feature(allocator_api)]", "#![feature(allocator_api,btreemap_alloc)]")
    children=(STORE/'children.rs').read_text()
    anchors=('fn bind(', 'fn owner(', '#[repr(C)]\npub struct ChildMap<K:',
        'impl<K: NyxusData + Ord, M: ModuleMemory> Default for ChildMap<K, M>',
        'unsafe impl<K: NyxusData + Ord, M: ModuleMemory> cdk_rsx_memory_abi::CatalogMap for ChildMap<K, M>',
        'unsafe impl<K: NyxusData + Ord, M: ModuleMemory> ModuleChildren for ChildMap<K, M>',
        'impl<K: NyxusData + Ord, M: ModuleMemory> ChildMap<K, M>',
        'impl<K: NyxusData + Ord, M: ModuleMemory> Drop for ChildMap<K, M>')
    selected=[complete_item(children,anchor) for anchor in anchors]
    rooted=(SDK/'cdk-rsx-memory-abi/src/rooted.rs').read_text()
    catalog=complete_item(rooted,"pub unsafe trait CatalogMap: 'static")
    fragments += [*selected,catalog]
    source += '\nmod cdk_rsx_memory_abi {'+catalog+'}\nmod child_maps { use super::*; use std::collections::BTreeMap;\n'
    adopt=complete_item(complete_item(children,'impl<K: NyxusData + Ord, M: ModuleMemory> ChildMap<K, M>'),'pub fn adopt_from(')
    tail=adopt[adopt.index('        let mut target ='):adopt.rfind('}')]
    projection='fn selected_after_owner_checks(&self,source:&Self)->Result<()> {\n'+tail+'}'
    fragments += [adopt,tail]
    selected.append('impl<K:NyxusData+Ord,M:ModuleMemory> ChildMap<K,M> {\n'+projection+'\n}')
    source += '\n'.join(selected)+'\ninclude!('+json.dumps(str(PROOFS/'kani/map.rs'))+');\n}\nuse child_maps::ChildMap;\n'
    # These adapters expose real frame state/entry, not replacement ownership.
    anchor='include!('+json.dumps(str(lower.PROOFS/'kani/carrier.rs'))+');'
    source=replace_once(source,anchor,anchor+'\ninclude!('+json.dumps(str(PROOFS/'kani/scope.rs'))+');')
    scope=(STORE/'scope.rs').read_text()
    convert=complete_item(complete_item(scope,"impl<'i> Context<'i>"),'    fn convert<M:')
    tail=convert[convert.index('        drop(old_children);'):convert.rfind('}')]
    projection="""pub(crate) fn selected_children_commit<M:ModuleMemory,N:ModuleMemory>(
        &self,reference:ModuleRef<M>,old_children:M::Children,pointer:*mut PhysicalModule<N>,
        binding_epoch:u64,root:bool)->Result<ModuleRef<N>> {
        let expected=if root {backend::ROOT}else{backend::DETACHED};
        let mut guard=self.store.conversion_guard();
"""+tail+'}'
    finish=complete_item(complete_item(scope,"impl<'i> Context<'i>"),'    fn finish(&self)')
    loop=complete_item(finish,'        loop {')
    step=replace_once(loop,'        loop {','    fn selected_pending_step(&self)->bool {')
    step=replace_once(step,'let Some(entry) = entry else { break };','let Some(entry) = entry else { return false };')
    step=step[:-1]+'    true\n    }'
    checked_step=replace_once(step,'fn selected_pending_step(&self)->bool','fn selected_pending_step_as<M:ModuleMemory>(&self)->bool')
    checked_step=replace_once(checked_step,'(entry.destroy)(self, entry.identity).unwrap_or_else(|e| fatal(e));',
        'checked_release::<M>(self,entry);')
    fragments += [convert,tail,loop]
    adapter="\nimpl<'i> Context<'i> {\n"+projection+'\n'+step+'\n'+checked_step+'\n}\n'
    source=replace_once(source,anchor,anchor+adapter)
    return source,fragments


def sources():
    return list(dict.fromkeys([*lower.sources(), SDK / 'cdk-rsx-memory-abi/src/rooted.rs',
        *sorted(path for path in PROOFS.rglob('*') if path.is_file())]))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def staged(suite):
    source,fragments=context()
    source += '\ninclude!('+json.dumps(str(PROOFS/'kani/support.rs'))+');\n'
    source += '#[cfg(kani)] mod proofs { use super::*; include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+'); }\nfn main() {}\n'
    return {'main.rs':source.encode()},fragments


def stage(output, suite):
    files, fragments = staged(suite)
    for name, contents in files.items():
        (output / name).write_bytes(contents)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite):
    files, _ = staged(suite)
    require({path.name for path in output.glob('*.rs')} == set(files)
        and all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
        for name, contents in files.items()), 'exact selected source changed')


CONTROLS={
 'body':('index','fn selected_after_owner_checks(', '        std::mem::swap(&mut *target, &mut *old);','        // mutation: owning index swap omitted'),
 'pending-body':('phase','pub(crate) fn selected_children_commit<','p.destroy = release::<N>;','p.destroy = release::<M>;'),
 'erasure':('retire','fn selected_pending_step_as<','checked_release::<M>(self,entry);','release::<M>(self,entry.identity).unwrap_or_else(|e|fatal(e));'),
}


def body_files(kind='body'):
    suite,anchor,old,new=CONTROLS[kind];files,_=staged(suite)
    source=files['main.rs'].decode();item=complete_item(source,anchor)
    files['main.rs']=replace_once(source,item,replace_once(item,old,new)).encode()
    return files


def execution_profile(suite):
    return {'target':kani.PIN['target'],'harness_timeout':'90s','global_unwind':2 if suite.startswith(('retire','dispatch')) else 4,
        'memcmp_unwind':36 if suite.startswith(('commit','retire','dispatch')) else (5 if suite in ('phase','adopt-research') else None)}


def expected_command(output,suite):
    command=list(map(str,[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target',
        '-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json',
        '--harness','proofs::'+SUITES[suite][1]]))
    if suite.startswith(('commit','retire','dispatch')):command+=['--cbmc-args','--unwindset','memcmp.0:36']
    elif suite in ('phase','adopt-research'):command+=['--cbmc-args','--unwindset','memcmp.0:5']
    return command


BASE_PATH='/run/current-system/sw/bin:/usr/bin:/bin'
EXECUTION_ENV_KEYS=frozenset(('PATH','LANG','LC_ALL','TZ','RUSTUP_AUTO_INSTALL','PYTHONDONTWRITEBYTECODE',
    'CARGO_HOME','CARGO_TARGET_DIR','CARGO_NET_OFFLINE','CARGO_BUILD_JOBS','RUSTFLAGS','RUSTC','CARGO',
    'RUSTUP_HOME','RUSTUP_TOOLCHAIN','KANI_HOME','TMPDIR','CARGO_BUILD_TARGET',
    'CARGO_UNSTABLE_CHECKSUM_FRESHNESS','CARGO_BUILD_FINGERPRINT'))


def base_environment(tool_bin):
    return {'PATH':str(tool_bin)+':'+BASE_PATH,'LANG':'C','LC_ALL':'C','TZ':'UTC',
        'RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1'}


def selected_environment(output):
    kani.environment()  # Read-only readiness gate; none of its ambient values is executed.
    tool_bin=kani.KANI/'toolchain/bin'
    env=base_environment(tool_bin)
    env.update(CARGO_HOME=str(kani.TEMP/'nested-conversion-kani-cargo-home'),
        CARGO_TARGET_DIR=str(output/'target'),TMPDIR=str(output/'temp'),
        RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)',
        RUSTUP_HOME=str(kani.TEMP/'rustup'),RUSTUP_TOOLCHAIN=kani.PIN['rust_toolchain'],
        RUSTC=str(tool_bin/'rustc'),CARGO=str(tool_bin/'cargo'),KANI_HOME=str(kani.TEMP/kani.PIN['home_dir']),
        CARGO_BUILD_JOBS='1',CARGO_NET_OFFLINE='true')
    return env


def environment_identity(env):
    require(set(env)<=EXECUTION_ENV_KEYS and all(isinstance(v,str) for v in env.values()),
        'execution environment leaves exact fixed constructor')
    return env.copy()


def recorded_environment(output):return environment_identity(selected_environment(output))


def validate_report(report, suite, code, manifest):
    key = 'nested-conversion-' + suite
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
    output = kani.TEMP / ('nested-conversion-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def seal(output, record):
    require(not (output / 'completed.json').exists(), 'completion already exists')
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in output.iterdir() if path.is_file()}
    (output / 'completed.json').write_text(json.dumps({**record, 'artifacts': artifacts}, indent=2) + '\n')
    return kani.sha(output / 'completed.json')


def run(suite):
    register()
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    manifest = tomllib.loads(MANIFEST.read_text())
    key = 'nested-conversion-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed during authentication')
    output = directory(suite)
    files, fragments = stage(output, suite)
    (output/'temp').mkdir()
    env = selected_environment(output)
    command = expected_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {**checkout, 'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments], 'scope': scope_for(suite),
        'suite': suite, 'command': command, 'execution_profile':execution_profile(suite), 'manifest_sha256': kani.sha(MANIFEST),
        'environment': environment_identity(env), 'cwd': str(ROOT)})
    print('Nested conversion', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'process.json').write_text(json.dumps({'command':command,'cwd':str(ROOT),'child_exit_code':result.returncode}, indent=2) + '\n')
    receipt.verify()
    require(snapshot(paths) == before, 'input changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)
    require(all(run_receipt.regular(output / name) for name in ('result.json', 'run.log')), 'missing formal output')
    kani.validate_diagnostics((output / 'run.log').read_text())
    report=json.loads((output/'result.json').read_text())
    if suite.endswith('-research'):
        digest=seal(output,{'kind':'research','suite':suite,'child_exit_code':result.returncode,
            'summary':report['verification_results']['summary'],'status':'EXPERIMENTAL_UNQUALIFIED'})
        print('NESTED_CONVERSION_UNQUALIFIED',output,digest,flush=True)
        return output,digest
    summary = validate_report(report, suite, result.returncode, manifest)
    digest = seal(output, {'kind': 'kani', 'child_exit_code': result.returncode, 'summary': summary,
        'status': kani.result_status(key)})
    print(json.dumps({'suite': suite, 'output': str(output), 'completion_sha256': digest,
        'child_exit_code': result.returncode, 'summary': summary, 'status': kani.result_status(key)}), flush=True)
    return output, digest


def body_control(kind='body'):
    checkout=run_receipt.checkout(ROOT);before=snapshot(sources());output=directory(kind)
    files=body_files(kind)
    for name,data in files.items():(output/name).write_bytes(data)
    require(run_receipt.checkout(ROOT)==checkout,'checkout changed before source admission')
    receipt=run_receipt.write(ROOT,output,{**checkout,'sources':before,
        'staged':{name:kani.sha(output/name) for name in files},'control':kind,'suite':CONTROLS[kind][0]})
    try:verify_stage(output,CONTROLS[kind][0])
    except RuntimeError as error:
        require(str(error)=='Nested conversion: exact selected source changed','unrelated source rejection')
        receipt.verify();require(snapshot(sources())==before,'source control input changed')
        digest=seal(output,{'kind':'body','control':kind,'suite':CONTROLS[kind][0],'status':'EXPECTED_SOURCE_REJECTION'})
        print('NESTED_CONVERSION_SOURCE_REJECTION',kind,output,digest,flush=True)
        return output,digest
    raise RuntimeError('designated source mutation admitted')


def reconsume(output, expected_seal):
    output = Path(output)
    require(run_receipt.regular(output / 'completed.json') and kani.sha(output / 'completed.json') == expected_seal,
        'completion seal changed')
    record = json.loads((output / 'completed.json').read_text())
    expected_artifacts = {'main.rs', 'inputs.json'} if record['kind'] == 'body' else {
        'main.rs', 'inputs.json', 'run.log', 'result.json', 'process.json'}
    if record['kind']=='native':
        expected_artifacts={'main.rs','inputs.json','compile.stdout','compile.stderr','process.json','witness'}
        expected_artifacts|={case['name']+suffix for case in native_cases(output) for suffix in ('.stdout','.stderr')}
    require(set(record['artifacts']) == expected_artifacts, 'artifact inventory changed')
    require(all(run_receipt.regular(output / name) and kani.sha(output / name) == value
        for name, value in record['artifacts'].items()), 'sealed artifact changed')
    inputs = json.loads((output / 'inputs.json').read_text())
    require(run_receipt.checkout(ROOT) == {key: inputs[key] for key in ('factory', 'sdk', 'factory_status', 'sdk_status')},
        'checkout changed')
    require(snapshot(sources()) == inputs['sources'], 'source changed')
    run_receipt.verify_staged(output, inputs['staged'])
    if record['kind']=='native':return audit_native(output,record,inputs)
    if record['kind']=='body':
        kind=record['control']
        require(kind in CONTROLS and record['suite']==inputs['suite']==CONTROLS[kind][0]
            and inputs['control']==kind and record['status']=='EXPECTED_SOURCE_REJECTION','source-control metadata changed')
        require(all((output/name).read_bytes()==data for name,data in body_files(kind).items()),'source control is not exact mutation')
        try:verify_stage(output,record['suite'])
        except RuntimeError as error:
            require(str(error)=='Nested conversion: exact selected source changed','wrong source rejection')
            return record
        raise RuntimeError('source control admitted')
    require(record['kind'] in ('kani','research'),'unknown completion kind')
    register()
    key = 'nested-conversion-' + inputs['suite']
    require(record['status']==('EXPERIMENTAL_UNQUALIFIED' if inputs['suite'].endswith('-research') else kani.result_status(key)), 'result scope/status changed')
    _, fragments = staged(inputs['suite'])
    require(inputs['scope'] == scope_for(inputs['suite']) and inputs['manifest_sha256'] == kani.sha(MANIFEST)
        and inputs['sourceFragments'] == [hashlib.sha256(item.encode()).hexdigest() for item in fragments],
        'scope/fragment/manifest binding changed')
    require(inputs['command'] == expected_command(output, inputs['suite']) and inputs['cwd'] == str(ROOT)
        and inputs['execution_profile']==execution_profile(inputs['suite']),
        'recorded command/profile changed')
    require(inputs['environment'] == recorded_environment(output), 'recorded environment/profile changed')
    verify_stage(output, inputs['suite'])
    kani.kani_install.verify(inputs['toolIdentity'], kani.TEMP)
    kani.validate_diagnostics((output / 'run.log').read_text())
    process = json.loads((output / 'process.json').read_text())
    require(process['cwd']==str(ROOT) and process['command'] == inputs['command'] and process['child_exit_code'] == record['child_exit_code'],
        'actual process differs')
    if record['kind']=='research':
        summary=json.loads((output/'result.json').read_text())['verification_results']['summary']
        require(inputs['suite'].endswith('-research') and summary==record['summary'],'research diagnostic changed')
        return {'status':'EXPERIMENTAL_UNQUALIFIED','summary':summary}
    summary = validate_report(json.loads((output / 'result.json').read_text()), inputs['suite'],
        record['child_exit_code'], tomllib.loads(MANIFEST.read_text()))
    require(summary == record['summary'], 'recorded summary differs from original report')
    return summary


def native_source():
    source,fragments=context()
    source+='\ninclude!('+json.dumps(str(PROOFS/'kani/support.rs'))+');\n'
    source+='mod native {use super::*;include!('+json.dumps(str(PROOFS/'native/main.rs'))+');}\n'
    source+='fn main(){native::run();}\n'
    return source,fragments


def native_tools(compiler):
    root=Path(compiler['path']).parent.parent
    paths=[*sorted((root/'lib').glob('*.so')),*sorted((root/'lib/rustlib'/kani.PIN['target']/'lib').iterdir())]
    require(paths and all(run_receipt.regular(path) for path in paths),'native sysroot input missing')
    return {str(path):kani.sha(path) for path in paths}


def native_profile(output,compiler):
    # Use the supplied SDK helper only as a read-only compiler/import readiness
    # gate. Actual compiler/case children receive this independently fixed map.
    _,imports=lower.native_sdk.native_environment(output,Path(compiler['path']))
    env=base_environment(Path(compiler['path']).parent)
    env.update(RUSTC=compiler['path'],CARGO_HOME=str((kani.TEMP/'product-cargo-home').resolve()),
        CARGO_TARGET_DIR=str(output/'target'),TMPDIR=str(output/'temp'),CARGO_NET_OFFLINE='true',
        CARGO_BUILD_JOBS='1',RUSTFLAGS='-Cpanic=unwind',CARGO_BUILD_TARGET=kani.PIN['target'],
        CARGO_UNSTABLE_CHECKSUM_FRESHNESS='true',CARGO_BUILD_FINGERPRINT='content')
    return env,imports


def native_command(output,compiler):
    return [compiler['path'],'--edition=2024','--target',kani.PIN['target'],'-Cpanic=unwind',
        '--check-cfg','cfg(kani)',str(output/'main.rs'),'-o',str(output/'witness')]


def native_cases(output):
    selected=[('convert',value,key) for value in (0,1,255) for key in (0,255)]
    selected += [('index',0,key) for key in (0,1,255)]
    selected += [('retire',value,0) for value in (0,1,255)]
    return [{'name':mode+'-'+str(value)+'-'+str(key),
        'command':[str(output/'witness'),mode,str(value),str(key)],'cwd':str(ROOT),'child_exit_code':0}
        for mode,value,key in selected]


NATIVE_SCOPE=('Finite pinned production-compiler native comparison: unprojected actual Context.convert with '
    'one populated ChildMap, actual post-owner index tail, and original dynamic pending target retirement; '
    'Global-as-Nyxus retained-directory model, explicit partial ownership boundaries, no native Core/Nyxus/Wasm/IC '
    'or formal/full-frame theorem.')


def native():
    checkout=run_receipt.checkout(ROOT);before=snapshot(sources());output=directory('native');(output/'temp').mkdir()
    compiler=lower.native_witness.compiler_identity()
    env,imports=native_profile(output,compiler)
    require(run_receipt.checkout(ROOT)==checkout,'checkout changed during native authentication')
    source,fragments=native_source();(output/'main.rs').write_text(source)
    command=native_command(output,compiler)
    receipt=run_receipt.write(ROOT,output,{**checkout,'sources':before,'staged':{'main.rs':kani.sha(output/'main.rs')},
        'compiler':compiler,'compiler_inputs':native_tools(compiler),'environment':environment_identity(env),
        'imports':imports,'command':command,'cwd':str(ROOT),'scope':NATIVE_SCOPE,
        'execution_profile':{'target':kani.PIN['target'],'compile_timeout_seconds':120,'case_timeout_seconds':30,'dispatch':'original dynamic'},
        'sourceFragments':[hashlib.sha256(item.encode()).hexdigest() for item in fragments]})
    print('Nested conversion native',output,flush=True)
    with (output/'compile.stdout').open('w') as stdout,(output/'compile.stderr').open('w') as stderr:
        built=subprocess.run(command,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=120)
    process={'compile_command':command,'cwd':str(ROOT),'compile_exit_code':built.returncode,'cases':[]}
    (output/'process.json').write_text(json.dumps(process,indent=2)+'\n')
    receipt.verify();require(snapshot(sources())==before,'native input changed')
    require(built.returncode==0,'native compilation failed')
    binary=lower.native_witness.executable_hash(output/'witness')
    for case in native_cases(output):
        with (output/(case['name']+'.stdout')).open('w') as stdout,(output/(case['name']+'.stderr')).open('w') as stderr:
            ran=subprocess.run(case['command'],cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=30)
        actual={**case,'child_exit_code':ran.returncode};process['cases'].append(actual)
        (output/'process.json').write_text(json.dumps(process,indent=2)+'\n')
        require(ran.returncode==0 and (output/(case['name']+'.stdout')).read_text()=='NESTED_CONVERSION_NATIVE_OK\n'
            and not (output/(case['name']+'.stderr')).read_text(),'native case failed: '+case['name'])
    receipt.verify();require(snapshot(sources())==before,'native input changed')
    digest=seal(output,{'kind':'native','compiler':compiler,'binary_sha256':binary,'process':process})
    reconsume(output,digest)
    print('NESTED_CONVERSION_NATIVE_PASS',output,digest,flush=True)
    return output,digest


def audit_native(output,record,inputs):
    compiler=lower.native_witness.compiler_identity();env,imports=native_profile(output,compiler)
    require(record['compiler']==inputs['compiler']==compiler and inputs['compiler_inputs']==native_tools(compiler),
        'native compiler/sysroot changed')
    require(inputs['environment']==environment_identity(env) and inputs['imports']==imports,'native complete environment/import changed')
    source,fragments=native_source()
    require((output/'main.rs').read_text()==source and inputs['scope']==NATIVE_SCOPE
        and inputs['sourceFragments']==[hashlib.sha256(item.encode()).hexdigest() for item in fragments],
        'native canonical source/scope changed')
    command=native_command(output,compiler)
    require(inputs['command']==command and inputs['cwd']==str(ROOT) and inputs['execution_profile']=={'target':kani.PIN['target'],'compile_timeout_seconds':120,'case_timeout_seconds':30,'dispatch':'original dynamic'},'native command/cwd/profile changed')
    process=json.loads((output/'process.json').read_text())
    require(process==record['process']=={'compile_command':command,'cwd':str(ROOT),'compile_exit_code':0,
        'cases':native_cases(output)},'native actual process/case inventory changed')
    lower.native_witness.executable_hash(output/'witness',record['binary_sha256'])
    for case in process['cases']:
        require((output/(case['name']+'.stdout')).read_text()=='NESTED_CONVERSION_NATIVE_OK\n'
            and not (output/(case['name']+'.stderr')).read_text(),'native case diagnostic changed')
    return {'native_cases':len(process['cases']),'compile_exit_code':0}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', *CONTROLS, 'audit', 'native', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.nested-conversion.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'audit needs output and seal')
            print('NESTED_CONVERSION_AUDIT_PASS', reconsume(args.output, args.seal_sha256))
            return
        outputs = []
        if args.suite=='native':
            native();return
        if args.suite in ('all',*CONTROLS):
            for kind in CONTROLS if args.suite=='all' else (args.suite,):outputs.append(body_control(kind))
        selected = [suite for suite in SUITES if not suite.endswith('-research')]
        for suite in selected if args.suite == 'all' else ((args.suite,) if args.suite in SUITES else ()):
            outputs.append(run(suite))
        if args.suite=='all':outputs.append(native())
        print(json.dumps([{'output': str(path), 'seal_sha256': value} for path, value in outputs], indent=2))


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, subprocess.TimeoutExpired, BlockingIOError, ValueError, KeyError) as error:
        print('Nested conversion refused:', error, file=sys.stderr)
        sys.exit(1)
