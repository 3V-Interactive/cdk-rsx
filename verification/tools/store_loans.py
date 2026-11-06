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
PROOFS = ROOT / 'verification/proofs/store-loans'
MANIFEST = Path(__file__).with_suffix('.toml')
DATA = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-engine-nyxus/src/data.rs'
CHILDREN = metadata.LIB.with_name('children.rs')
FEATURE = '#![feature(allocator_ext, btreemap_alloc, rustc_attrs)]'
SUITES = {
    'bind': ('bind.rs', ('actual_bind_checks_preserve_order_without_granting_physical_permission', 'actual_bind_propagates_failed_lookup_before_containment')),
    'guards': ('guards.rs', ('actual_guard_bodies_resolve_owned_cells_and_restore_dynamic_loans',
                           'actual_read_only_guards_and_preexisting_writer_refusal')),
    'epoch': ('epoch.rs', ('actual_epoch_resolution_rejects_old_binding_before_cell_borrow',)),
}
NEGATIVES = {
    'neighbor-negative': ('negative_typed_guard_modifies_the_neighbor', 'NEGATIVE_CONTROL_STORE_LOAN_NEIGHBOR'),
    'drop-negative': ('negative_dropped_guard_keeps_a_live_loan', 'NEGATIVE_CONTROL_STORE_LOAN_DROP'),
    'epoch-negative': ('negative_old_epoch_can_obtain_a_typed_guard', 'NEGATIVE_CONTROL_STORE_LOAN_EPOCH'),
    'fence-negative': ('negative_live_guard_passes_completion_fence', 'NEGATIVE_CONTROL_STORE_LOAN_FENCE'),
}
for label, (name, _) in NEGATIVES.items():
    SUITES[label] = ('negative.rs', (name,))
SCOPE = ('native64 conditional source-selected Store bind and typed-cell loan component; actual PhysicalCell/ModuleRef/Data '
         'guard types and executable bodies, actual Context counter/read/resolve methods on a fixture carrier; '
         'owned initialized concrete u64/unit PhysicalModule boxes supply raw provenance independently of containment; '
         'Global directory buffer, supplied healthy Store/directory embedding and opaque unused FrameRecords field; '
         'slot lookup and physical containment are explicit bind premises, not physical authority; '
         'no complete Store/Core/Active/Context frame embedding, actual Nyxus containment/allocation, '
         'conversion/destruction/tree ownership, Hylix record publication, IC or Wasm/ABI theorem')


def register():
    for suite, (_, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['store-loans-' + suite] = {'proofs::cases::' + name for name in names}
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['store-loans-' + suite] = marker


def require(ok, message):
    kani.require(ok, 'Store loans: ' + message)


def line(source, text):
    require(source.splitlines().count(text) == 1, 'source declaration changed: ' + text)
    return text


def context():
    lib, scope, backend = metadata.LIB.read_text(), metadata.SCOPE.read_text(), metadata.BACKEND.read_text()
    prefix, fragments = metadata.context()
    declarations = [complete_item(DATA.read_text(), "pub unsafe trait NyxusData: 'static"),
        complete_item(CHILDREN.read_text(), "pub unsafe trait ModuleChildren: Default + 'static"),
        complete_item(CHILDREN.read_text(), 'unsafe impl ModuleChildren for ()'),
        complete_item(lib, "pub unsafe trait ModuleMemory: Sized + 'static"),
        line(lib, 'pub struct MemoryKey<M: ModuleMemory>(PhantomData<fn() -> M>);'),
        complete_item(lib, 'impl<M: ModuleMemory> MemoryKey<M>'),
        complete_item(lib, '#[repr(C)]\npub struct PhysicalCell<D: NyxusData, C: ModuleChildren>'),
        line(lib, 'pub type PhysicalModule<M> = PhysicalCell<<M as ModuleMemory>::Data, <M as ModuleMemory>::Children>;'),
        complete_item(lib, 'pub struct ModuleRef<M: ModuleMemory>'),
        complete_item(lib, 'impl<M: ModuleMemory> Copy for ModuleRef<M>'),
        complete_item(lib, 'impl<M: ModuleMemory> Clone for ModuleRef<M>'),
        complete_item(lib, 'impl<M: ModuleMemory> ModuleRef<M>'),
        complete_item(lib, "pub struct Data<'a, T>"),
        complete_item(lib, "enum DataValue<'a, T>"),
        complete_item(lib, "impl<T> Deref for Data<'_, T>"),
        complete_item(lib, "impl<T> Drop for Data<'_, T>"),
        complete_item(lib, "pub struct DataMut<'a, T>"),
        complete_item(lib, "impl<T> Deref for DataMut<'_, T>"),
        complete_item(lib, "impl<T> DerefMut for DataMut<'_, T>"),
        complete_item(lib, "impl<T> Drop for DataMut<'_, T>"),
        complete_item(lib, "pub struct Children<'a, T>"),
        complete_item(lib, "impl<T> Deref for Children<'_, T>"),
        complete_item(lib, "impl<T> Drop for Children<'_, T>"),
    ]
    fragments += declarations
    selected_bind = complete_item(backend, 'pub(crate) fn bind<M: ModuleMemory>')
    body = selected_bind[selected_bind.index('{') + 1:selected_bind.rfind('}')]
    require(body.count('let slot = self.slot(id)?;') == 1 and body.count('cdk_rsx_engine_nyxus::contains') == 1,
            'bind seam changed')
    body = body.replace('let slot = self.slot(id)?;', 'let slot = admitted_slot?;')
    body = body.replace('cdk_rsx_engine_nyxus::contains', 'contains')
    require('self.' not in body, 'unbound bind receiver')
    selected = 'fn selected_bind<M: ModuleMemory>(admitted_slot: Result<Slot>, id: Identity, contains: impl FnOnce(std::ops::Range<usize>) -> bool) -> Result<ModuleRef<M>> {' + body + '}\n'
    store = 'struct Store { directory: RefCell<PhysicalDirectory> }\nimpl Store {\n'
    store += 'fn healthy(&self) -> Result<()> { Ok(()) }\n'
    store += 'fn directory<R>(&self, f: impl FnOnce(&mut PhysicalDirectory) -> R) -> R { f(&mut self.directory.borrow_mut()) }\n'
    for signature in ('pub(crate) fn slot(', 'pub(crate) fn resolve_bound('):
        method = complete_item(backend, signature)
        store += method + '\n'
        fragments.append(method)
    store += '}\n'
    context_impl = complete_item(scope, "impl<'i> Context<'i>")
    contexts = [complete_item(scope, "pub struct Context<'i>"), complete_item(scope, 'struct Pending {')]
    methods = [complete_item(context_impl, signature) for signature in
        ('fn new(', 'pub(crate) fn read_only(', 'pub(crate) fn loan(', 'pub(crate) fn unloan(', 'fn no_loans(', 'pub(crate) fn resolve<M: ModuleMemory>')]
    access = [complete_item(scope, 'mod sealed {'),
        line(scope, 'pub trait Access: sealed::Sealed {}'),
        complete_item(scope, "pub(crate) fn context<'a>"),
        complete_item(scope, "pub struct ReadScope<'s>"),
        complete_item(scope, "pub struct Scope<'s>"),
        complete_item(scope, "impl sealed::Sealed for ReadScope<'_>"),
        complete_item(scope, "impl sealed::Sealed for Scope<'_>"),
        line(scope, "impl Access for ReadScope<'_> {}"),
        line(scope, "impl Access for Scope<'_> {}")]
    scope_code = 'mod hylix { #[derive(Default)] pub(crate) struct FrameRecords; }\nmod scope { use super::*;\n'
    scope_code += '\n'.join(contexts) + "\nimpl<'i> Context<'i> {\n" + '\n'.join(methods)
    scope_code += '}\ninclude!(' + json.dumps(str(PROOFS / 'kani/carrier.rs')) + ');\n'
    scope_code += '\n'.join(access) + '\n}\nuse scope::{Access, Scope};\n'
    fragments += [selected_bind, *contexts, *methods, *access]
    release = complete_item(scope, 'fn release<M: ModuleMemory>')
    convert = complete_item(context_impl, 'fn convert<M: ModuleMemory, N: ModuleMemory>')
    require(release[release.index('{')+1:].lstrip().startswith('cx.no_loans()?;')
            and convert[convert.index('{')+1:].lstrip().startswith('self.no_loans()?;'),
            'retirement/conversion no-loans prefix changed')
    fragments += [release, convert]
    imports = 'use std::{cell::{Cell,Ref,RefCell,RefMut},marker::PhantomData,ops::{Deref,DerefMut}};\n'
    fixture_types = '''
unsafe impl NyxusData for u64 { const __NYXUS_POLICY:[u8;32] = [0;32]; }
unsafe impl ModuleMemory for M {
    type Data=u64; type Children=(); const CONTRACT:[u8;32] = M::CONTRACT;
    fn physical_contract()->[u8;32] { [11;32] }
}
unsafe impl ModuleMemory for N {
    type Data=u64; type Children=(); const CONTRACT:[u8;32] = N::CONTRACT;
    fn physical_contract()->[u8;32] { [13;32] }
}
'''
    return prefix + imports + '\n'.join(declarations) + fixture_types + store + scope_code + selected, fragments


def sources():
    helpers = [path for path in (ROOT / 'verification/tools').iterdir() if path.is_file() and path.suffix in ('.py', '.toml', '.nix', '.patch')]
    return list(dict.fromkeys([*metadata.sources(), DATA, CHILDREN, Path(__file__), MANIFEST,
        *helpers, *sorted(path for path in PROOFS.rglob('*') if path.is_file()),
        ROOT / 'cdk-rsx/ver1/rust-toolchain.toml']))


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
    output = kani.TEMP / ('store-loans-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def validate_report(report, suite, code, manifest):
    key = 'store-loans-' + suite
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
    kani.kani_obligations.required('store-loans-' + suite, kani.EXPECTED_HARNESSES['store-loans-' + suite], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'store-loans-kani-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target', '-Z', 'unstable-options',
               '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(kani.EXPECTED_HARNESSES['store-loans-' + suite]):
        command += ['--harness', name]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(part.encode()).hexdigest() for part in fragments], 'scope': SCOPE,
        'suite': suite, 'command': list(map(str, command)), 'manifest_sha256': kani.sha(MANIFEST),
        'environment': {name: env[name] for name in ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')}})
    print('Store loans', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    unchanged(paths, before, receipt, output, suite, tools)
    require(run_receipt.regular(output / 'result.json') and run_receipt.regular(output / 'run.log'), 'missing or linked formal output')
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    print(json.dumps({'suite': suite, 'summary': summary, 'status': kani.result_status('store-loans-' + suite),
                      'output': str(output), 'child_exit_code': result.returncode}), flush=True)
    return output


def feature_gate():
    """Check the actual product feature declaration with the pinned proof compiler."""
    run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    probe = PROOFS / 'kani/full_sdk_gate.rs'
    require(metadata.LIB.read_text().splitlines().count(FEATURE) == 1 and probe.read_text().splitlines()[0] == FEATURE,
            'full SDK feature gate differs from actual product header')
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory('full-sdk-feature-gate')
    (output / 'gate.rs').write_bytes(probe.read_bytes())
    files = {'gate.rs': kani.sha(output / 'gate.rs')}
    compiler = kani.KANI / 'toolchain/bin/rustc'
    command = [compiler, '--edition=2024', '--error-format=json', output / 'gate.rs', '-o', output / 'unused']
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'command': list(map(str, command)), 'scope': 'actual product allocator_ext feature admission only; not a whole Store caller translation or proof'})
    env = kani.environment()
    result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, text=True, capture_output=True, timeout=30)
    (output / 'compile.stdout').write_text(result.stdout)
    (output / 'compile.stderr').write_text(result.stderr)
    unchanged(paths, before, receipt, output, tools=tools)
    diagnostics = [json.loads(line) for line in result.stderr.splitlines() if line.startswith('{')]
    errors = [row for row in diagnostics if row.get('level') == 'error' and row.get('code') is not None]
    require(result.returncode == 1 and not result.stdout and len(errors) == 1
            and errors[0]['code']['code'] == 'E0635' and errors[0]['message'] == 'unknown feature `allocator_ext`'
            and any(span['is_primary'] and Path(span['file_name']).resolve() == (output / 'gate.rs').resolve()
                    and span['line_start'] == 1 and span['column_start'] == 12 for span in errors[0]['spans']),
            'unexpected full SDK feature-gate diagnostic')
    (output / 'gate.json').write_text(json.dumps({'child_exit_code': result.returncode,
        'diagnostic': 'E0635 allocator_ext', 'artifacts': {name: kani.sha(output / name)
        for name in ('gate.rs', 'compile.stdout', 'compile.stderr')}}, indent=2) + '\n')
    print('EXPECTED_STORE_FULL_SDK_FEATURE_REJECTION', output, flush=True)
    return output


def body_control(kind):
    run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    output = directory(kind + '-body-control')
    files, _ = stage(output, 'guards')
    path = output / 'main.rs'
    source = path.read_text()
    if kind == 'drop':
        method = complete_item(source, "impl<T> Drop for DataMut<'_, T>")
        anchor, replacement = 'self.cx.unloan();', 'self.cx.loan();'
    else:
        method = complete_item(source, 'pub(crate) fn resolve_bound(')
        anchor, replacement = 'slot.binding_epoch != binding_epoch', 'slot.binding_epoch == binding_epoch'
    require(method.count(anchor) == 1, 'body control source anchor changed')
    path.write_text(source.replace(method, method.replace(anchor, replacement)))
    files['main.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files,
        'control': 'resealed changed actual ' + kind + ' source body'})
    try:
        verify_stage(output, 'guards')
    except RuntimeError as error:
        require(str(error) == 'Store loans: exact selected source changed', 'unrelated body rejection')
        unchanged(paths, before, receipt, output)
        print('EXPECTED_STORE_LOANS_' + kind.upper() + '_BODY_REJECTION', output, flush=True)
        return output
    raise RuntimeError('Changed Store loan body admitted')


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
               '--target', kani.PIN['target'], '--bin', 'store-loans-witness']
    with (output / 'compile.stdout').open('w') as stdout, (output / 'compile.stderr').open('w') as stderr:
        built = subprocess.run(command, cwd=project, env=env, stdout=stdout, stderr=stderr, timeout=180)
    verify()
    require(built.returncode == 0, 'complete SDK native Store client compile failed')
    native_witness.creusot.require_no_fatal_diagnostics((output / 'compile.stderr').read_text(), ())
    artifact = output / 'target' / kani.PIN['target'] / 'debug/store-loans-witness'
    artifact_sha = native_witness.executable_hash(artifact)
    sealed[str(artifact.relative_to(output))] = artifact_sha
    exits = {'metadata': meta.returncode, 'build': built.returncode}
    for mode in ('positive', 'forgotten-guard'):
        with (output / (mode + '.stdout')).open('w') as stdout, (output / (mode + '.stderr')).open('w') as stderr:
            ran = subprocess.run([str(artifact)] + ([] if mode == 'positive' else [mode]), cwd=project, env=env,
                                 stdout=stdout, stderr=stderr, timeout=30)
        verify()
        text, errors = (output / (mode + '.stdout')).read_text(), (output / (mode + '.stderr')).read_text()
        if mode == 'positive':
            require(ran.returncode == 0 and text == 'STORE_LOANS_NATIVE_OK\n' and not errors, 'native Store typed-loan witness failed')
        else:
            require(ran.returncode == 101 and not text and errors.count('panicked at') == 1
                    and errors.count('Store invariant: Borrowed') == 1 and 'unreachable' not in errors,
                    'forgotten guard failed away from actual completion loan fence')
        exits[mode] = ran.returncode
    command = command[:-2] + ['--bin', 'store-loans-query-write', '--message-format=json']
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
    print('STORE_LOANS_NATIVE_PASS', output, flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'feature-gate', 'native', 'drop-body', 'resolve-body', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.store-loans.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all', 'feature-gate'):
            feature_gate()
        if args.suite in ('all', 'native'):
            native()
        if args.suite in ('all', 'drop-body'):
            body_control('drop')
        if args.suite in ('all', 'resolve-body'):
            body_control('resolve')
        for suite in SUITES if args.suite == 'all' else (() if args.suite in ('feature-gate', 'native', 'drop-body', 'resolve-body') else (args.suite,)):
            run(suite)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Store loans refused:', error, file=sys.stderr)
        sys.exit(1)
