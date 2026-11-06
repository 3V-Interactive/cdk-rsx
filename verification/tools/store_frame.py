#!/usr/bin/env python3
"""Actual Store bind checks and supplied typed-cell loan bodies, with explicit seams."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import subprocess
import sys
import tomllib
import uuid

import kani
import native_witness
import run_receipt
import stable_authority
import store_bindings as metadata
from provider_resource import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/store-frame'
MANIFEST = Path(__file__).with_suffix('.toml')
DATA = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-engine-nyxus/src/data.rs'
CHILDREN = metadata.LIB.with_name('children.rs')
SUITES = {
    'controls': ('controls.rs', ('actual_context_active_and_loan_controls_from_real_core',)),
}
NEGATIVES = {
    'context-negative': ('negative_other_store_can_enter_during_active_context', 'NEGATIVE_CONTROL_STORE_FRAME_CONTEXT'),
    'loan-negative': ('negative_forgotten_loan_passes_fence', 'NEGATIVE_CONTROL_STORE_FRAME_LOAN'),
}
for label, (name, _) in NEGATIVES.items(): SUITES[label] = ('negative.rs', (name,))
SCOPE = ('native64 bounded exact Context construction/Active enter+drop/Loan counter+drop/no_loans; '
         'actual Core/Store constructors and real FrameRecords types; checked constructor facts; Context/Core resources retained at theorem end; '
         'Global substitutes Nyxus allocation; no formal epoch resolution, execute_read/write completion, finish/retire, public entry, typed guard '
         'integration, Scope::create/destructor registration, complete conversion, nonempty Hylix, allocator/containment, nonunit tree, Wasm, ABI '
         'or IC theorem; complete source bodies retained for audit; separate finite full-SDK native complement')


def register():
    for suite, (_, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['store-frame-' + suite] = {'proofs::cases::' + name for name in names}
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['store-frame-' + suite] = marker


def require(ok, message):
    kani.require(ok, 'Store frame: ' + message)


def line(source, text):
    require(source.splitlines().count(text) == 1, 'source declaration changed: ' + text)
    return text


def context():
    lib, backend, scope = metadata.LIB.read_text(), metadata.BACKEND.read_text(), metadata.SCOPE.read_text()
    engine = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-engine-hylix/src'
    hylix = metadata.LIB.with_name('hylix.rs').read_text()
    fragments = []
    def take(source, anchor):
        item = complete_item(source, anchor)
        fragments.append(item)
        return item
    declarations = [take(lib, '#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Error'),
        take(lib, '#[repr(C)]\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]\npub struct Identity'),
        take(lib, 'impl Identity {'), take(DATA.read_text(), "pub unsafe trait NyxusData: 'static"),
        take(CHILDREN.read_text(), "pub unsafe trait ModuleChildren: Default + 'static"),
        take(CHILDREN.read_text(), 'unsafe impl ModuleChildren for ()'),
        take(lib, "pub unsafe trait ModuleMemory: Sized + 'static"),
        line(lib, 'pub struct MemoryKey<M: ModuleMemory>(PhantomData<fn() -> M>);'),
        take(lib, 'impl<M: ModuleMemory> MemoryKey<M>'),
        take(lib, '#[repr(C)]\npub struct PhysicalCell<D: NyxusData, C: ModuleChildren>'),
        line(lib, 'pub type PhysicalModule<M> = PhysicalCell<<M as ModuleMemory>::Data, <M as ModuleMemory>::Children>;')]
    for anchor in ('pub struct ModuleRef<M: ModuleMemory>', 'impl<M: ModuleMemory> Copy for ModuleRef<M>',
        'impl<M: ModuleMemory> Clone for ModuleRef<M>', 'impl<M: ModuleMemory> ModuleRef<M>',
        "pub struct Data<'a, T>", "enum DataValue<'a, T>", "impl<T> Deref for Data<'_, T>",
        "impl<T> Drop for Data<'_, T>", "pub struct DataMut<'a, T>", "impl<T> Deref for DataMut<'_, T>",
        "impl<T> DerefMut for DataMut<'_, T>", "impl<T> Drop for DataMut<'_, T>",
        "pub struct Children<'a, T>", "impl<T> Deref for Children<'_, T>", "impl<T> Drop for Children<'_, T>",
        'pub struct Actor<M: ModuleMemory>', 'impl<M: ModuleMemory> Actor<M>', 'pub(crate) fn fatal('):
        declarations.append(take(lib, anchor))
    # Exact real Hylix resource types/context. This component constructs empty
    # FrameRecords and no provider; it contains no replacement fake frame type.
    error = (ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/memory/error.rs').read_text()
    arena = (engine / 'arena.rs').read_text()
    copy = take((engine / 'working_set.rs').read_text(), 'pub(crate) fn copy_chunks(')
    working = 'mod working_set { use super::cdk_rsx_engine_hylix::{Error,Result};\n' + copy + '}\n'
    engine_code = 'mod cdk_rsx_engine_hylix {\n' + error + '\npub use MemoryError as Error; pub type Result<T> = MemoryResult<T>;\n'
    engine_code += take(arena, '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Block')
    engine_code += take(arena, 'pub trait Storage {')
    engine_context = (engine / 'context.rs').read_text()
    fragments.append(engine_context)
    engine_code += '\nmod context { use super::{Error,Result,Storage};\n' + engine_context.split('\n', 1)[1] + '}\npub use context::{using,using_read,check_no_loans};\n}\n'
    frames = 'mod hylix { use super::*; use std::any::{Any,TypeId}; use cdk_rsx_engine_hylix::Block;\n'
    for anchor in ('#[derive(Default)]\npub(crate) struct FrameRecords', 'struct FrameEntry {', 'trait BufferedValue {'):
        frames += take(hylix, anchor) + '\n'
    frames += 'impl FrameRecords {\n' + take(complete_item(hylix, 'impl FrameRecords {'), 'pub(crate) fn finish(') + '}\ninclude!(' + json.dumps(str(PROOFS / 'kani/records_observations.rs')) + ');\n}\n'
    backend_code = 'mod backend { use super::*; use std::boxed::Box as NativeBox; use std::cell::{OnceCell,RefCell as HylixCell}; use std::{cell::{Cell,RefCell},collections::BTreeMap,rc::Rc};\n'
    backend_code += line(backend, 'type HylixStorage = OnceCell<HylixCell<NativeBox<dyn cdk_rsx_engine_hylix::Storage>>>;') + '\n'
    for name in ('VACANT','DETACHED','ATTACHED','ROOT','CONVERTING'):
        backend_code += line(backend, next(row for row in backend.splitlines() if row.startswith('pub(crate) const '+name+':'))) + '\n'
    for anchor in ('#[repr(C)]\n#[derive(Clone, Copy)]\n#[cfg_attr(test, derive(Debug, PartialEq, Eq))]\npub(crate) struct Slot',
        '#[repr(C)]\npub struct PhysicalDirectory', 'impl PhysicalDirectory {', 'struct Core {', 'impl Drop for Core {',
        '#[derive(Clone)]\npub struct Store', 'impl Default for Store {'):
        backend_code += take(backend, anchor) + '\n'
    backend_code += 'impl Store {\n'
    store_impl = complete_item(backend, 'impl Store {')
    for anchor in ('fn hylix(', 'fn hylix_read<R>', 'fn hylix_write<R>', 'pub(crate) fn healthy(',
        'pub(crate) fn conversion_guard(', 'pub(crate) fn directory<R>', 'pub(crate) fn root(',
        'pub(crate) fn set_root(', 'pub(crate) fn slot(', 'pub(crate) fn resolve_bound(',
        'pub(crate) fn update(', 'pub(crate) fn insert<M:', 'pub(crate) fn register_destructor<M:',
        'pub(crate) fn remove(', 'pub fn install<M:', 'pub fn read<R>', 'pub fn with<R>', 'pub(crate) fn upgrade_root<M:'):
        backend_code += take(store_impl, anchor) + '\n'
    backend_code += '}\n'
    for anchor in ("pub(crate) struct ConversionGuard<'a>", "impl Drop for ConversionGuard<'_>", 'pub(crate) unsafe fn destroy<M:'):
        backend_code += take(backend, anchor) + '\n'
    adapter_source, _ = metadata.context()
    adapter = complete_item(adapter_source, 'fn metadata_insert(').replace('fn metadata_insert(', 'pub(crate) fn fixture_insert(')
    backend_code += adapter
    backend_code += 'include!(' + json.dumps(str(PROOFS / 'kani/backend_observations.rs')) + ');\n'
    backend_code += '}\nuse backend::{Store,PhysicalDirectory,Slot,fixture_insert};\n'
    scope_code = 'mod scope { use super::*; use crate::backend;\n'
    scope_code += take(scope, 'thread_local! {') + '\n'
    for anchor in ('pub(crate) struct Disposing(bool);',):
        scope_code += line(scope, anchor) + '\n'
    for anchor in ('impl Disposing {', 'impl Drop for Disposing {', "pub struct Context<'i>", 'struct Pending {'):
        scope_code += take(scope, anchor) + '\n'
    scope_code += "impl<'i> Context<'i> {\n"
    context_impl = complete_item(scope, "impl<'i> Context<'i>")
    for anchor in ('fn new(', 'pub(crate) fn read_only(', 'pub(crate) fn loan(', 'pub(crate) fn unloan(', 'fn no_loans(',
        'pub(crate) fn resolve<M:', 'fn same_scope<M:', 'fn finish(', 'pub(crate) fn make_root<M:',
        'fn convert<M:', 'pub(crate) fn convert_root<M:'):
        scope_code += take(context_impl, anchor) + '\n'
    scope_code += '}\n'
    scope_code += line(scope, 'struct Active;') + '\n'
    for anchor in ('fn release<M:', 'impl Active {', 'impl Drop for Active {', 'pub fn assert_quiescent(',
        'pub(crate) fn with_current<R>', 'mod sealed {'):
        scope_code += take(scope, anchor) + '\n'
    scope_code += line(scope, 'pub trait Access: sealed::Sealed {}') + '\n'
    for anchor in ("pub(crate) fn context<'a>", "pub struct Loan<'a>", "impl Drop for Loan<'_>", 'pub fn loan(',
        "pub struct ReadScope<'s>", "pub struct Scope<'s>", "impl sealed::Sealed for ReadScope<'_>",
        "impl sealed::Sealed for Scope<'_>"):
        scope_code += take(scope, anchor) + '\n'
    scope_code += line(scope, "impl Access for ReadScope<'_> {}") + '\n' + line(scope, "impl Access for Scope<'_> {}") + '\n'
    scope_code += take(scope, "impl<'s> Scope<'s>") + '\n'
    for anchor in ("pub struct Detached<'s, M:", "impl<M: ModuleMemory> Detached<'_, M>", "pub struct Upgrade<'s>",
        "impl<'s> Upgrade<'s>", 'pub(crate) fn execute_read<R>', 'pub(crate) fn execute_write<R>'):
        scope_code += take(scope, anchor) + '\n'
    scope_code += 'include!(' + json.dumps(str(PROOFS / 'kani/observations.rs')) + ');\n}\nuse scope::{Access,ReadScope,Scope,Detached,Upgrade};\n'
    prefix = '#![feature(allocator_api)]\n#![allow(dead_code)]\nuse std::alloc::Global as Nyxus; use std::{cell::{Cell,Ref,RefMut,RefCell},marker::PhantomData,ops::{Deref,DerefMut}}; type Result<T> = std::result::Result<T,Error>;\n'
    fixture = 'struct M; unsafe impl NyxusData for u64 {const __NYXUS_POLICY:[u8;32]=[0;32];} unsafe impl ModuleMemory for M {type Data=u64;type Children=();const CONTRACT:[u8;32]=[1;32];fn physical_contract()->[u8;32]{[2;32]}}\n'
    epoch = complete_item(adapter_source, 'fn metadata_next_epoch(')
    fragments += [adapter, epoch]
    return prefix + '\n'.join(declarations) + fixture + engine_code + working + frames + backend_code + scope_code + epoch, fragments


def sources():
    helpers = [path for path in (ROOT / 'verification/tools').iterdir() if path.is_file() and path.suffix in ('.py', '.toml', '.nix', '.patch')]
    return list(dict.fromkeys([*metadata.sources(), DATA, CHILDREN, Path(__file__), MANIFEST,
        *helpers, *sorted(path for path in PROOFS.rglob('*') if path.is_file()),
        ROOT / 'cdk-rsx/ver1/rust-toolchain.toml',
        *sorted((ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-engine-hylix/src').rglob('*.rs')),
        ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/memory/error.rs']))


def staged(suite):
    prefix, fragments = context()
    tail = '\n#[cfg(kani)] mod proofs { use super::*; include!(' + json.dumps(str(PROOFS / 'kani/support.rs')) + '); mod cases { use super::*; include!(' + json.dumps(str(PROOFS / 'kani' / SUITES[suite][0])) + '); } }\nfn main(){}\n'
    return {'main.rs': (prefix + tail).encode()}, fragments


def stage(output, suite):
    files, fragments = staged(suite)
    for name, data in files.items():
        (output / name).write_bytes(data)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite):
    files, _ = staged(suite)
    require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data for name, data in files.items()),
            'exact selected source changed')


def directory(label):
    output = kani.TEMP / ('store-frame-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def validate_report(report, suite, code, manifest):
    key = 'store-frame-' + suite
    summary = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite][1]))
        designated = [item for rows in required.values() for item in rows if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks'] if check['status'] == 'Failure']
        require(len(designated) == 1 and len(failed) == 1 and kani.kani_obligations.check_identity(failed[0]) == designated[0],
                'negative failed away from designated source assertion')
    return summary


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def unchanged(paths, before, receipt, output, suite=None, tools=None):
    receipt.verify()
    require(snapshot(paths) == before, 'input changed')
    if suite is not None:
        verify_stage(output, suite)
    if tools is not None:
        kani.kani_install.verify(tools, kani.TEMP)


def run(suite):
    register()
    run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    raw_manifest = MANIFEST.read_bytes()
    require(hashlib.sha256(raw_manifest).hexdigest() == before[str(MANIFEST.relative_to(ROOT))], 'parsed manifest source differs')
    manifest = tomllib.loads(raw_manifest.decode())
    kani.kani_obligations.required('store-frame-' + suite, kani.EXPECTED_HARNESSES['store-frame-' + suite], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'store-frame-kani-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target', '-Z', 'unstable-options',
               '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(kani.EXPECTED_HARNESSES['store-frame-' + suite]):
        command += ['--harness', name]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(part.encode()).hexdigest() for part in fragments], 'scope': SCOPE,
        'suite': suite, 'command': list(map(str, command)), 'manifest_sha256': kani.sha(MANIFEST),
        'environment': {name: env[name] for name in ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')}})
    print('Store frame', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'child-exit.json').write_text(json.dumps({'child_exit_code': result.returncode}) + '\n')
    unchanged(paths, before, receipt, output, suite, tools)
    require(run_receipt.regular(output / 'result.json') and run_receipt.regular(output / 'run.log'), 'missing or linked formal output')
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    print(json.dumps({'suite': suite, 'summary': summary, 'status': kani.result_status('store-frame-' + suite),
                      'output': str(output), 'child_exit_code': result.returncode}), flush=True)
    return output


def native():
    run_receipt.checkout(ROOT)
    fixture = PROOFS / 'native'
    paths = stable_authority.native_inputs(fixture, sources())
    before = snapshot(paths)
    output = directory('native')
    project = output / 'project'
    project.mkdir()
    files = stable_authority.native_sources(fixture)
    for name, data in files.items():
        (project / name).write_bytes(data)
    staged_files = {'project/' + name: kani.sha(project / name) for name in files}
    compiler = native_witness.compiler_identity()
    cargo = (Path(compiler['path']).parent / 'cargo').resolve()
    cargo_sha = native_witness.executable_hash(cargo)
    env, environment_sources = stable_authority.native_environment(output, Path(compiler['path']))
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged_files, 'compiler': compiler,
        'cargo': {'path': str(cargo), 'sha256': cargo_sha}, 'environmentSources': environment_sources,
        'scope': 'complete actual SDK finite public Store install/typed guards/loan refusal/conversion native witness; symbolic contracts, not ABI/IC/formal Store qualification'})
    command = [str(cargo), 'metadata', '--manifest-path', str(project / 'Cargo.toml'), '--locked', '--offline', '--format-version', '1']
    meta = subprocess.run(command, cwd=project, env=env, capture_output=True, text=True, timeout=120)
    (output / 'metadata.stdout').write_text(meta.stdout)
    (output / 'metadata.stderr').write_text(meta.stderr)
    require(meta.returncode == 0, 'native locked metadata failed: ' + meta.stderr)
    graph = json.loads(meta.stdout)
    dependencies = stable_authority.dependency_snapshot(graph, project)
    (output / 'dependencies.json').write_text(json.dumps(dependencies, indent=2) + '\n')
    sealed = {name: kani.sha(output / name) for name in ('metadata.stdout', 'metadata.stderr', 'dependencies.json')}

    def verify():
        unchanged(paths, before, receipt, output)
        require(native_witness.compiler_identity() == compiler, 'native compiler changed')
        native_witness.executable_hash(cargo, cargo_sha)
        require(stable_authority.dependency_snapshot(graph, project) == dependencies, 'native dependencies changed')
        require(all(run_receipt.regular(Path(name)) and kani.sha(Path(name)) == digest
                    for name, digest in environment_sources.items()), 'native environment inputs changed')
        require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                    for name, digest in sealed.items()), 'native artifact changed')

    verify()
    command = [str(cargo), 'build', '--manifest-path', str(project / 'Cargo.toml'), '--locked', '--offline',
               '--target', kani.PIN['target'], '--bin', 'store-frame-witness']
    with (output / 'compile.stdout').open('w') as stdout, (output / 'compile.stderr').open('w') as stderr:
        built = subprocess.run(command, cwd=project, env=env, stdout=stdout, stderr=stderr, timeout=180)
    verify()
    require(built.returncode == 0, 'complete SDK native Store client compile failed')
    native_witness.creusot.require_no_fatal_diagnostics((output / 'compile.stderr').read_text(), ())
    artifact = output / 'target' / kani.PIN['target'] / 'debug/store-frame-witness'
    artifact_sha = native_witness.executable_hash(artifact)
    sealed[str(artifact.relative_to(output))] = artifact_sha
    exits = {'metadata': meta.returncode, 'build': built.returncode}
    for mode in ('positive', 'forgotten-guard', 'stale-binding'):
        with (output / (mode + '.stdout')).open('w') as stdout, (output / (mode + '.stderr')).open('w') as stderr:
            ran = subprocess.run([str(artifact)] + ([] if mode == 'positive' else [mode]), cwd=project, env=env,
                                 stdout=stdout, stderr=stderr, timeout=30)
        verify()
        text, errors = (output / (mode + '.stdout')).read_text(), (output / (mode + '.stderr')).read_text()
        if mode == 'positive':
            require(ran.returncode == 0 and text == 'STORE_FRAME_NATIVE_OK\n' and not errors, 'native Store typed-loan witness failed')
        elif mode == 'forgotten-guard':
            require(ran.returncode == 101 and not text and errors.count('panicked at') == 1
                    and errors.count('Store invariant: Borrowed') == 1 and 'unreachable' not in errors,
                    'forgotten guard failed away from actual completion loan fence')
        else:
            expected_line = next(i for i, row in enumerate((project / 'main.rs').read_text().splitlines(), 1)
                                 if 'assert!(old.read(scope, &ROOT).is_ok()' in row)
            require(ran.returncode == 101 and not text and errors.count('panicked at') == 1
                    and errors.count('NEGATIVE_CONTROL_STORE_FRAME_STALE_BINDING') == 1
                    and 'unreachable' not in errors and ('main.rs:' + str(expected_line) + ':') in errors,
                    'stale binding negative failed away from its exact authored assertion')
        exits[mode] = ran.returncode
    command = command[:-2] + ['--bin', 'store-frame-query-write', '--message-format=json']
    query = subprocess.run(command, cwd=project, env=env, capture_output=True, text=True, timeout=120)
    (output / 'query.stdout').write_text(query.stdout)
    (output / 'query.stderr').write_text(query.stderr)
    verify()
    diagnostics = [json.loads(row)['message'] for row in query.stdout.splitlines()
                   if row.startswith('{') and json.loads(row).get('reason') == 'compiler-message'
                   and json.loads(row)['message']['level'] == 'error']
    expected_line = next(i for i, row in enumerate((project / 'query_write.rs').read_text().splitlines(), 1) if 'root.write(scope, &KEY)' in row)
    require(query.returncode == 101 and len(diagnostics) == 1 and diagnostics[0].get('code', {}).get('code') == 'E0308'
            and any(span['is_primary'] and Path(span['file_name']).name == 'query_write.rs' and span['line_start'] == expected_line
                    for span in diagnostics[0]['spans']), 'query-write compiler control failed elsewhere')
    exits['query-write'] = query.returncode
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in output.iterdir() if path.is_file()}
    artifacts[str(artifact.relative_to(output))] = artifact_sha
    record = {'checkout': native_witness.checkout_identity(), 'compiler': compiler, 'cargo': {'path': str(cargo), 'sha256': cargo_sha},
              'sources': before, 'artifacts': artifacts, 'dependencies': dependencies, 'exits': exits,
              'scope': 'finite complete SDK native Store typed-loan and conversion-refusal execution; no formal/ABI/IC theorem'}
    (output / 'native.json').write_text(json.dumps(record, indent=2) + '\n')
    require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest for name, digest in artifacts.items()), 'native final artifacts changed')
    print('STORE_FRAME_NATIVE_PASS', output, flush=True)
    return output


def body_control(kind):
    run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    output = directory(kind + '-body-control')
    files, _ = stage(output, 'controls')
    path = output / 'main.rs'
    source = path.read_text()
    anchor, old, new = {
        'active': ('impl Active {', 'if !active.get().is_null()', 'if active.get().is_null()'),
        'finish': ('pub(crate) fn execute_write<R>', 'cx.finish();', 'cx.no_loans().unwrap();'),
    }[kind]
    body = complete_item(source, anchor)
    require(body.count(old) == 1, 'body control anchor changed')
    path.write_text(source.replace(body, body.replace(old, new)))
    files['main.rs'] = kani.sha(path)  # Deliberately resealed adversarial staging.
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files,
        'scope': 'strict canonical source control, not a semantic proof', 'control': kind})
    try:
        verify_stage(output, 'controls')
    except RuntimeError as error:
        require(str(error) == 'Store frame: exact selected source changed', 'unrelated body rejection')
        unchanged(paths, before, receipt, output)
        print('EXPECTED_STORE_FRAME_' + kind.upper() + '_BODY_REJECTION', output, flush=True)
        return output
    raise RuntimeError('Changed Store frame body admitted')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', 'active-body', 'finish-body', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.store-frame.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all', 'native'): native()
        if args.suite in ('all', 'active-body'): body_control('active')
        if args.suite in ('all', 'finish-body'): body_control('finish')
        for suite in SUITES if args.suite == 'all' else (() if args.suite in ('native', 'active-body', 'finish-body') else (args.suite,)):
            run(suite)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Store frame refused:', error, file=sys.stderr)
        sys.exit(1)
