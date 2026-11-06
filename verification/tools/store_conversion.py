#!/usr/bin/env python3
"""Actual typed Store conversion seam and separate complete SDK native witnesses."""
from pathlib import Path
import argparse
import fcntl
import hashlib
import json
import re
import subprocess
import sys
import tomllib
import uuid

import kani
import native_witness
import run_receipt
import stable_authority
from provider_resource import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/store-conversion'
SDK = ROOT / 'cdk-rsx/ver1/crates'
STORE = SDK / 'cdk-rsx-store/src'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {
    'root': ('positive.rs', 'root_conversion_moves_same_payload_and_invalidates_source'),
    'detached': ('positive.rs', 'detached_conversion_rebinds_pending_destructor_before_error_finish'),
    'refusal': ('positive.rs', 'preconversion_refusals_preserve_owned_source'),
    'epoch-negative': ('negative.rs', 'negative_source_binding_survives_conversion'),
    'error-negative': ('negative.rs', 'negative_error_skips_target_retirement'),
}
NEGATIVES = {
    'epoch-negative': 'NEGATIVE_CONTROL_CONVERSION_OLD_BINDING',
    'error-negative': 'NEGATIVE_CONTROL_CONVERSION_ERR_ORPHAN',
}
SCOPE = ('finite native64 source-preserving execution of actual retained Store directory branch, '
         'actual Context/Active/convert/release and finish pending-retirement prefix with typed old/new PhysicalCell ownership, '
         'execute_write control statements under a borrowed actual Context retained after pending retirement; '
         'Global-as-Nyxus supplies native allocation and pointer semantics; native TLS Active and empty actual '
         'Hylix FrameRecords/check_no_loans; concrete u8 to u16 data with the same owned Box payload; '
         'root or detached owner, no children, one unrelated native Box value; no Nyxus allocator, Wasm ABI, '
         'record finalization/implicit Context Drop/full execute_write, native Core/destructor registry, general child graph, '
         'Hylix storage, IC rollback or all-system theorem. '
         'Complete SDK native witness separately checks nested child adoption/retirement, native destructor '
         'rebinding and fatal conversion quarantine; native quarantine is not rollback.')
NATIVE_MODES = {
    'positive': 'STORE_CONVERSION_NATIVE_POSITIVE',
    'ordinary-error': 'STORE_CONVERSION_NATIVE_ORDINARY_ERROR',
    'fatal-data': 'STORE_CONVERSION_NATIVE_FATAL_DATA',
    'fatal-child': 'STORE_CONVERSION_NATIVE_FATAL_CHILD',
    'destructor-negative': 'NEGATIVE_CONTROL_NATIVE_TARGET_DESTRUCTOR',
}


def require(ok, message):
    kani.require(ok, 'Store conversion: ' + message)


def register():
    for suite, (_, name) in SUITES.items():
        kani.EXPECTED_HARNESSES['store-conversion-' + suite] = {'proofs::' + name}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['store-conversion-' + suite] = marker


def replace_once(source, old, new):
    require(source.count(old) == 1, 'source specialization anchor changed: ' + old)
    return source.replace(old, new)


def context():
    lib, backend, scope, children, hylix = [(STORE / name).read_text() for name in
        ('lib.rs', 'backend.rs', 'scope.rs', 'children.rs', 'hylix.rs')]
    fragments = []

    def select(source, signature):
        item = complete_item(source, signature)
        fragments.append(item)
        return item

    declarations = [select(lib, '#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Error'),
        select((SDK / 'cdk-rsx-engine-nyxus/src/data.rs').read_text(), "pub unsafe trait NyxusData: 'static"),
        select(children, "pub unsafe trait ModuleChildren: Default + 'static"),
        select(children, 'unsafe impl ModuleChildren for ()'),
        select(lib, "pub unsafe trait ModuleMemory: Sized + 'static"),
        select(lib, 'impl<M: ModuleMemory> MemoryKey<M>'),
        select(lib, '#[repr(C)]\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]\npub struct Identity'),
        select(lib, 'impl Identity'),
        select(lib, '#[repr(C)]\npub struct PhysicalCell<D: NyxusData, C: ModuleChildren>')]
    for line in ('pub type Result<T> = std::result::Result<T, Error>;',
                 'pub struct MemoryKey<M: ModuleMemory>(PhantomData<fn() -> M>);',
                 'pub type PhysicalModule<M> = PhysicalCell<<M as ModuleMemory>::Data, <M as ModuleMemory>::Children>;'):
        require(lib.splitlines().count(line) == 1, 'type declaration changed')
        declarations.append(line)
        fragments.append(line)
    for signature in ('pub struct ModuleRef<M: ModuleMemory>', 'impl<M: ModuleMemory> Copy for ModuleRef<M>',
                      'impl<M: ModuleMemory> Clone for ModuleRef<M>', 'impl<M: ModuleMemory> ModuleRef<M>',
                      "pub struct Data<'a, T>", "enum DataValue<'a, T>", "impl<T> Deref for Data<'_, T>",
                      "impl<T> Drop for Data<'_, T>", "pub struct DataMut<'a, T>",
                      "impl<T> Deref for DataMut<'_, T>", "impl<T> DerefMut for DataMut<'_, T>",
                      "impl<T> Drop for DataMut<'_, T>", "pub struct Children<'a, T>",
                      "impl<T> Deref for Children<'_, T>", "impl<T> Drop for Children<'_, T>",
                      'pub(crate) fn fatal(error: Error)'):
        declarations.append(select(lib, signature))

    # Select the production retained receiver, not a replacement Store/registry.
    receiver = select(backend, 'pub struct Store {')
    receiver = replace_once(receiver, '    #[cfg(not(target_family = "wasm"))]\n    core: Rc<Core>,\n', '')
    receiver = receiver.replace('    #[cfg(target_family = "wasm")]\n', '')
    backend_items = [select(backend, '#[repr(C)]\n#[derive(Clone, Copy)]\n#[cfg_attr(test, derive(Debug, PartialEq, Eq))]\npub(crate) struct Slot'),
        select(backend, '#[repr(C)]\npub struct PhysicalDirectory'),
        select(backend, 'impl PhysicalDirectory'), receiver]
    for state in ('VACANT', 'DETACHED', 'ATTACHED', 'ROOT', 'CONVERTING'):
        line = next(line for line in backend.splitlines() if line.startswith('pub(crate) const ' + state + ':'))
        backend_items.append(line)
        fragments.append(line)
    methods = []
    for signature in ('pub(crate) fn healthy(', 'pub(crate) fn conversion_guard(', 'pub(crate) fn slots_len(',
                      'pub(crate) fn directory<R>', 'pub(crate) fn root(', 'pub(crate) fn set_root(',
                      'pub(crate) fn slot(', 'pub(crate) fn resolve_bound(', 'pub(crate) fn update(',
                      'pub(crate) fn insert<M:', 'pub(crate) fn register_destructor<M:',
                      'pub(crate) fn remove(', 'pub(crate) fn bind<M:'):
        method = select(backend, signature)
        if signature == 'pub(crate) fn healthy(':
            method = replace_once(method, '        #[cfg(not(target_family = "wasm"))]\n        if self.core.poisoned.get() {\n            return Err(Error::Poisoned);\n        }\n', '')
        elif signature == 'pub(crate) fn directory<R>':
            method = replace_once(method, '        #[cfg(not(target_family = "wasm"))]\n        {\n            f(&mut self.core.directory.borrow_mut())\n        }\n', '')
            method = replace_once(method, '        #[cfg(target_family = "wasm")]\n', '')
        elif signature == 'pub(crate) fn register_destructor<M:':
            method = replace_once(method, '        #[cfg(not(target_family = "wasm"))]\n        self.core\n            .destructors\n            .borrow_mut()\n            .insert(id.slot, destroy::<M>);\n', '')
            method = replace_once(method, '        #[cfg(target_family = "wasm")]\n', '')
        elif signature == 'pub(crate) fn remove(':
            method = replace_once(method, '        #[cfg(not(target_family = "wasm"))]\n        self.core.destructors.borrow_mut().remove(&id.slot);\n', '')
        methods.append(method)
    backend_items.append('impl Store {\n' + '\n'.join(methods) + '\n}')
    backend_items.append(select(backend, "pub(crate) struct ConversionGuard<'a>"))
    guard = select(backend, "impl Drop for ConversionGuard<'_>")
    guard = replace_once(guard, '            #[cfg(not(target_family = "wasm"))]\n            self.store.core.poisoned.set(true);\n', '')
    backend_items += [guard, select(backend, 'pub(crate) unsafe fn destroy<M:')]
    backend_source = ('mod backend { use super::*; use std::{boxed::Box as NativeBox, cell::{OnceCell,RefCell as HylixCell}, rc::Rc as HylixRc, ptr::NonNull};\n'
        + 'type HylixStorage = OnceCell<HylixCell<NativeBox<dyn cdk_rsx_engine_hylix::Storage>>>;\n'
        + '\n'.join(backend_items) + '\ninclude!(' + json.dumps(str(PROOFS / 'kani/backend_carrier.rs'))
        + ');\n}\nuse backend::{Store,PhysicalDirectory};\n')

    # Native TLS is an explicit target embedding. All Context, conversion,
    # tickets, frame completion and release bodies remain byte-for-byte actual.
    selected_scope = scope[:scope.index('// The typed values stay owned')] + scope[scope.index('pub(crate) struct Disposing'):]
    fragments.append(selected_scope)
    original_write = select(scope, 'pub(crate) fn execute_write<R>')
    selected_write = replace_once(original_write, 'pub(crate) fn execute_write<R>', 'pub(crate) fn selected_execute_write<R>')
    selected_write = replace_once(selected_write, '    store: &Store,', "    cx: &Context<'_>,")
    selected_write = replace_once(selected_write, '    let cx = Context::new(store, false);\n', '')
    selected_write = replace_once(selected_write, '    cx.finish();', '    cx.selected_retire_pending();')
    finish_retirement = select(select(scope, "impl<'i> Context<'i>"), '    fn finish(&self)')
    finish_retirement = replace_once(finish_retirement, '    fn finish(&self)', '    fn selected_retire_pending(&self)')
    finish_retirement = replace_once(finish_retirement, '        self.records.finish().unwrap_or_else(|e| fatal(e));\n', '')
    selected_scope += "\nimpl<'i> Context<'i> {\n" + finish_retirement + '\n}\n' + selected_write
    selected_scope += '\ninclude!(' + json.dumps(str(PROOFS / 'kani/carrier.rs')) + ');\n'
    scope_source = 'mod scope {\n' + selected_scope + '\n}\nuse scope::{Access,Scope,Upgrade,Detached};\n'

    # Preserve the actual empty-record representation and finalizer. No concrete
    # BufferedValue, provider or Hylix collection exists in this proof domain.
    records = [select(hylix, '#[derive(Default)]\npub(crate) struct FrameRecords'),
        select(hylix, 'struct FrameEntry {'), select(hylix, 'trait BufferedValue {')]
    finish = select(select(hylix, 'impl FrameRecords {'), 'pub(crate) fn finish(&self)')
    record_source = ('mod hylix { use super::*; use std::any::{Any,TypeId}; use cdk_rsx_engine_hylix::Block;\n'
        + '\n'.join(records) + '\nimpl FrameRecords {\n' + finish
        + '\npub(crate) fn fixture_empty_shape(&self) -> bool { let entries = self.entries.borrow(); entries.is_empty() && entries.capacity() == 0 }\n}\n}\n')
    engine_context = (SDK / 'cdk-rsx-engine-hylix/src/context.rs').read_text()
    engine_arena = (SDK / 'cdk-rsx-engine-hylix/src/arena.rs').read_text()
    engine_error = (SDK / 'cdk-rsx-platform/src/memory/error.rs').read_text()
    engine_items = [select(engine_error, '#[derive(Debug, Clone, PartialEq, Eq)]\npub enum MemoryError'),
        'type Error = MemoryError; type Result<T> = std::result::Result<T, Error>;',
        select(engine_arena, '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Block'),
        select(engine_arena, 'pub trait Storage {'), select(engine_context, 'pub fn check_no_loans()')]
    loans = '    static LOANS: Cell<usize> = const { Cell::new(0) };'
    require(engine_context.splitlines().count(loans) == 1, 'actual no-Hylix-loan initializer changed')
    fragments.append(loans)
    engine_source = ('mod cdk_rsx_engine_hylix { use std::cell::Cell; thread_local! {\n' + loans + '\n}\n'
        + '\n'.join(engine_items) + '\n}\n')
    copy = select((SDK / 'cdk-rsx-engine-hylix/src/working_set.rs').read_text(), 'pub(crate) fn copy_chunks(')
    engine_source += 'mod working_set { use super::cdk_rsx_engine_hylix::MemoryError; type Result<T> = std::result::Result<T, MemoryError>;\n' + copy + '\n}\n'
    # This rejected operation is outside the seam, not an admitted successful
    # initializer/allocator contract. Every positive/negative proof retains its
    # panic and pointer checks, so reaching it rejects the qualification.
    engine_source += 'mod cdk_rsx_engine_nyxus { pub fn contains(_: std::ops::Range<usize>) -> bool { panic!("physical containment outside supplied conversion seam") } }\n'
    imports = ('#![feature(allocator_api)]\n#![allow(dead_code)]\n'
        'use std::{alloc::Global as Nyxus,cell::{Cell,RefCell,Ref,RefMut},marker::PhantomData,ops::{Deref,DerefMut}};\n')
    return imports + '\n'.join(declarations) + engine_source + backend_source + record_source + scope_source, fragments


def sources():
    helpers = [path for path in (ROOT / 'verification/tools').iterdir()
        if path.is_file() and path.suffix in ('.py', '.toml', '.nix', '.patch')]
    product = [STORE / name for name in ('lib.rs', 'backend.rs', 'scope.rs', 'children.rs', 'hylix.rs')]
    product += [SDK / name for name in ('cdk-rsx-engine-nyxus/src/data.rs',
        'cdk-rsx-engine-hylix/src/context.rs', 'cdk-rsx-engine-hylix/src/arena.rs',
        'cdk-rsx-engine-hylix/src/working_set.rs', 'cdk-rsx-platform/src/memory/error.rs')]
    return list(dict.fromkeys([*product, *helpers, *sorted(path for path in PROOFS.rglob('*') if path.is_file()),
        ROOT / 'cdk-rsx/ver1/rust-toolchain.toml']))


def staged(suite):
    source, fragments = context()
    source += '\ninclude!(' + json.dumps(str(PROOFS / 'kani/support.rs')) + ');\n'
    source += '#[cfg(kani)] mod proofs { use super::*; include!(' + json.dumps(str(PROOFS / 'kani' / SUITES[suite][0])) + '); }\nfn main() {}\n'
    return {'main.rs': source.encode()}, fragments


def stage(output, suite):
    files, fragments = staged(suite)
    for name, data in files.items():
        (output / name).write_bytes(data)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite):
    files, _ = staged(suite)
    require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
        for name, data in files.items()), 'exact selected source changed')


def directory(label):
    output = kani.TEMP / ('store-conversion-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def validate_report(report, suite, code, manifest):
    key = 'store-conversion-' + suite
    summary = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
        designated = [item for rows in required.values() for item in rows
            if item.category == 'assertion' and item.description == marker]
        failures = [check for row in report['verification_results']['results'] for check in row['checks']
            if check['status'] == 'Failure']
        require(len(designated) == len(failures) == 1 and
            kani.kani_obligations.check_identity(failures[0]) == designated[0], 'negative failed away from designated assertion')
    return summary


def seal(output, metadata):
    require(not (output / 'completed.json').exists(), 'completion seal already exists')
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in output.iterdir() if path.is_file()}
    record = {**metadata, 'artifacts': artifacts}
    (output / 'completed.json').write_text(json.dumps(record, indent=2) + '\n')
    require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
        for name, digest in artifacts.items()), 'completed artifacts changed')
    return record


def reconsume(output, expected_seal):
    output = Path(output)
    require(run_receipt.regular(output / 'completed.json') and kani.sha(output / 'completed.json') == expected_seal,
        'completion seal changed')
    record = json.loads((output / 'completed.json').read_text())
    require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
        for name, digest in record['artifacts'].items()), 'sealed output changed')
    inputs = json.loads((output / 'inputs.json').read_text())
    require(run_receipt.checkout(ROOT) == {key: inputs[key] for key in
        ('factory', 'sdk', 'factory_status', 'sdk_status')}, 'checkout changed')
    require(snapshot([ROOT / name for name in inputs['sources']]) == inputs['sources'], 'source changed')
    run_receipt.verify_staged(output, inputs['staged'])
    if record['kind'] == 'kani':
        register()
        verify_stage(output, inputs['suite'])
        kani.kani_install.verify(inputs['toolIdentity'], kani.TEMP)
        kani.validate_diagnostics((output / 'run.log').read_text())
        return validate_report(json.loads((output / 'result.json').read_text()), inputs['suite'],
            record['child_exit_code'], tomllib.loads(MANIFEST.read_text()))
    require(record['kind'] in ('native', 'embedding', 'body'), 'unknown completion kind')
    if record['kind'] == 'embedding':
        require(native_witness.compiler_identity() == record['compiler'], 'native compiler changed')
        native_witness.executable_hash(output / 'witness', record['binary_sha256'])
        require(record['compile_exit_code'] == 0 and len(record['cases']) == 9
            and all(row['child_exit_code'] == 0 for row in record['cases']), 'embedding child exits changed')
    if record['kind'] == 'native':
        require(native_witness.compiler_identity() == inputs['compiler'] == record['compiler'], 'native compiler changed')
        native_witness.executable_hash(Path(inputs['cargo']['path']), inputs['cargo']['sha256'])
        require(all(run_receipt.regular(Path(name)) and kani.sha(Path(name)) == digest
            for name, digest in inputs['environmentSources'].items()), 'native environment changed')
        graph = json.loads((output / 'metadata.stdout').read_text())
        require(stable_authority.dependency_snapshot(graph, output / 'project') == record['dependencies']
            == json.loads((output / 'dependencies.json').read_text()), 'native dependencies changed')
        expected_exits = [0, 0] + [101 if mode == 'destructor-negative' else 0 for mode in NATIVE_MODES]
        require(len(record['commands']) == len(expected_exits)
            and all(type(row['child_exit_code']) is int and row['child_exit_code'] == expected
                for row, expected in zip(record['commands'], expected_exits)),
            'native child exits changed')
        for name, digest in record['binary'].items():
            native_witness.executable_hash(output / name, digest)
        for mode, sentinel in NATIVE_MODES.items():
            validate_native_observable(output, mode, sentinel)
    return record


def run(suite):
    register()
    run_receipt.checkout(ROOT)
    paths, before = sources(), snapshot(sources())
    manifest = tomllib.loads(MANIFEST.read_text())
    key = 'store-conversion-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = kani.environment()
    env.update(CARGO_HOME=str(kani.TEMP / 'store-conversion-kani-cargo-home'),
        RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)', CARGO_BUILD_JOBS='1')
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target', '-Z', 'unstable-options',
        '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json', '--harness', 'proofs::' + SUITES[suite][1]]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments], 'scope': SCOPE,
        'suite': suite, 'command': list(map(str, command)), 'manifest_sha256': kani.sha(MANIFEST),
        'environment': {name: env[name] for name in ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN', 'RUSTUP_AUTO_INSTALL', 'CARGO_BUILD_JOBS')}})
    print('Store conversion', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'process.json').write_text(json.dumps({'command': list(map(str, command)),
        'child_exit_code': result.returncode}, indent=2) + '\n')
    receipt.verify()
    require(snapshot(paths) == before, 'input changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)
    require(all(run_receipt.regular(output / name) for name in ('result.json', 'run.log')), 'missing or linked formal output')
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    seal(output, {'kind': 'kani', 'child_exit_code': result.returncode, 'summary': summary})
    print(json.dumps({'suite': suite, 'summary': summary, 'status': kani.result_status(key), 'output': str(output),
        'child_exit_code': result.returncode, 'completion_sha256': kani.sha(output / 'completed.json')}), flush=True)
    return output


def body_control(kind):
    run_receipt.checkout(ROOT)
    paths, before = sources(), snapshot(sources())
    output = directory(kind + '-body')
    files, _ = stage(output, 'detached')
    path = output / 'main.rs'
    original = path.read_text()
    old, new = {
        'epoch': ('s.binding_epoch = binding_epoch;', 's.binding_epoch = binding_epoch - 1;'),
        'destructor': ('p.destroy = release::<N>;', 'p.destroy = release::<M>;'),
        'finish': ('    cx.selected_retire_pending();', '    // mutated: pending retirement omitted'),
    }[kind]
    selected = complete_item(original, 'pub(crate) fn selected_execute_write<R>') if kind == 'finish' else original
    path.write_text(original.replace(selected, replace_once(selected, old, new)))
    files['main.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files,
        'control': 'resealed actual ' + kind + ' body mutation'})
    try:
        verify_stage(output, 'detached')
    except RuntimeError as error:
        require(str(error) == 'Store conversion: exact selected source changed', 'unrelated body rejection')
        receipt.verify()
        require(snapshot(paths) == before, 'body-control source changed')
        seal(output, {'kind': 'body', 'control': kind, 'status': 'EXPECTED_SOURCE_REJECTION'})
        print('EXPECTED_STORE_CONVERSION_BODY_REJECTION', kind, output, flush=True)
        return output
    raise RuntimeError('mutated conversion body admitted')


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
    env['CARGO_BUILD_JOBS'] = '1'
    commands = []
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged_files, 'compiler': compiler,
        'cargo': {'path': str(cargo), 'sha256': cargo_sha}, 'environmentSources': environment_sources,
        'scope': 'complete actual SDK finite public native owning conversion/child/retirement/destructor/Err/fatal witness; no formal/ABI/IC theorem'})
    command = [str(cargo), 'metadata', '--manifest-path', str(project / 'Cargo.toml'), '--locked', '--offline', '--format-version', '1']
    meta = subprocess.run(command, cwd=project, env=env, capture_output=True, text=True, timeout=120)
    commands.append({'command': command, 'child_exit_code': meta.returncode})
    (output / 'metadata.stdout').write_text(meta.stdout)
    (output / 'metadata.stderr').write_text(meta.stderr)
    require(meta.returncode == 0, 'native locked metadata failed: ' + meta.stderr)
    graph = json.loads(meta.stdout)
    dependencies = stable_authority.dependency_snapshot(graph, project)
    (output / 'dependencies.json').write_text(json.dumps(dependencies, indent=2) + '\n')
    sealed = {name: kani.sha(output / name) for name in ('metadata.stdout', 'metadata.stderr', 'dependencies.json')}

    def verify():
        receipt.verify()
        require(snapshot(paths) == before, 'native sources changed')
        require(native_witness.compiler_identity() == compiler, 'native compiler changed')
        native_witness.executable_hash(cargo, cargo_sha)
        require(stable_authority.dependency_snapshot(graph, project) == dependencies, 'native dependencies changed')
        require(all(run_receipt.regular(Path(name)) and kani.sha(Path(name)) == digest
            for name, digest in environment_sources.items()), 'native environment changed')
        require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
            for name, digest in sealed.items()), 'native artifacts changed')

    verify()
    command = [str(cargo), 'build', '--manifest-path', str(project / 'Cargo.toml'), '--locked', '--offline',
        '--target', kani.PIN['target'], '--bin', 'store-conversion-witness', '--jobs', '1']
    print('Store conversion native', output, flush=True)
    with (output / 'compile.stdout').open('w') as stdout, (output / 'compile.stderr').open('w') as stderr:
        built = subprocess.run(command, cwd=project, env=env, stdout=stdout, stderr=stderr, timeout=180)
    commands.append({'command': command, 'child_exit_code': built.returncode})
    verify()
    require(built.returncode == 0, 'complete SDK native conversion client compile failed')
    kani.validate_diagnostics((output / 'compile.stderr').read_text())
    artifact = output / 'target' / kani.PIN['target'] / 'debug/store-conversion-witness'
    artifact_name = str(artifact.relative_to(output))
    sealed[artifact_name] = native_witness.executable_hash(artifact)
    for mode, sentinel in NATIVE_MODES.items():
        command = [str(artifact), mode]
        with (output / (mode + '.stdout')).open('w') as stdout, (output / (mode + '.stderr')).open('w') as stderr:
            ran = subprocess.run(command, cwd=project, env=env, stdout=stdout, stderr=stderr, timeout=30)
        commands.append({'command': command, 'child_exit_code': ran.returncode})
        verify()
        require(ran.returncode == (101 if mode == 'destructor-negative' else 0), 'native mode exit failed: ' + mode)
        validate_native_observable(output, mode, sentinel)
    seal(output, {'kind': 'native', 'commands': commands, 'binary': {artifact_name: sealed[artifact_name]},
        'compiler': compiler, 'dependencies': dependencies})
    print('STORE_CONVERSION_NATIVE_PASS', output, kani.sha(output / 'completed.json'), flush=True)
    return output


def validate_native_observable(output, mode, sentinel):
    stdout = (output / (mode + '.stdout')).read_text()
    stderr = (output / (mode + '.stderr')).read_text()
    if mode == 'destructor-negative':
        line = next(index for index, row in enumerate((PROOFS / 'native/main.rs').read_text().splitlines(), 1)
            if 'assert!(count(10) == 0,' in row)
        require(not stdout and stderr.count('panicked at') == 1 and stderr.count(sentinel) == 1
            and 'main.rs:' + str(line) + ':' in stderr, 'native negative failed away from target destructor assertion')
    else:
        require(stdout == sentinel + '\n' and not stderr, 'native observable failed: ' + mode)


def embedding_source():
    source, fragments = context()
    source += '\ninclude!(' + json.dumps(str(PROOFS / 'kani/support.rs')) + ');\n'
    authored = (PROOFS / 'kani/positive.rs').read_text()
    require(authored.count('#[kani::proof]\n#[kani::unwind(36)]\n') == 3,
        'native embedding proof attribute anchors changed')
    selected = authored.replace('#[kani::proof]\n#[kani::unwind(36)]\n', '')
    require(selected.count('let value: u8 = kani::any();') == 2, 'native embedding arbitrary-value anchors changed')
    selected = selected.replace('let value: u8 = kani::any();',
        'let value: u8 = std::env::args().nth(2).unwrap().parse().unwrap();')
    # Restore the complete production execute_write caller, including implicit
    # Context Drop. The formal borrowed decomposition is not used in this probe.
    selected = selected.replace('fixture_write(', 'scope::execute_write(')
    selected, count = re.subn(r'(?m)^(\s*)kani::cover!\((.*), "[^"]*"\);$', r'\1let _ = \2;', selected)
    require(count == 3 and 'kani::' not in selected, 'native embedding cover/attribute transformation changed')
    source += '\nmod proofs { use super::*;\n' + selected
    source += '\npub fn run(mode: &str) { match mode {\n'
    for mode in ('root', 'detached', 'refusal'):
        source += json.dumps(mode) + ' => ' + SUITES[mode][1] + '(),\n'
    source += '_ => panic!("unknown embedding case"), } }\n}\n'
    source += 'fn main() { proofs::run(&std::env::args().nth(1).unwrap()); println!("STORE_CONVERSION_EMBEDDING_OK"); }\n'
    return source, fragments


def embedding():
    run_receipt.checkout(ROOT)
    paths, before = sources(), snapshot(sources())
    output = directory('native-embedding')
    source, fragments = embedding_source()
    (output / 'main.rs').write_text(source)
    compiler = native_witness.compiler_identity()
    env = native_witness.environment(Path(compiler['path']))
    compile_command = [compiler['path'], '--edition=2024', '--target', kani.PIN['target'], '-Cpanic=unwind',
        str(output / 'main.rs'), '-o', str(output / 'witness')]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': {'main.rs': kani.sha(output / 'main.rs')},
        'compiler': compiler, 'command': compile_command,
        'scope': 'finite production-compiler native execution of exact selected retained-directory/Global caller with full execute_write/Context Drop; values0,1,255; no formal or ABI/IC theorem'})

    def verify():
        receipt.verify()
        require(snapshot(paths) == before, 'native embedding source changed')
        require(native_witness.compiler_identity() == compiler, 'native embedding compiler changed')
        require((output / 'main.rs').read_text() == embedding_source()[0], 'native embedding stage changed')

    print('Store conversion native embedding', output, flush=True)
    with (output / 'compile.stdout').open('w') as stdout, (output / 'compile.stderr').open('w') as stderr:
        built = subprocess.run(compile_command, cwd=ROOT, env=env, stdout=stdout, stderr=stderr, timeout=120)
    verify()
    require(built.returncode == 0, 'native exact embedding compile failed')
    kani.validate_diagnostics((output / 'compile.stderr').read_text())
    artifact_sha = native_witness.executable_hash(output / 'witness')
    cases = []
    for mode in ('root', 'detached', 'refusal'):
        for value in (0, 1, 255):
            command = [str(output / 'witness'), mode, str(value)]
            name = mode + '-' + str(value)
            with (output / (name + '.stdout')).open('w') as stdout, (output / (name + '.stderr')).open('w') as stderr:
                ran = subprocess.run(command, cwd=ROOT, env=env, stdout=stdout, stderr=stderr, timeout=30)
            verify()
            native_witness.executable_hash(output / 'witness', artifact_sha)
            cases.append({'command': command, 'child_exit_code': ran.returncode})
            require(ran.returncode == 0 and (output / (name + '.stdout')).read_text() == 'STORE_CONVERSION_EMBEDDING_OK\n'
                and not (output / (name + '.stderr')).read_text(), 'native exact embedding case failed: ' + name)
    seal(output, {'kind': 'embedding', 'compiler': compiler, 'compile_command': compile_command,
        'compile_exit_code': built.returncode, 'binary_sha256': artifact_sha, 'cases': cases})
    print('STORE_CONVERSION_NATIVE_EMBEDDING_PASS', output, kani.sha(output / 'completed.json'), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', 'embedding', 'epoch-body', 'destructor-body', 'finish-body', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.store-conversion.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all', 'native'):
            native()
        if args.suite in ('all', 'embedding'):
            embedding()
        for kind in ('epoch', 'destructor', 'finish'):
            if args.suite in ('all', kind + '-body'):
                body_control(kind)
        for suite in SUITES if args.suite == 'all' else ((args.suite,) if args.suite in SUITES else ()):
            run(suite)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, subprocess.TimeoutExpired, BlockingIOError, ValueError, KeyError) as error:
        print('Store conversion refused:', error, file=sys.stderr)
        sys.exit(1)
