#!/usr/bin/env python3
"""Actual Minima owning wrappers over one supplied genuine initialized byte image."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import re
import subprocess
import sys
import tomllib
import uuid

import checkpoint_seal
import kani
import minima_owner
import native_witness
import run_receipt
import stable_authority
from provider_resource import complete_item

ROOT = kani.ROOT
SDK = ROOT / 'cdk-rsx/ver1'
PRODUCT = SDK / 'crates/cdk-rsx-engine-minima/src/storage.rs'
LIB = PRODUCT.with_name('lib.rs')
PROOFS = ROOT / 'verification/proofs/minima-pages'
MANIFEST = Path(__file__).with_suffix('.toml')
BYTE_WRITER = ROOT / 'verification/proofs/minima-bytes/creusot/memory.rs'
MEMORY = [kani.PLATFORM / 'memory.rs', *[kani.PLATFORM / ('memory/' + name + '.rs')
           for name in ('error', 'region', 'page_pool')]]
SUITES = {'read_views': ('views.rs', {'storage::proofs::actual_owning_collection_and_linear_views_rejoin_same_provider'})}
NEGATIVES = {}
NATIVE_TESTS = (
    'borrowed_allocation_preserves_root_counts_and_returns_abandoned_pages',
    'dense_directory_keeps_one_root_reference_and_releases_every_owned_page',
    'collection_borrow_needs_no_authority_lookup_but_raw_block_still_does',
    'collection_capability_provider_rechecks_root_and_local_block_bounds',
    'inline_directory_crosses_capacities_moves_and_reuses_only_released_pages',
    'allocation_from_another_owner_is_released_without_directory_admission',
    'owner_validation_checks_the_complete_identity',
    'linear_bulk_growth_preserves_reuse_generations_and_excludes_exhausted_slots',
)
SCOPE = ('native64 actual Root/Rc/RefCell/Vec/Block/Collection/PageDirectory/Shared/Arena/HylixMemory '
         'owning source with Nyxus allocator parameter represented by Global; one supplied fresh real '
         'initialized4-page mutable-slice authority and admitted2-owner/3-live-page ordinal embedding; '
         'concrete distinct owner/physical generations, actual owning collection/linear reads '
         'and disjoint live point observations under an addressable retained World; final provider/Root teardown, actual format/fresh growth/Nyxus origin/general histories, '
         'IC-world construction and Wasm/IC rollback remain outside; no reused-clear theorem imported yet')
PROOF_ENVIRONMENT_KEYS = ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN',
                          'RUSTUP_AUTO_INSTALL', 'RUSTC', 'CARGO', 'KANI_HOME', 'PATH',
                          'PYTHONDONTWRITEBYTECODE')
NATIVE_ENVIRONMENT_KEYS = ('CARGO_HOME', 'CARGO_TARGET_DIR', 'TMPDIR', 'RUSTFLAGS', 'RUSTUP_HOME',
                           'RUSTUP_AUTO_INSTALL', 'CARGO_BUILD_TARGET', 'CARGO_UNSTABLE_CHECKSUM_FRESHNESS',
                           'CARGO_BUILD_FINGERPRINT', 'RUSTC', 'RUSTDOC', 'CARGO_NET_OFFLINE', 'PATH')


def inputs(native=False):
    paths = [PRODUCT, LIB, BYTE_WRITER, *MEMORY, SDK / 'rust-toolchain.toml', MANIFEST,
             *[p for p in (ROOT / 'verification/tools').iterdir()
               if p.is_file() and p.suffix in ('.py', '.toml', '.nix', '.patch')],
             *[p for p in PROOFS.rglob('*') if p.is_file()]]
    if native:
        paths += [ROOT / 'tools/env.sh', SDK / 'tools/env.sh', SDK / '.cargo/config.toml']
        names = subprocess.check_output(['git', '-C', str(ROOT / 'cdk-rsx'), 'ls-files', 'ver1'], text=True).splitlines()
        paths += [ROOT / 'cdk-rsx' / name for name in names if name.endswith(('.rs', '.toml', '.lock'))]
    return list(dict.fromkeys(paths))


def manifest():
    data = tomllib.loads(MANIFEST.read_text())
    files = {str(path.relative_to(ROOT / 'verification/proofs')): path
             for path in (PROOFS / 'kani').glob('*.rs')}
    kani.require(set(data['files']) == set(files), 'Minima pages proof input inventory changed')
    for name, path in files.items():
        kani.require(kani.sha(path) == data['files'][name], 'Minima pages proof/support pin changed: ' + name)
        text = path.read_text()
        if path.name == 'support.rs':
            assumption = 'kani::assume(bytes.len() == 4 * BLOCK_BYTES as usize);'
            kani.require(text.count(assumption) == 1, 'Minima supplied byte-resource shape changed')
            text = text.replace(assumption, '')
        kani.require(re.search(r'\bkani\s*::\s*(?:assume|stub|stub_verified|requires|ensures|modifies)\b', text) is None,
                     'Minima pages unchecked algorithm assumption/stub or contract instrumentation')
    return data


def selected_storage():
    source, library = PRODUCT.read_text(), LIB.read_text()
    pieces = minima_owner.fragments(source)
    signatures = (
        "#[derive(Clone, Copy)]\npub struct CollectionBlockRef<'a>",
        "impl CollectionBlockRef<'_>", "#[must_use]\npub struct CollectionAllocation<'a>",
        "impl CollectionAllocation<'_>", "impl Drop for CollectionAllocation<'_>",
        'pub trait Storage {', '#[repr(C)]\nstruct PageDirectory', 'impl PageDirectory {',
        'impl core::ops::Index<usize> for PageDirectory', 'trait PageSink {',
        'impl PageSink for PageDirectory', 'impl PageSink for RetainedVec<Page>',
        'pub struct Collection {', 'impl Drop for Collection {', 'struct Shared<M: Memory>',
        'impl Drop for ProviderLease {', 'pub struct Arena<M: Memory>', 'impl<M: Memory> Shared<M>',
        'impl<M: Memory> Storage for Arena<M>', 'fn block_range(', 'pub struct HylixMemory<M: Memory>',
        'impl<M: Memory> Drop for HylixMemory<M>', 'unsafe impl<M: Memory> Memory for HylixMemory<M>',
    )
    pieces += [complete_item(source, marker) for marker in signatures]
    tuple_decl = 'struct ProviderLease(Root);'
    kani.require(source.splitlines().count(tuple_decl) == 1, 'Minima provider-lease representation changed')
    pieces.append(tuple_decl)
    constants = []
    for text, names in ((source, ('FORMAT', 'HEADER_BYTES', 'LIVE', 'INLINE_PAGES')),
                        (library, ('NODE_BYTES', 'BLOCK_BYTES', 'NODES_PER_BLOCK'))):
        for name in names:
            rows = [line for line in text.splitlines() if line.startswith(('const ' + name + ':', 'pub const ' + name + ':'))]
            kani.require(len(rows) == 1, 'Minima source geometry changed: ' + name)
            constants.append(rows[0])
    collection = complete_item(source, 'impl Collection {')
    collection_methods = [complete_item(collection, marker) for marker in (
        'pub fn new(', 'pub const fn identity(', 'pub fn block_count(', 'pub fn node_capacity(',
        'pub fn validate(', 'pub fn ensure_nodes(', 'pub fn truncate_nodes(', 'fn check_range(',
        'pub fn read_at(', 'fn read_across_blocks(', 'pub fn write_at(', 'fn write_across_blocks(', 'pub fn retire(',
    )]
    arena = complete_item(source, 'impl<M: Memory> Arena<M>')
    arena_methods = [complete_item(arena, marker) for marker in (
        'pub fn root(', 'pub fn hylix_memory(', 'pub fn with_memory<T>', 'pub fn into_memory(',
    )]
    pieces += ['impl Collection {\n' + '\n'.join(collection_methods) + '\n}',
               'impl<M: Memory> Arena<M> {\n' + '\n'.join(arena_methods) + '\n}']
    prefix = ('use crate::{Error,Result};\nuse crate::memory::Memory;\n'
              'use std::alloc::Global as Nyxus;\nuse std::rc::Rc;\nuse core::cell::{Cell,RefCell};\n'
              'type RetainedVec<T> = std::vec::Vec<T, Nyxus>;\n')
    body = prefix + '\n'.join(constants + pieces) + '\n'
    fragments = {'item' + str(index): hashlib.sha256(item.encode()).hexdigest()
                 for index, item in enumerate(constants + pieces)}
    fragments['byte_writer'] = kani.sha(BYTE_WRITER)
    return body, fragments


def staged(suite):
    source, fragments = selected_storage()
    tail = '\n#[cfg(kani)] mod proofs { use super::*;\n'
    tail += 'mod writer { pub(crate) unsafe trait Memory { fn write(&mut self, offset:u64, input:&[u8])->Result<(),()>; }\n'
    tail += 'include!(' + json.dumps(str(BYTE_WRITER)) + '); }\n'
    for name in ('provider.rs', 'support.rs', SUITES[suite][0]):
        tail += 'include!(' + json.dumps(str(PROOFS / 'kani' / name)) + ');\n'
    tail += '}\n'
    files = {'main.rs': ('#![feature(allocator_api)]\n#![allow(dead_code,unexpected_cfgs)]\n'
             'extern crate self as cdk_rsx_platform;\npub mod memory;\n'
             'pub use memory::{MemoryError as Error,MemoryResult as Result};\nmod storage;\nfn main() {}\n').encode(),
             'storage.rs': (source + tail).encode(), 'memory.rs': MEMORY[0].read_bytes()}
    for path in MEMORY[1:]: files['memory/' + path.name] = path.read_bytes()
    return files, fragments


def stage(output, suite):
    files, fragments = staged(suite)
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite):
    files, _ = staged(suite)
    kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
                     for name, data in files.items()), 'Minima pages canonical source changed')


def register():
    for suite, (_, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['minima-pages-' + suite] = names
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['minima-pages-' + suite] = marker

def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}

def directory(label):
    output = kani.TEMP / ('minima-pages-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output

def proof_environment():
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'minima-pages-kani-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    return env, {name: env[name] for name in PROOF_ENVIRONMENT_KEYS}

def proof_command(output, suite):
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(SUITES[suite][1]): argv += ['--harness', name]
    return list(map(str, argv))

def validate_proof_declaration(metadata, output, suite):
    _, settings = proof_environment()
    kani.require(metadata['command'] == proof_command(output, suite)
                 and metadata['environment'] == settings
                 and metadata['manifest_sha256'] == kani.sha(MANIFEST),
                 'Minima pages proof command/settings differ from canonical declaration')

def validate_report(report, suite, code, manifest):
    key = 'minima-pages-' + suite
    result = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        rows = kani.kani_obligations.required(key, SUITES[suite][1], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite][1]))
        expected = [item for values in rows.values() for item in values
                    if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks']
                  if check['status'] == 'Failure']
        kani.require(len(expected) == len(failed) == 1
                     and kani.kani_obligations.check_identity(failed[0]) == expected[0],
                     'Minima pages negative failed away from designated source assertion')
    return result

def check_sources(paths, before, receipt, suite, output, tools):
    receipt.verify()
    kani.require(snapshot(paths) == before, 'Minima pages source changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)

def run(suite):
    register()
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    inventory = manifest()
    kani.kani_obligations.required('minima-pages-' + suite, SUITES[suite][1], manifest=inventory)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments = stage(output, suite)
    env, settings = proof_environment()
    argv = proof_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'binaries': tools,
        'scope': SCOPE, 'sourceFragments': fragments, 'suite': suite, 'command': list(map(str, argv)),
        'manifest_sha256': kani.sha(MANIFEST), 'environment': settings})
    print('MINIMA_PAGES_RUN', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(argv, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'run.exit').write_text(str(result.returncode) + '\n')
    check_sources(paths, before, receipt, suite, output, tools)
    summary = kani.validate_run(output, 'minima-pages-' + suite, result.returncode, manifest=inventory)
    validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, inventory)
    seal = checkpoint_seal.capture(output, kind='minima-pages-kani', qualification={'suite': suite, 'summary': summary})
    print('MINIMA_PAGES_PASS', suite, output, seal, flush=True)
    return output, seal

def native_case(stdout, stderr, code, name):
    expected = 'storage::tests::' + name
    kani.require(type(code) is int and code == 0 and not stderr
                 and '\nrunning 1 test\n' in stdout
                 and ('test ' + expected + ' ... ok\n') in stdout
                 and re.search(r'^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; '
                               r'\d+ filtered out; finished in [0-9.]+s$', stdout, re.M),
                 'Full-SDK native ownership test did not execute exactly its declared case: ' + expected)

def native_artifact(output, rows):
    manifest = SDK / 'crates/cdk-rsx-engine-minima/Cargo.toml'
    artifacts = [row for row in rows if row.get('reason') == 'compiler-artifact'
                 and row.get('executable') and row.get('manifest_path') == str(manifest)
                 and row['target']['name'] == 'cdk_rsx_engine_minima'
                 and row['target']['src_path'] == str(LIB)
                 and row['target']['kind'] == ['lib'] and row['profile']['test'] is True]
    kani.require(len(artifacts) == 1, 'Native ownership build lacks one exact Hylix lib-test binary')
    artifact = Path(artifacts[0]['executable'])
    prefix = output / 'target' / kani.PIN['target'] / 'debug/build/cdk-rsx-engine-minima'
    kani.require(artifact.is_relative_to(prefix), 'Native Minima test binary leaves owned target')
    relative = artifact.relative_to(prefix).as_posix()
    kani.require(re.fullmatch(r'([0-9a-f]{16})/out/cdk_rsx_engine_minima-\1', relative) is not None,
                 'Native Minima binary differs from pinned content-Cargo artifact layout')
    return artifact

def native_commands(cargo):
    metadata = [str(cargo), 'metadata', '--manifest-path', str(SDK / 'Cargo.toml'),
                '--locked', '--offline', '--format-version', '1']
    build = [str(cargo), 'test', '--manifest-path', str(SDK / 'Cargo.toml'), '--locked', '--offline',
             '--target', kani.PIN['target'], '-p', 'cdk-rsx-engine-minima', '--lib',
             '--no-run', '--message-format=json']
    return metadata, build

def validate_native_declaration(metadata, data, cargo, env, sources):
    metadata_command, build_command = native_commands(cargo)
    kani.require(data['metadata_command'] == metadata_command and data['build_command'] == build_command
                 and metadata['environment'] == {name: env[name] for name in NATIVE_ENVIRONMENT_KEYS}
                 and metadata['environmentSources'] == sources,
                 'Minima pages native command/settings differ from canonical declaration')

def native():
    run_receipt.checkout(ROOT)
    paths, output = inputs(native=True), directory('native')
    before = snapshot(paths)
    compiler = native_witness.compiler_identity()
    cargo = (Path(compiler['path']).parent / 'cargo').resolve()
    binaries = {'compiler': compiler, 'cargo': {'path': str(cargo),
                 'sha256': native_witness.executable_hash(cargo)}}
    env, env_sources = stable_authority.native_environment(output, Path(compiler['path']))
    environment = {name: env[name] for name in NATIVE_ENVIRONMENT_KEYS}
    declared = output / 'native-tests.json'
    declared.write_text(json.dumps(NATIVE_TESTS, indent=2) + '\n')
    receipt = run_receipt.write(ROOT, output, {'sources': before,
        'staged': {'native-tests.json': kani.sha(declared)}, 'binaries': binaries,
        'scope': 'finite complete-SDK actual Arena ownership/allocation/frame native tests; '
                 'test-host snapshot restoration is not IC rollback or a formal whole-engine ownership theorem',
        'tests': list(NATIVE_TESTS), 'environment': environment, 'environmentSources': env_sources})
    print('MINIMA_PAGES_NATIVE', output, flush=True)
    metadata_command, build_command = native_commands(cargo)
    metadata = subprocess.run(metadata_command, env=env, cwd=SDK, capture_output=True, text=True, timeout=120)
    (output / 'metadata.stdout').write_text(metadata.stdout)
    (output / 'metadata.stderr').write_text(metadata.stderr)
    (output / 'metadata.exit').write_text(str(metadata.returncode) + '\n')
    kani.require(metadata.returncode == 0, 'Native SDK locked metadata failed: ' + metadata.stderr)
    graph = json.loads(metadata.stdout)
    dependencies = stable_authority.dependency_snapshot(graph, SDK)
    sealed = {name: kani.sha(output / name) for name in ('metadata.stdout', 'metadata.stderr', 'metadata.exit')}

    def unchanged():
        receipt.verify()
        kani.require(snapshot(paths) == before, 'Native ownership SDK/source changed')
        kani.require(native_witness.compiler_identity() == compiler, 'Native ownership compiler changed')
        native_witness.executable_hash(cargo, binaries['cargo']['sha256'])
        kani.require(all(run_receipt.regular(Path(path)) and kani.sha(Path(path)) == digest
                         for path, digest in env_sources.items()), 'Native ownership environment source changed')
        kani.require(stable_authority.dependency_snapshot(graph, SDK) == dependencies,
                     'Native ownership registry dependency changed')
        kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                         for name, digest in sealed.items()), 'Earlier native pages artifact changed')

    unchanged()
    with (output / 'build.stdout').open('w') as stdout, (output / 'build.stderr').open('w') as stderr:
        built = subprocess.run(build_command, env=env, cwd=SDK, stdout=stdout, stderr=stderr, timeout=180)
    (output / 'build.exit').write_text(str(built.returncode) + '\n')
    unchanged()
    kani.require(built.returncode == 0, 'Native full-SDK Minima test compilation failed: ' + str(output))
    rows = [json.loads(line) for line in (output / 'build.stdout').read_text().splitlines()]
    artifact = native_artifact(output, rows)
    sealed.update({name: kani.sha(output / name) for name in ('build.stdout', 'build.stderr', 'build.exit')})
    sealed[str(artifact.relative_to(output))] = native_witness.executable_hash(artifact)
    tests = {}
    for index, name in enumerate(NATIVE_TESTS):
        unchanged()
        command = [str(artifact), '--exact', 'storage::tests::' + name]
        case = subprocess.run(command, env=env, cwd=SDK, capture_output=True, text=True, timeout=30)
        prefix = 'case-' + str(index)
        for suffix, content in (('stdout', case.stdout), ('stderr', case.stderr), ('exit', str(case.returncode) + '\n')):
            (output / (prefix + '.' + suffix)).write_text(content)
        native_case(case.stdout, case.stderr, case.returncode, name)
        sealed.update({prefix + '.' + suffix: kani.sha(output / (prefix + '.' + suffix))
                       for suffix in ('stdout', 'stderr', 'exit')})
        tests[name] = {'command': command, 'prefix': prefix, 'exit': case.returncode}
    unchanged()
    record = {'metadata_command': metadata_command, 'metadata_exit': metadata.returncode,
              'build_command': build_command, 'build_exit': built.returncode, 'tests': tests,
              'artifact': str(artifact.relative_to(output)), 'dependencies': dependencies}
    (output / 'native.json').write_text(json.dumps(record, indent=2) + '\n')
    external = {**dependencies, **env_sources, compiler['path']: compiler['sha256'],
                str(cargo): binaries['cargo']['sha256']}
    seal = checkpoint_seal.capture(output, kind='minima-pages-native', qualification={'cases': len(tests)},
                                   external=external)
    print('MINIMA_PAGES_NATIVE_PASS', output, seal, flush=True)
    return output, seal

def audit_native(output, metadata, seal):
    current = run_receipt.checkout(ROOT)
    record = checkpoint_seal.verify(output, seal, factory=current['factory'], sdk=current['sdk'], tools=metadata['binaries'])
    kani.require(record['kind'] == 'minima-pages-native' and metadata['sources'] == snapshot(inputs(native=True)),
                 'Native ownership source closure changed')
    compiler = native_witness.compiler_identity()
    cargo = (Path(compiler['path']).parent / 'cargo').resolve()
    kani.require(metadata['binaries'] == {'compiler': compiler, 'cargo': {'path': str(cargo),
                 'sha256': native_witness.executable_hash(cargo)}}, 'Native ownership tool identity changed')
    env, sources = stable_authority.native_environment(output, Path(compiler['path']))
    data = json.loads((output / 'native.json').read_text())
    validate_native_declaration(metadata, data, cargo, env, sources)
    graph = json.loads((output / 'metadata.stdout').read_text())
    deps = stable_authority.dependency_snapshot(graph, SDK)
    kani.require(data['dependencies'] == deps and record['external'] == {**deps, **sources,
                 compiler['path']: compiler['sha256'], str(cargo): metadata['binaries']['cargo']['sha256']},
                 'Native ownership external input closure differs')
    kani.require(data['metadata_exit'] == data['build_exit'] == 0
                 and (output / 'metadata.exit').read_text() == (output / 'build.exit').read_text() == '0\n'
                 and set(data['tests']) == set(NATIVE_TESTS) and metadata['tests'] == list(NATIVE_TESTS)
                 and json.loads((output / 'native-tests.json').read_text()) == list(NATIVE_TESTS),
                 'Native ownership execution inventory changed')
    artifact = native_artifact(output, [json.loads(line) for line in (output / 'build.stdout').read_text().splitlines()])
    kani.require(artifact == output / data['artifact'], 'Native ownership selected binary changed')
    native_witness.executable_hash(artifact)
    for index, name in enumerate(NATIVE_TESTS):
        case = data['tests'][name]
        prefix = 'case-' + str(index)
        kani.require(case == {'command': [str(artifact), '--exact', 'storage::tests::' + name],
                             'prefix': prefix, 'exit': 0}, 'Native ownership test command changed')
        code = int((output / (prefix + '.exit')).read_text())
        native_case((output / (prefix + '.stdout')).read_text(),
                    (output / (prefix + '.stderr')).read_text(), code, name)

def audit(output, seal):
    register()
    output = Path(output).resolve()
    metadata = json.loads((output / 'inputs.json').read_text())
    current = run_receipt.checkout(ROOT)
    if 'tests' in metadata:
        audit_native(output, metadata, seal)
        print('MINIMA_PAGES_AUDIT_PASS', output, seal, flush=True)
        return
    kind = 'minima-pages-kani' if 'suite' in metadata else 'minima-pages-body-control'
    record = checkpoint_seal.verify(output, seal, factory=current['factory'], sdk=current['sdk'], tools=metadata['binaries'])
    kani.require(record['kind'] == kind, 'Wrong pages artifact kind')
    paths = inputs()
    kani.require(metadata['sources'] == snapshot(paths), 'Minima pages audit input closure changed')
    if kind == 'minima-pages-kani':
        suite = metadata['suite']
        validate_proof_declaration(metadata, output, suite)
        verify_stage(output, suite)
        _, fragments = staged(suite)
        kani.require(metadata['sourceFragments'] == fragments and metadata['scope'] == SCOPE,
                     'Minima pages source fragments/scope changed')
        kani.kani_install.verify(metadata['binaries'], kani.TEMP)
        code = int((output / 'run.exit').read_text())
        inventory = manifest()
        kani.validate_run(output, 'minima-pages-' + suite, code, manifest=inventory)
        validate_report(json.loads((output / 'result.json').read_text()), suite, code, inventory)
    else:
        files, _ = staged('read_views')
        files['storage.rs'] = files['storage.rs'].replace(b'Ok(core::mem::replace(&mut self.page, Page::EMPTY))', b'Ok(self.page)', 1)
        kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
                         for name, data in files.items()), 'Body-control exact mutation changed')
    print('MINIMA_PAGES_AUDIT_PASS', output, seal, flush=True)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', 'body-control', 'audit', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.minima-pages.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            kani.require(args.output is not None and args.seal_sha256 is not None, 'Audit needs output and original seal SHA256')
            audit(args.output, args.seal_sha256)
            return
        artifacts = []
        if args.suite in ('all', 'native'): artifacts.append(native())
        if args.suite in ('all', 'body-control'): artifacts.append(body_control())
        for suite in SUITES if args.suite == 'all' else (() if args.suite in ('native', 'body-control') else (args.suite,)):
            artifacts.append(run(suite))
        for output, seal in artifacts: audit(output, seal)
        print('MINIMA_PAGES_COHORT', json.dumps({str(output): seal for output, seal in artifacts}), flush=True)


def body_control():
    run_receipt.checkout(ROOT)
    paths, output = inputs(), directory('body-control')
    before = snapshot(paths)
    files, _ = stage(output, 'read_views')
    path = output / 'storage.rs'
    source = path.read_text()
    anchor = 'Ok(core::mem::replace(&mut self.page, Page::EMPTY))'
    kani.require(source.count(anchor) == 2, 'Minima move/disarm source anchors changed')
    path.write_text(source.replace(anchor, 'Ok(self.page)', 1))
    files['storage.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'binaries': {},
        'control': 'resealed omitted raw Block disarm'})
    try:
        verify_stage(output, 'read_views')
    except RuntimeError as error:
        kani.require(str(error) == 'Minima pages canonical source changed', 'Unrelated pages body rejection')
        receipt.verify()
        kani.require(snapshot(paths) == before, 'Page control inputs changed')
        seal = checkpoint_seal.capture(output, kind='minima-pages-body-control', qualification={'status': 'EXPECTED_REJECTION'})
        print('MINIMA_PAGES_BODY_REJECTED', output, seal, flush=True)
        return output, seal
    raise RuntimeError('Missing raw Block disarm was admitted')


if __name__ == '__main__':
    try: main()
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as error:
        print(str(error),file=sys.stderr)
        raise SystemExit(1)
