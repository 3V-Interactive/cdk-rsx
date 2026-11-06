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
import store_conversion as lower
from provider_resource import complete_item
ROOT = kani.ROOT
SDK = lower.SDK
STORE = lower.STORE
PROOFS = ROOT / 'verification/proofs/store-records'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {'pipeline-research': ('positive.rs', 'actual_boxed_cache_survives_growth_and_loan_refusal'),
    'lifecycle-research': ('positive.rs', 'actual_seeded_cache_growth_take_and_finish'),
    'pilot': ('positive.rs', 'actual_publication_and_cached_lookup_survive_growth'),
    'take': ('positive.rs', 'actual_take_moves_exact_owner_and_preserves_neighbor'),
    'finish-research': ('positive.rs', 'actual_clean_finish_drops_snapshots_without_writeback'),
    'cleanup': ('positive.rs', 'actual_post_flush_cleanup_releases_owned_snapshots'),
    'flush': ('positive.rs', 'actual_buffered_flush_publishes_exact_row'),
    'transfer': ('positive.rs', 'actual_record_transfer_removes_old_cache_before_reuse'),
    'retire': ('positive.rs', 'actual_record_retirement_releases_nested_owner_once'),
    'any': ('positive.rs', 'actual_buffered_any_roundtrip_preserves_row'),
    'move-negative': ('negative.rs', 'negative_table_growth_moves_cached_pointee'),
    'dirty-negative': ('negative.rs', 'negative_successful_flush_keeps_dirty_snapshot'),
    'reuse-negative': ('negative.rs', 'negative_transferred_record_allocation_survives_reuse')}
NEGATIVES = {'move-negative': 'NEGATIVE_CONTROL_STORE_RECORD_MOVE',
    'dirty-negative': 'NEGATIVE_CONTROL_STORE_RECORD_DIRTY',
    'reuse-negative': 'NEGATIVE_CONTROL_STORE_RECORD_REUSE'}
SCOPE = ('native64 actual selected Store decoded-record source with ordinary Global/std/Any/TypeId/RefCell/Box/Vec '
    'and compiler/verifier models as leaves; one concrete inert-Drop two-byte Row, unique valid Block identities '
    'and lawful pure codec/nested ownership are supplied; no general codec/type/history, Nyxus/Wasm/IC authority, '
    'public module admission/guards, native Core, Context natural Drop or complete Context finish theorem. ')
SCOPES = {
    'any': 'Actual BufferedValue borrowed/owning Any downcasts preserve one Box and its scalar Row; unwind16.',
    'pilot': 'Actual get decoded-publication suffix and cached-hit prefix, supplied decoded values/record liveness; '
        'two distinct keys, reserve capacity1 then actual Vec growth; miss/decode continuation excluded; unwind4.',
    'take': 'Actual complete FrameRecords.take with actual boxed prestate from decoded-publication suffix; '
        'two distinct keys and native-record pin/liveness supplied; borrow refusal, exact removal/move and neighbor; unwind4.',
    'cleanup': 'Actual post-flush FrameRecords.finish cleanup suffix only; prior successful flush loop supplied; '
        'one actual boxed snapshot, no provider/public finish composition; unwind4.',
    'flush': 'Actual Buffered.flush except its with_storage write callback receives caller-owned exclusive Storage directly; '
        'actual with_encoded/Row codec, four checked initialized two-byte slots, symbolic dirty flag, one neighbor; '
        'provider TLS excluded; unwind5.',
    'transfer': 'Actual take_buffered/with_current under borrowed actual retained-directory Context/Active; '
        'actual Record.into_value except exclusive Storage callback is directly supplied; supplied unique descriptor '
        'owns initialized codec bytes, dirty decoded-publication suffix supplies current snapshot; '
        'one nested block, one neighbor, four checked initialized slots; actual empty FrameRecords.finish after take '
        'then same-offset fresh-generation reuse; natural Context Drop/pending drain and provider TLS excluded; unwind5.',
    'retire': 'Actual take_buffered/with_current under borrowed actual retained-directory Context/Active; '
        'actual Record.Drop body except exclusive Storage callback is directly supplied; caller retains descriptor '
        'in ManuallyDrop and never reuses it after retirement; supplied unique initialized record/nested ownership, '
        'decoded-publication suffix supplies cached Row; four checked slots, one neighbor; cached path only; '
        'natural Context Drop/pending drain/provider TLS excluded; unwind5.',
    'pipeline-research': 'Unqualified whole get/provider/Record.new/Context.finish pilot; two records/four slots, unwind16.',
    'lifecycle-research': 'Unqualified publication/full get/take/finish lifecycle; two records, unwind16.',
    'finish-research': 'Unqualified complete clean one-entry FrameRecords.finish/provider path, unwind4.',
}
SCOPES['move-negative'] = SCOPES['pilot'] + ' Exact false moving-address assertion; shared positive helper.'
SCOPES['dirty-negative'] = SCOPES['flush'] + ' Exact false dirty-after-flush assertion; shared positive helper.'
SCOPES['reuse-negative'] = SCOPES['transfer'] + ' Exact false old-block-survival assertion; shared positive helper.'


def scope_for(suite):
    return SCOPE + SCOPES[suite]



def context():
    source, fragments = lower.context()
    engine_root = SDK / 'cdk-rsx-engine-hylix/src'
    error = (SDK / 'cdk-rsx-platform/src/memory/error.rs').read_text()
    arena = (engine_root / 'arena.rs').read_text()
    codec = (engine_root / 'codec.rs').read_text()
    engine_context = (engine_root / 'context.rs').read_text()
    pieces = [complete_item(error, '#[derive(Debug, Clone, PartialEq, Eq)]\npub enum MemoryError'),
        'pub use MemoryError as Error; pub type Result<T> = std::result::Result<T,Error>;',
        complete_item(arena, '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Block'),
        complete_item(arena, 'impl Block {'), complete_item(arena, 'pub trait Storage {'),
        complete_item(codec, 'pub trait Codec: Sized'), complete_item(codec, "pub unsafe trait HylixValue: Codec + 'static"),
        complete_item(codec, 'pub fn encode<T: Codec>'), complete_item(codec, 'pub fn with_encoded<T: Codec, R>'),
        complete_item(codec, 'pub fn read_value<T: Codec>')]
    original = 'use crate::{Error, Result, Storage};'
    relocated = replace_once(engine_context, original, 'use super::{Error, Result, Storage};')
    fragments += pieces + [engine_context]
    engine = 'mod cdk_rsx_engine_hylix {\n' + '\n'.join(pieces)
    engine += '\npub(crate) fn fixture_block(offset:u64,generation:u64)->Block {Block{offset,generation}}\n'
    engine += 'mod context {\n' + relocated + '\n}\npub use context::{using,using_read,with_storage,with_storage_read,check_no_loans};\n}\n'
    source = replace_once(source, complete_item(source, 'mod cdk_rsx_engine_hylix {'), engine)
    original_records = (STORE / 'hylix.rs').read_text()
    records = [complete_item(original_records, anchor) for anchor in (
        'fn failure(', '#[derive(Default)]\npub(crate) struct FrameRecords', 'struct FrameEntry {',
        'trait BufferedValue {', 'struct Buffered<T:', 'impl<T: HylixValue> BufferedValue for Buffered<T>',
        'impl FrameRecords {', 'fn take_buffered<T:', '#[repr(C)]\npub struct Record<T:',
        'impl<T: HylixValue> Record<T>', 'impl<T: HylixValue> Drop for Record<T>', 'fn load<T: Codec>')]
    fragments += records
    get = complete_item(complete_item(original_records, 'impl FrameRecords {'), 'fn get<T: HylixValue>')
    decoded = '        let value = with_storage_read(|storage| load(storage, block)).map_err(failure)?;\n'
    require(get.count(decoded) == 1, 'actual decoded publication seam changed')
    tail = get[get.index(decoded) + len(decoded):get.rfind('}')]
    publication = 'fn selected_publish_decoded<T:HylixValue>(&self,block:Block,value:T)->Result<&Buffered<T>> {\n' + tail + '}'
    cached = get[get.index('{') + 1:get.index(decoded)]
    hit = 'fn selected_cached<T:HylixValue>(&self,block:Block)->Result<Option<&Buffered<T>>> {\n' + cached.replace('return Ok(unsafe { &*pointer });','return Ok(Some(unsafe { &*pointer }));') + '        Ok(None)\n}'
    finish = complete_item(complete_item(original_records, 'impl FrameRecords {'), 'pub(crate) fn finish(')
    cleanup = finish[finish.index('        // Drop transient snapshots'):finish.rfind('}')]
    cleanup = 'fn selected_post_flush_cleanup(&self)->Result<()> {\n' + cleanup + '}'
    buffered = complete_item(original_records, 'impl<T: HylixValue> BufferedValue for Buffered<T>')
    flush = complete_item(buffered, 'fn flush(')
    flush_in = replace_once(flush, 'fn flush(&self, block: Block)',
        'fn selected_flush_in(&self, block: Block, storage: &mut dyn Storage)')
    flush_in = replace_once(flush_in, 'with_storage(|storage| storage.write(block, 0, bytes))',
        'storage.write(block, 0, bytes)')
    record_impl = complete_item(original_records, 'impl<T: HylixValue> Record<T>')
    into_value = complete_item(record_impl, 'pub fn into_value(')
    into_in = replace_once(into_value, 'pub fn into_value(self)',
        'fn selected_into_value_in(self, storage: &mut dyn Storage)')
    into_in = replace_once(into_in, 'with_storage(|storage| {', '(|storage: &mut dyn Storage| {')
    into_in = replace_once(into_in, '        })\n        .map_err(failure)', '        })(storage)\n        .map_err(failure)')
    drop_impl = complete_item(original_records, 'impl<T: HylixValue> Drop for Record<T>')
    retire = complete_item(drop_impl, 'fn drop(')
    retire_in = replace_once(retire, 'fn drop(&mut self)',
        'fn selected_retire_in(&mut self, storage: &mut dyn Storage)')
    retire_in = replace_once(retire_in, 'with_storage(|storage| {', '(|storage: &mut dyn Storage| {')
    retire_in = replace_once(retire_in, '        })\n        .unwrap_or_else', '        })(storage)\n        .unwrap_or_else')
    fragments += [get, tail, cached, finish, cleanup, flush, into_value, retire]
    module = 'mod hylix { use super::*; use cdk_rsx_engine_hylix::{Block,Codec,HylixValue,Storage,with_storage,with_storage_read}; use std::{any::{Any,TypeId},mem::ManuallyDrop};\n'
    module += '\n'.join(records) + '\nimpl FrameRecords {\n' + publication + '\n' + hit + '\n' + cleanup + '\n}\nimpl<T:HylixValue> Buffered<T> {\n' + flush_in + '\n}\nimpl<T:HylixValue> Record<T> {\n' + into_in + '\n' + retire_in + '\n}\ninclude!(' + json.dumps(str(PROOFS/'kani/cache.rs')) + ');\n}\n'
    source = replace_once(source, complete_item(source, 'mod hylix {'), module)
    anchor = 'include!(' + json.dumps(str(lower.PROOFS/'kani/carrier.rs')) + ');'
    source = replace_once(source, anchor, 'include!(' + json.dumps(str(PROOFS/'kani/scope.rs')) + ');')
    return source, fragments


def sources():
    return list(dict.fromkeys([*lower.sources(), SDK/'cdk-rsx-engine-hylix/src/codec.rs',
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
    files, _ = staged('pilot')
    files['main.rs'] = replace_once(files['main.rs'].decode(),
        '                entry.value.flush(entry.block)?;', '                // mutation: cache flush omitted').encode()
    return files


def expected_command(output, suite):
    return list(map(str, [kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target',
        '-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json',
        '--harness','hylix::proofs::'+SUITES[suite][1]]))


def body_control():
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    output = directory('flush-body')
    files = body_files()
    for name, contents in files.items(): (output/name).write_bytes(contents)
    files = {name:kani.sha(output/name) for name in files}
    require(run_receipt.checkout(ROOT)==checkout,'checkout changed before body admission')
    receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':files,'control':'resealed actual cache flush'})
    try:
        verify_stage(output,'pilot')
    except RuntimeError as error:
        require(str(error)=='Store records: exact selected source changed','unrelated body rejection')
        receipt.verify()
        require(snapshot(paths)==before,'body input changed')
        digest=seal(output,{'kind':'body','suite':'pilot','status':'EXPECTED_SOURCE_REJECTION'})
        print('STORE_RECORDS_BODY_REJECTION',output,digest,flush=True)
        return output,digest
    raise RuntimeError('changed cache flush body admitted')


def require(ok, message):
    kani.require(ok, 'Store records: ' + message)

def register():
    for suite, (_, name) in SUITES.items():
        kani.EXPECTED_HARNESSES['store-records-' + suite] = {'hylix::proofs::' + name}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['store-records-' + suite] = marker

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
    key = 'store-records-' + suite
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
    output = kani.TEMP / ('store-records-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output

def seal(output, record):
    require(not (output / 'completed.json').exists(), 'completion already exists')
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in output.iterdir() if path.is_file()}
    (output / 'completed.json').write_text(json.dumps({**record, 'artifacts': artifacts}, indent=2) + '\n')
    return kani.sha(output / 'completed.json')

def recorded_environment():
    return {'CARGO_HOME': str(kani.TEMP / 'store-records-kani-cargo-home'),
        'RUSTFLAGS': '--edition=2024 -A dead_code --check-cfg=cfg(test)',
        'RUSTUP_HOME': str(kani.TEMP / 'rustup'), 'RUSTUP_TOOLCHAIN': kani.PIN['rust_toolchain'],
        'RUSTUP_AUTO_INSTALL': '0', 'CARGO_BUILD_JOBS': '1'}

def run(suite):
    register()
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    manifest = tomllib.loads(MANIFEST.read_text())
    key = 'store-records-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed during authentication')
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = kani.environment()
    env.update(recorded_environment())
    command = expected_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments], 'scope': scope_for(suite),
        'suite': suite, 'command': command, 'manifest_sha256': kani.sha(MANIFEST),
        'environment': {name: env[name] for name in recorded_environment()}})
    print('Store records', suite, output, flush=True)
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
            and inputs['control'] == 'resealed actual cache flush', 'body metadata changed')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
            for name, contents in body_files().items()), 'body is not exact designated cache-flush mutation')
        try:
            verify_stage(output, record['suite'])
        except RuntimeError as error:
            require(str(error) == 'Store records: exact selected source changed', 'wrong body rejection')
            return record
        raise RuntimeError('body control was admitted')
    require(record['kind'] == 'kani', 'unknown completion kind')
    register()
    key = 'store-records-' + inputs['suite']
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
    with (kani.TEMP / '.store-records.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'audit needs output and seal')
            print('STORE_RECORDS_AUDIT_PASS', reconsume(args.output, args.seal_sha256))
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
        print('Store records refused:',error,file=sys.stderr)
        sys.exit(1)
