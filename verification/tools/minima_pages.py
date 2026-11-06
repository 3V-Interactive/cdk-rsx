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
MEMORY = [kani.PLATFORM / 'memory.rs', *[kani.PLATFORM / ('memory/' + name + '.rs')
           for name in ('error', 'region', 'page_pool')]]
SUITES = {
    'history': ('history.rs', {'storage::proofs::projected_directory_retirement_reuses_same_real_page_resource'}),
    'drop': ('drop.rs', {'storage::proofs::projected_nonempty_collection_drop_releases_only_its_owned_page'}),
    'borrow': ('borrow.rs', {'storage::proofs::actual_raw_block_borrow_validates_live_or_retired_owner'}),
}
NEGATIVES = {
    'transfer-negative': ('negative_disarmed_transfer_releases_its_page', 'NEGATIVE_CONTROL_MINIMA_TRANSFER_RELEASE'),
    'owner-negative': ('negative_retired_directory_owner_remains_live', 'NEGATIVE_CONTROL_MINIMA_DIRECTORY_OWNER'),
    'generation-negative': ('negative_directory_reuse_accepts_old_generation', 'NEGATIVE_CONTROL_MINIMA_DIRECTORY_GENERATION'),
    'neighbor-negative': ('negative_directory_retirement_releases_linear_neighbor', 'NEGATIVE_CONTROL_MINIMA_DIRECTORY_NEIGHBOR'),
}
for name,(function,_) in NEGATIVES.items():
    SUITES[name] = ('negative.rs', {'storage::proofs::' + function})
NATIVE_TESTS = ('positive', 'duplicate-view')
NATIVE = PROOFS / 'native'

SCOPE = ('native64 source-selected ownership algorithms with explicit exclusive-Authority receiver/resource projection; '
         'actual Authority/CollectionId/Owner/Slot/Page/PageDirectory/Vec types, Global for Nyxus; '
         'one fresh real initialized4-page exclusive slice split into header/raw/directory/linear resources; '
         'supplied2-owner/3-live-page embedding and concrete independent generations; consumed raw transfer/disarm, '
         'actual directory mutation, selected truncation/retirement and dirty unpublished physical reservation; '
         'address identity stands for supplied same Root, proof-only resource wrappers/threaded Authority and explicit Drop-body calls; '
         'no actual Block/Collection representation, mutating Rc/RefCell refinement, clear/publication, startup/fresh growth, '
         'Nyxus origin, arbitrary histories, final provider teardown or Wasm/IC rollback theorem')

BORROW_SCOPE = ('native64 unchanged actual Root/Block/BlockRef with Rc/RefCell/Vec, Global for Nyxus; '
                'one supplied genuine initialized4-page sole byte image and admitted2-owner/3-live-slot/linear embedding; '
                'one actual retained addressable Root/Block/byte owner, concrete generations with live-or-retired owner state; '
                'actual Block::borrow/private geometry and complete Root::validate_block read-only behavior; '
                'no Arena/Shared mutation, constructor/retirement execution, mutating Rc/RefCell refinement, '
                'Nyxus origin, arbitrary histories, provider teardown, physical stable-world construction or Wasm/IC theorem')
NATIVE_SCOPE = ('finite complete-SDK actual2-owner/directory/raw Block/linear ownership and provider lifetime history; '
                'native host witness, no IC rollback or formal whole-engine ownership theorem')


def scope(suite):
    return BORROW_SCOPE if suite == 'borrow' else SCOPE

PROOF_ENVIRONMENT_KEYS = ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN',
                          'RUSTUP_AUTO_INSTALL', 'RUSTC', 'CARGO', 'KANI_HOME', 'PATH',
                          'PYTHONDONTWRITEBYTECODE')
NATIVE_ENVIRONMENT_KEYS = ('CARGO_HOME', 'CARGO_TARGET_DIR', 'TMPDIR', 'RUSTFLAGS', 'RUSTUP_HOME',
                           'RUSTUP_AUTO_INSTALL', 'CARGO_BUILD_TARGET', 'CARGO_UNSTABLE_CHECKSUM_FRESHNESS',
                           'CARGO_BUILD_FINGERPRINT', 'RUSTC', 'RUSTDOC', 'CARGO_NET_OFFLINE', 'PATH')


def inputs(native=False):
    paths = [PRODUCT, LIB, *MEMORY, SDK / 'rust-toolchain.toml', MANIFEST,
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
        if path.name in ('resources.rs', 'borrow.rs'):
            assumption = 'kani::assume(bytes.len() == 4 * BLOCK_BYTES as usize);'
            kani.require(text.count(assumption) == 1, 'Minima supplied byte-resource shape changed')
            text = text.replace(assumption, '')
        kani.require(re.search(r'\bkani\s*::\s*(?:assume|stub|stub_verified|requires|ensures|modifies)\b', text) is None,
                     'Minima pages unchecked algorithm assumption/stub or contract instrumentation')
    return data


def replace_exact(text, old, new, count=1):
    kani.require(count > 0 and text.count(old) == count, 'Minima receiver projection anchor changed: ' + old)
    positions = [match.start() for match in re.finditer(re.escape(old), text)]
    mapped = text.replace(old, new)
    restored = mapped
    for index in reversed(range(len(positions))):
        at = positions[index] + index * (len(new) - len(old))
        kani.require(restored[at:at + len(new)] == new, 'Minima projected edit moved')
        restored = restored[:at] + old + restored[at + len(new):]
    kani.require(restored == text, 'Minima projection is not reversible')
    return mapped


def selected_storage():
    source, library = PRODUCT.read_text(), LIB.read_text()
    constants = [line for text in (source, library) for line in text.splitlines()
                 if any(line.startswith(prefix + name + ':') for prefix in ('const ', 'pub const ')
                        for name in ('LIVE', 'INLINE_PAGES', 'NODE_BYTES', 'BLOCK_BYTES', 'NODES_PER_BLOCK'))]
    kani.require(len(constants) == 5, 'Minima projection geometry changed')
    declarations = [minima_owner.declaration(source, marker) for marker in (
        'pub struct CollectionId {', 'struct Owner {', 'struct Slot {', 'struct Page {')]
    declarations += [complete_item(source, marker) for marker in (
        'impl Page {', 'struct Authority {', '#[repr(C)]\nstruct PageDirectory',
        'impl PageDirectory {', 'impl core::ops::Index<usize> for PageDirectory')]
    original, projected = {}, {}
    root = complete_item(source, 'impl Root {')
    for name, signature, mutable in (
        ('owner', 'fn selected_owner(authority: &mut Authority, domain:u64) -> Result<CollectionId>', True),
        ('validate', 'fn selected_validate(authority: &Authority, domain:u64, id:CollectionId) -> Result<()>', False),
        ('release', 'fn selected_release(authority: &mut Authority, page:Page)', True),
        ('retire_owner', 'fn selected_retire_owner(authority: &mut Authority, id:CollectionId)', True)):
        item = complete_item(root, 'fn ' + name + '(')
        body = item[item.index('{')+1:item.rfind('}')]
        binding = '        let ' + ('mut ' if mutable else '') + 'authority = self.inner.authority.borrow' + ('_mut' if mutable else '') + '();\n'
        kani.require(body.count(binding) == 1, 'Minima exclusive borrow boundary changed')
        mapped = body.replace(binding, '')
        if name in ('owner', 'validate'):
            mapped = replace_exact(mapped, 'self.inner.domain', 'domain')
        kani.require('self.' not in mapped, 'Unbound projected Root receiver')
        original[name], projected[name] = item, signature + ' {' + mapped + '}\n'
    operations = (
        ('into_page', complete_item(complete_item(source, 'impl Block {'), 'fn into_page('),
         'fn selected_into_page(page:&mut Page, supplied_root:*const Authority, supplied_owner:CollectionId, root:*const Authority, owner:CollectionId) -> Result<Page>',
         [('root.same(&self.authority.root)', 'core::ptr::eq(root, supplied_root)'),
          ('self.authority.owner', 'supplied_owner'), ('&mut self.page', 'page')]),
        ('block_drop', complete_item(source, 'impl Drop for Block {'),
         'fn selected_block_drop(authority:&mut Authority, page:Page)',
         [('self.page', 'page'), ('self.authority.root.release(page)', 'selected_release(authority, page)')]),
        ('collection_drop', complete_item(source, 'impl Drop for Collection {'),
         'fn selected_collection_drop(blocks:&mut PageDirectory, authority:&mut Authority, owner:CollectionId)',
         [('self.blocks', 'blocks'), ('self.authority.root.release(blocks[index])', 'selected_release(authority, blocks[index])'),
          ('self.authority.root.retire_owner(self.authority.owner)', 'selected_retire_owner(authority, owner)')]),
        ('truncate', complete_item(complete_item(source, 'impl Collection {'), 'pub fn truncate_nodes('),
         'fn selected_truncate(directory:&mut PageDirectory, authority:&mut Authority, nodes:u64) -> Result<()>',
         [('        self.validate(storage)?;\n', ''), ('self.blocks', 'directory'),
          ('self.authority.root.release(directory[index])', 'selected_release(authority, directory[index])')]),
    )
    for name, item, signature, changes in operations:
        method = complete_item(item, 'fn drop(') if name.endswith('_drop') else item
        body = method[method.index('{')+1:method.rfind('}')]
        for old, new in changes:
            if new:
                body = replace_exact(body, old, new, body.count(old))
            else:
                kani.require(body.count(old) == 1, 'Minima projected same-authority validation boundary changed')
                body = body.replace(old, '')
        kani.require('self.' not in body and 'storage' not in body, 'Unbound projected ownership receiver')
        original[name], projected[name] = item, signature + ' {' + body + '}\n'
    shared = complete_item(source, 'impl<M: Memory> Shared<M>')
    claim = complete_item(shared, 'fn claim(&self)')
    a = claim.index('        let reused = authority.free != 0;')
    b = claim.index('        let mut memory = self.memory.borrow_mut();')
    planning = claim[a:b]
    a = claim.index('            authority.free = authority.slots[(physical - 1) as usize].next_free;')
    b = claim.index('            Self::clear(&mut *memory, physical);')
    update = claim[a:b]
    original['claim_prefix'], original['reuse_metadata'] = planning, update
    projected['claim_prefix'] = 'fn selected_claim_prefix(authority:&Authority)->Result<(bool,u64,u64)> {\n' + planning + '\nOk((reused,physical,generation))\n}'
    projected['reuse_metadata'] = 'fn selected_reuse_metadata(authority:&mut Authority,physical:u64,generation:u64) {\n' + update + '\n}'
    prefix = ('use crate::{Error,Result};\nuse std::alloc::Global as Nyxus;\n'
              'type RetainedVec<T> = std::vec::Vec<T, Nyxus>;\n')
    body = prefix + '\n'.join(constants + declarations + list(projected.values())) + '\n'
    fragments = {'original_' + key: hashlib.sha256(value.encode()).hexdigest() for key,value in original.items()}
    fragments.update({'projected_' + key: hashlib.sha256(value.encode()).hexdigest() for key,value in projected.items()})
    fragments.update({'declaration' + str(i):hashlib.sha256(value.encode()).hexdigest() for i,value in enumerate(constants + declarations)})
    return body, fragments


def actual_borrow_storage():
    source, library = PRODUCT.read_text(), LIB.read_text()
    declarations = minima_owner.fragments(source)
    constants = [line for text in (source,library) for line in text.splitlines()
                 if line.startswith(('const LIVE:', 'pub const BLOCK_BYTES:'))]
    kani.require(len(constants) == 2, 'Actual raw borrow geometry changed')
    prefix = ('use crate::{Error,Result};\nuse std::alloc::Global as Nyxus;\n'
              'use std::rc::Rc; use core::cell::{Cell,RefCell};\n'
              'type RetainedVec<T> = std::vec::Vec<T, Nyxus>;\n')
    fragments = {'actual_borrow_' + str(i):hashlib.sha256(value.encode()).hexdigest()
                 for i,value in enumerate(constants + declarations)}
    return prefix + '\n'.join(constants + declarations), fragments


def staged(suite):
    source, fragments = actual_borrow_storage() if suite == 'borrow' else selected_storage()
    tail = '\n#[cfg(kani)] mod proofs { use super::*;\n'
    for name in ((SUITES[suite][0],) if suite == 'borrow' else ('resources.rs', SUITES[suite][0])):
        tail += 'include!(' + json.dumps(str(PROOFS / 'kani' / name)) + ');\n'
    tail += '}\n'
    files = {'main.rs': ('#![feature(allocator_api)]\n#![allow(dead_code,unexpected_cfgs)]\n'
             'mod error; pub use error::{MemoryError as Error,MemoryResult as Result};\nmod storage;\nfn main() {}\n').encode(),
             'storage.rs': (source + tail).encode(), 'error.rs': MEMORY[1].read_bytes()}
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
        'scope': scope(suite), 'sourceFragments': fragments, 'suite': suite, 'command': list(map(str, argv)),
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
    if name == 'positive':
        kani.require(type(code) is int and code == 0 and not stderr
                     and stdout == 'STABLE_AUTHORITY_NATIVE_OK\n', 'Native complete owning history failed')
    else:
        kani.require(name == 'duplicate-view' and type(code) is int and code == 101 and not stdout
                     and stderr.count('panicked at') == 1 and stderr.count('Hylix virtual memory already leased') == 1
                     and 'unreachable' not in stderr, 'Native virtual-lease rejection moved')


def native_artifact(output, rows):
    project = output / 'project'
    artifacts = [row for row in rows if row.get('reason') == 'compiler-artifact'
                 and row.get('executable') and row.get('manifest_path') == str(project / 'Cargo.toml')
                 and row['target']['name'] == 'stable-authority-witness'
                 and row['target']['src_path'] == str(project / 'main.rs')
                 and row['target']['kind'] == ['bin'] and row['profile']['test'] is False]
    kani.require(len(artifacts) == 1, 'Native history lacks one exact full-SDK owning binary')
    artifact = Path(artifacts[0]['executable'])
    prefix = output / 'target' / kani.PIN['target'] / 'debug'
    kani.require(artifact.is_relative_to(prefix), 'Native owning binary leaves its private target')
    kani.require(artifact.name == 'stable-authority-witness', 'Native owning executable identity changed')
    return artifact


def native_commands(cargo, output):
    project = output / 'project'
    metadata = [str(cargo), 'metadata', '--manifest-path', str(project / 'Cargo.toml'),
                '--locked', '--offline', '--format-version', '1']
    build = [str(cargo), 'build', '--manifest-path', str(project / 'Cargo.toml'), '--locked', '--offline',
             '--target', kani.PIN['target'], '--bin', 'stable-authority-witness', '--message-format=json']
    return metadata, build


def native_stage(output):
    files = stable_authority.native_sources(NATIVE)
    for name,data in files.items():
        path = output / 'project' / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    return {'project/' + name:kani.sha(output / 'project' / name) for name in files}


def verify_native_stage(output):
    files = stable_authority.native_sources(NATIVE)
    kani.require(all(run_receipt.regular(output / 'project' / name)
                 and (output / 'project' / name).read_bytes() == data for name,data in files.items()),
                 'Native owning canonical source relocation changed')


def validate_native_declaration(metadata, data, cargo, env, sources, output):
    metadata_command, build_command = native_commands(cargo, output)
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
    staged = native_stage(output)
    declared = output / 'native-tests.json'
    declared.write_text(json.dumps(NATIVE_TESTS, indent=2) + '\n')
    receipt = run_receipt.write(ROOT, output, {'sources': before,
        'staged': {**staged, 'native-tests.json': kani.sha(declared)}, 'binaries': binaries,
        'scope': NATIVE_SCOPE,
        'tests': list(NATIVE_TESTS), 'environment': environment, 'environmentSources': env_sources})
    print('MINIMA_PAGES_NATIVE', output, flush=True)
    metadata_command, build_command = native_commands(cargo, output)
    metadata = subprocess.run(metadata_command, env=env, cwd=output / 'project', capture_output=True, text=True, timeout=120)
    (output / 'metadata.stdout').write_text(metadata.stdout)
    (output / 'metadata.stderr').write_text(metadata.stderr)
    (output / 'metadata.exit').write_text(str(metadata.returncode) + '\n')
    kani.require(metadata.returncode == 0, 'Native SDK locked metadata failed: ' + metadata.stderr)
    graph = json.loads(metadata.stdout)
    dependencies = stable_authority.dependency_snapshot(graph, output / 'project')
    sealed = {name: kani.sha(output / name) for name in ('metadata.stdout', 'metadata.stderr', 'metadata.exit')}

    def unchanged():
        receipt.verify()
        verify_native_stage(output)
        kani.require(snapshot(paths) == before, 'Native ownership SDK/source changed')
        kani.require(native_witness.compiler_identity() == compiler, 'Native ownership compiler changed')
        native_witness.executable_hash(cargo, binaries['cargo']['sha256'])
        kani.require(all(run_receipt.regular(Path(path)) and kani.sha(Path(path)) == digest
                         for path, digest in env_sources.items()), 'Native ownership environment source changed')
        kani.require(stable_authority.dependency_snapshot(graph, output / 'project') == dependencies,
                     'Native ownership registry dependency changed')
        kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                         for name, digest in sealed.items()), 'Earlier native pages artifact changed')

    unchanged()
    with (output / 'build.stdout').open('w') as stdout, (output / 'build.stderr').open('w') as stderr:
        built = subprocess.run(build_command, env=env, cwd=output / 'project', stdout=stdout, stderr=stderr, timeout=180)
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
        command = [str(artifact)] + ([] if name == 'positive' else [name])
        case = subprocess.run(command, env=env, cwd=output / 'project', capture_output=True, text=True, timeout=30)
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
    kani.require(record['kind'] == 'minima-pages-native' and metadata['scope'] == NATIVE_SCOPE
                 and metadata['sources'] == snapshot(inputs(native=True)),
                 'Native ownership source closure changed')
    compiler = native_witness.compiler_identity()
    cargo = (Path(compiler['path']).parent / 'cargo').resolve()
    kani.require(metadata['binaries'] == {'compiler': compiler, 'cargo': {'path': str(cargo),
                 'sha256': native_witness.executable_hash(cargo)}}, 'Native ownership tool identity changed')
    env, sources = stable_authority.native_environment(output, Path(compiler['path']))
    data = json.loads((output / 'native.json').read_text())
    validate_native_declaration(metadata, data, cargo, env, sources, output)
    verify_native_stage(output)
    graph = json.loads((output / 'metadata.stdout').read_text())
    deps = stable_authority.dependency_snapshot(graph, output / 'project')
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
        kani.require(case == {'command': [str(artifact)] + ([] if name == 'positive' else [name]),
                             'prefix': prefix, 'exit': 0 if name == 'positive' else 101}, 'Native ownership test command changed')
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
        kani.require(metadata['sourceFragments'] == fragments and metadata['scope'] == scope(suite),
                     'Minima pages source fragments/scope changed')
        kani.kani_install.verify(metadata['binaries'], kani.TEMP)
        code = int((output / 'run.exit').read_text())
        inventory = manifest()
        kani.validate_run(output, 'minima-pages-' + suite, code, manifest=inventory)
        validate_report(json.loads((output / 'result.json').read_text()), suite, code, inventory)
    else:
        files, _ = staged('history')
        files['storage.rs'] = files['storage.rs'].replace(b'Ok(core::mem::replace(page, Page::EMPTY))', b'Ok(*page)', 1)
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
    files, _ = stage(output, 'history')
    path = output / 'storage.rs'
    source = path.read_text()
    anchor = 'Ok(core::mem::replace(page, Page::EMPTY))'
    kani.require(source.count(anchor) == 1, 'Minima move/disarm source anchors changed')
    path.write_text(source.replace(anchor, 'Ok(*page)', 1))
    files['storage.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'binaries': {},
        'control': 'resealed omitted raw Block disarm'})
    try:
        verify_stage(output, 'history')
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
