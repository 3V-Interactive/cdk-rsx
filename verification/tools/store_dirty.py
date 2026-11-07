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
SCOPES={'flush':'Actual true miss/public Write edit/native guard Drop followed by exact Buffered.flush body with caller Storage entry and repeated clean flush; no finish loop/provider TLS; unwind4, observer7, memcmp36.', 'guard':'Actual new decoder/get/publication/dirty write/read guard chain, mutation and native/cached borrow refusal, natural guard Drop; unwind4, observer7, checked32-byte memcmp36.'}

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


def sources():
    return list(dict.fromkeys([Path(__file__),MANIFEST,ROOT/'verification/proofs/store-children/kani/allocator.rs',*lower.sources(), SDK/'cdk-rsx-engine-hylix/src/codec.rs',
        *sorted(path for path in PROOFS.rglob('*') if path.is_file())]))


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
    output = directory('flush-body')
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
    raise RuntimeError('changed cache flush body admitted')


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
        require(record['suite'] == 'pilot' and record['status'] == 'EXPECTED_SOURCE_REJECTION'
            and inputs['control'] == 'resealed actual guard dirty publication', 'body metadata changed')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
            for name, contents in body_files().items()), 'body is not exact designated cache-flush mutation')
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

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'body', 'audit', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.store-dirty.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'audit needs output and seal')
            print('STORE_DIRTY_AUDIT_PASS', reconsume(args.output, args.seal_sha256))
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
        print('Store dirty refused:',error,file=sys.stderr)
        sys.exit(1)
