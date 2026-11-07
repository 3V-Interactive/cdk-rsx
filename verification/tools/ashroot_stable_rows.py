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
import kani
import run_receipt
import generated_owners as lower
from provider_resource import complete_item
ROOT = kani.ROOT
SDK = lower.SDK
ASH = ROOT / 'ashroot'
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
        methods.append(specialize(original,name));fragments.append(original)
    for name in ('edit_with','remove_with'):
        original=complete_item(defaults,'    fn '+name);methods.append(specialize(original,name));fragments.append(original)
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


def sources():
    return list(dict.fromkeys([*lower.sources(),STABLE,BACKEND,Path(__file__),MANIFEST,
        *sorted(p for p in PROOFS.rglob('*') if p.is_file())]))


def staged(suite):
    source,fragments=context()
    source+='\ninclude!('+json.dumps(str(PROOFS/'kani/protocols.rs'))+');\n'
    source+='\n#[cfg(kani)]mod proofs{use super::*;include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');}\nfn main(){}\n'
    return {'main.rs':source.encode()},fragments


def body_files():
    files,_=staged('replace')
    files['main.rs']=replace_once(files['main.rs'].decode(),'cdk_rsx_collections::hylix::retire(old);','drop(old);').encode()
    return files


def expected_command(output, suite):
    return list(map(str, [kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target',
        '-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json',
        '--harness','proofs::'+SUITES[suite][1]]))


def body_control():
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    output = directory('flush-body')
    files = body_files()
    for name, contents in files.items(): (output/name).write_bytes(contents)
    files = {name:kani.sha(output/name) for name in files}
    require(run_receipt.checkout(ROOT)==checkout,'checkout changed before body admission')
    receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':files,'control':'resealed actual displaced-owner retirement'})
    try:
        verify_stage(output,'replace')
    except RuntimeError as error:
        require(str(error)=='Ashroot stable rows: exact selected source changed','unrelated body rejection')
        receipt.verify()
        require(snapshot(paths)==before,'body input changed')
        digest=seal(output,{'kind':'body','suite':'replace','status':'EXPECTED_SOURCE_REJECTION'})
        print('ASHROOT_STABLE_ROWS_BODY_REJECTION',output,digest,flush=True)
        return output,digest
    raise RuntimeError('changed cache flush body admitted')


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
    manifest = tomllib.loads(MANIFEST.read_text())
    key = 'ashroot-stable-rows-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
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
        require(record['suite'] == 'replace' and record['status'] == 'EXPECTED_SOURCE_REJECTION'
            and inputs['control'] == 'resealed actual displaced-owner retirement', 'body metadata changed')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
            for name, contents in body_files().items()), 'body is not exact designated retirement mutation')
        try:
            verify_stage(output, record['suite'])
        except RuntimeError as error:
            require(str(error) == 'Ashroot stable rows: exact selected source changed', 'wrong body rejection')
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
        record['child_exit_code'], tomllib.loads(MANIFEST.read_text()))
    require(summary == record['summary'], 'recorded summary differs from original report')
    return summary

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'body', 'audit', *SUITES), nargs='?', default='all')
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
        if args.suite in ('all', 'body'): outputs.append(body_control())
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
