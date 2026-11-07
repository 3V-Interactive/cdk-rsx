#!/usr/bin/env python3
"""Actual Hylix decoded-cache methods over an explicit exclusive byte-provider seam."""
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
import os
import functools
import signal
import shutil
import tempfile
import creusot
import creusot_report
import allocator_return

import checkpoint_seal
import kani
import native_witness
import run_receipt
import stable_authority
from provider_resource import complete_item

ROOT = kani.ROOT
SDK = ROOT / 'cdk-rsx/ver1'
ARENA = SDK / 'crates/cdk-rsx-engine-hylix/src/arena.rs'
LIB = ARENA.with_name('lib.rs')
PROOFS = ROOT / 'verification/proofs/hylix-histories'
MANIFEST = Path(__file__).with_suffix('.toml')
MEMORY = [kani.PLATFORM / 'memory.rs', *[kani.PLATFORM / ('memory/' + name + '.rs')
           for name in ('error', 'region', 'page_pool')]]
DECLARATIONS = (
    '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Block',
    'impl Block {', 'pub struct Arena<M: Memory>', '#[derive(Clone, Copy)]\nstruct Header',
    '#[derive(Clone, Copy, Default)]\nstruct Slab', 'impl Slab {', 'struct Allocator {',
)
METHODS = (
    'fn persist(&mut self, at: u64, bytes: &[u8])', 'fn cache_slot(at: u64)',
    'fn slab(&self, at: u64)', 'fn flush_slab(&mut self, slot: usize)',
    'fn publish_slabs(&mut self)', 'fn save_slab(&mut self, at: u64, slab: Slab)',
    'fn header_cache_slot(block: Block)', 'fn cached_header(&self, block: Block)',
    'fn cache_header(&self, block: Block, header: Header)',
    'fn invalidate_header(&mut self, block: Block)',
    'fn save_header(&mut self, block: Block, header: Header)', 'fn frame_discard(&self) {',
)
METHODS += ('fn must<T>(&self','fn grow(&mut self','fn take_descriptor(',
            'fn retire_descriptor(','fn link_extent(','fn validate_slab(')
SUITES={
 'graph':('positive.rs',{'arena::proofs::actual_descriptor_issue_relink_retire_and_publish_one_graph'}),
 'edge-negative':('negative.rs',{'arena::proofs::negative_actual_relink_preserves_old_neighbor_key'}),
}
NEGATIVES={'edge-negative':('negative_actual_relink_preserves_old_neighbor_key','NEGATIVE_CONTROL_HYLIX_HISTORY_OLD_NEIGHBOR')}
NATIVE_TESTS=('counter_exhaustion_seals_live_slab_and_replaces_its_identity_on_reuse',
 'cached_tokens_cannot_resurrect_from_imitated_headers_after_empty_slab_coalescing')
SCOPE=('native64 actual selected Arena/Allocator/Slab/Block and16-slot caches; complete descriptor issuance, extent neighbor '
 'relink, exhausted retirement and actual final descriptor publication; one genuine owning initialized8KiB image, protected '
 'descriptor island4096..4608 and three existing512-byte extents4608..6144; fixed coherent admitted graph, one arbitrary '
 'image-byte position/value and caller-held unpublished metadata overlay, never a second physical allocation; '
 'explicit supplied sole Memory/frame/I/O seam, not actual WorkingSet; no full allocator/list/slot/anchor invariant, '
 'arbitrary physical histories, allocation origin, VM/compiler/IC authority or rollback theorem')
BASE_ENVIRONMENT={'PATH':'/run/current-system/sw/bin:/usr/bin:/bin','LANG':'C.UTF-8','LC_ALL':'C.UTF-8',
 'TZ':'UTC','RUSTUP_AUTO_INSTALL':'0','GIT_CONFIG_NOSYSTEM':'1','GIT_CONFIG_GLOBAL':'/dev/null'}


def controlled_helpers(function):
 @functools.wraps(function)
 def call(*args,**kwargs):
  previous=dict(os.environ)
  try:
   os.environ.clear();os.environ.update(BASE_ENVIRONMENT)
   return function(*args,**kwargs)
  finally:
   os.environ.clear();os.environ.update(previous)
 return call


def register():
    for suite, (_, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['hylix-histories-' + suite] = names
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['hylix-histories-' + suite] = marker


def inputs(native=False):
    paths = [ARENA, LIB, *MEMORY, SDK / 'rust-toolchain.toml', MANIFEST,
             *[p for p in (ROOT / 'verification/tools').iterdir()
               if p.is_file() and p.suffix in ('.py', '.toml', '.nix', '.patch')],
             *[p for p in PROOFS.rglob('*') if p.is_file()]]
    if native:
        paths += [ROOT / 'tools/env.sh', SDK / 'tools/env.sh', SDK / '.cargo/config.toml']
        names = subprocess.check_output(['git', '-C', str(ROOT / 'cdk-rsx'), 'ls-files', 'ver1'], text=True).splitlines()
        paths += [ROOT / 'cdk-rsx' / name for name in names if name.endswith(('.rs', '.toml', '.lock'))]
    return list(dict.fromkeys(paths))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def manifest():
    data = tomllib.loads(MANIFEST.read_text())
    files = {str(path.relative_to(ROOT / 'verification/proofs')): path
             for path in (PROOFS / 'kani').glob('*.rs')}
    kani.require(set(data['files']) == set(files), 'Hylix histories proof input inventory changed')
    for name, path in files.items():
        kani.require(kani.sha(path) == data['files'][name], 'Hylix histories proof/support pin changed: ' + name)
        kani.require(re.search(r'\bkani\s*::\s*(?:assume|stub|stub_verified|requires|ensures|modifies)\b',
                              path.read_text()) is None, 'Hylix histories unchecked assumption/stub or contract instrumentation')
    return data


def selected_arena():
    source = ARENA.read_text()
    fragments = {marker: complete_item(source, marker) for marker in DECLARATIONS + METHODS}
    start = source.index('const MAGIC:')
    end = source.index('#[derive(Clone, Copy)]\nstruct Header')
    constants = source[start:end]
    kani.require(constants.count('const DESCRIPTOR_CACHE_ENTRIES: usize = 16;') == 1
                 and constants.count('const HEADER_CACHE_ENTRIES: usize = 16;') == 1,
                 'Hylix histories production geometry changed')
    body = ('use crate::{Error, Result};\nuse crate::memory::Memory;\nuse core::cell::{Cell, RefCell};\n'
            + '\n'.join(fragments[marker] for marker in DECLARATIONS) + '\n' + constants
            + '\nimpl<M: Memory> Arena<M> {\n'
            + '\n'.join(fragments[marker] for marker in METHODS) + '\n}\n')
    fragments['constants'] = constants
    return body, {name: hashlib.sha256(text.encode()).hexdigest() for name, text in fragments.items()}


def staged(suite):
    body, fragments = selected_arena()
    proof = PROOFS / 'kani' / SUITES[suite][0]
    tail = '\n#[cfg(kani)] mod proofs { use super::*; include!(' + json.dumps(str(PROOFS / 'kani/support.rs')) + ');\n'
    tail += 'include!(' + json.dumps(str(proof)) + '); }\n'
    constant = [line for line in LIB.read_text().splitlines() if line.startswith('pub const HYLIX_FORMAT:')]
    kani.require(len(constant) == 1, 'Hylix format constant changed')
    files = {
        'main.rs': ('#![allow(dead_code,unexpected_cfgs)]\nextern crate self as cdk_rsx_platform;\n'
                    'pub mod memory;pub use memory::{MemoryError as Error,MemoryResult as Result};\n'
                    'mod working_set;mod arena;\n' + constant[0] + '\nfn main() {}\n').encode(),
        'arena.rs': (body + tail).encode(),
        'working_set.rs': (PROOFS / 'kani/provider.rs').read_bytes(),
        'memory.rs': MEMORY[0].read_bytes(),
    }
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
                     for name, data in files.items()), 'Hylix histories canonical source changed')


def directory(label):
    output = kani.TEMP / ('hylix-histories-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def proof_environment(output):
 base=kani.environment()
 env=dict(BASE_ENVIRONMENT)
 env.update({name:base[name] for name in ('KANI_HOME','RUSTUP_HOME','RUSTUP_AUTO_INSTALL','RUSTC','CARGO','RUSTUP_TOOLCHAIN','PYTHONDONTWRITEBYTECODE')})
 env.update(PATH=str(kani.KANI/'toolchain/bin')+':'+BASE_ENVIRONMENT['PATH'],CARGO_HOME=str(kani.TEMP/'hylix-histories-cargo-home'),
  RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)',TMPDIR=str(output/'temp'))
 return env,dict(env)


def proof_command(output, suite):
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(SUITES[suite][1]): argv += ['--harness', name]
    return list(map(str, argv))


def validate_proof_declaration(metadata, output, suite):
    _, settings = proof_environment(output)
    kani.require(metadata['command'] == proof_command(output, suite)
                 and metadata['environment'] == settings
                 and metadata['manifest_sha256']==kani.sha(MANIFEST) and metadata['cwd']==str(ROOT)
                 and metadata['scope']==SCOPE and metadata['target']==kani.PIN['target']
                 and metadata['harness_timeout_seconds']==90 and metadata['helper_environment']==BASE_ENVIRONMENT,
                 'Hylix histories proof command/settings differ from canonical declaration')


def validate_report(report, suite, code, manifest):
    key = 'hylix-histories-' + suite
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
                     'Hylix histories negative failed away from designated source assertion')
    return result


def check_sources(paths, before, receipt, suite, output, tools):
    receipt.verify()
    kani.require(snapshot(paths) == before, 'Hylix histories source changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)


@controlled_helpers
def run(suite):
    register()
    original=run_receipt.checkout(ROOT)
    paths=inputs()
    before = snapshot(paths)
    inventory = manifest()
    kani.kani_obligations.required('hylix-histories-' + suite, SUITES[suite][1], manifest=inventory)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments=stage(output,suite)
    (output/'temp').mkdir()
    env, settings = proof_environment(output)
    argv = proof_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {**original,'sources':before,'staged':files,'binaries':tools,'cwd':str(ROOT),'helper_environment':dict(BASE_ENVIRONMENT),
        'scope':SCOPE,'target':kani.PIN['target'],'harness_timeout_seconds':90, 'sourceFragments':fragments, 'suite': suite, 'command': list(map(str, argv)),
        'manifest_sha256': kani.sha(MANIFEST), 'environment': settings})
    print('HYLIX_HISTORIES_RUN', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(argv, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'run.exit').write_text(str(result.returncode) + '\n')
    check_sources(paths, before, receipt, suite, output, tools)
    summary = kani.validate_run(output, 'hylix-histories-' + suite, result.returncode, manifest=inventory)
    validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, inventory)
    seal = checkpoint_seal.capture(output, kind='hylix-histories-kani', qualification={'suite': suite, 'summary': summary})
    print('HYLIX_HISTORIES_PASS', suite, output, seal, flush=True)
    return output, seal


@controlled_helpers
def body_control():
 original=run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);output=directory('body-control')
 files,_=stage(output,'graph');path=output/'arena.rs';source=path.read_text();anchor='after.before = at;'
 kani.require(source.count(anchor)==1,'extent neighbor control anchor changed')
 path.write_text(source.replace(anchor,'after.before = slab.before;'));files['arena.rs']=kani.sha(path)
 receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':files,'binaries':{},'helper_environment':dict(BASE_ENVIRONMENT),
  'control':'resealed wrong successor before key','cwd':str(ROOT)})
 try:verify_stage(output,'graph')
 except RuntimeError as error:
  kani.require(str(error)=='Hylix histories canonical source changed','unrelated graph body rejection')
  receipt.verify();kani.require(snapshot(paths)==before,'graph control inputs changed')
  seal=checkpoint_seal.capture(output,kind='hylix-histories-body-control',qualification={'status':'EXPECTED_REJECTION'})
  print('HYLIX_HISTORIES_BODY_REJECTED',output,seal,flush=True);return output,seal
 raise RuntimeError('altered extent successor admitted')


def native_case(stdout, stderr, code, name):
    expected = 'arena::allocator_tests::' + name
    kani.require(type(code) is int and code == 0 and not stderr
                 and '\nrunning 1 test\n' in stdout
                 and ('test ' + expected + ' ... ok\n') in stdout
                 and re.search(r'^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; '
                               r'\d+ filtered out; finished in [0-9.]+s$', stdout, re.M),
                 'Full-SDK native cache test did not execute exactly its declared case: ' + expected)


def native_artifact(output, rows):
    manifest = SDK / 'crates/cdk-rsx-engine-hylix/Cargo.toml'
    artifacts = [row for row in rows if row.get('reason') == 'compiler-artifact'
                 and row.get('executable') and row.get('manifest_path') == str(manifest)
                 and row['target']['name'] == 'cdk_rsx_engine_hylix'
                 and row['target']['src_path'] == str(LIB)
                 and row['target']['kind'] == ['lib'] and row['profile']['test'] is True]
    kani.require(len(artifacts) == 1, 'Native cache build lacks one exact Hylix lib-test binary')
    artifact = Path(artifacts[0]['executable'])
    prefix = output / 'target' / kani.PIN['target'] / 'debug/build/cdk-rsx-engine-hylix'
    kani.require(artifact.is_relative_to(prefix), 'Native Hylix test binary leaves owned target')
    relative = artifact.relative_to(prefix).as_posix()
    kani.require(re.fullmatch(r'([0-9a-f]{16})/out/cdk_rsx_engine_hylix-\1', relative) is not None,
                 'Native Hylix binary differs from pinned content-Cargo artifact layout')
    return artifact


def native_commands(cargo):
    metadata = [str(cargo), 'metadata', '--manifest-path', str(SDK / 'Cargo.toml'),
                '--locked', '--offline', '--format-version', '1']
    build = [str(cargo), 'test', '--manifest-path', str(SDK / 'Cargo.toml'), '--locked', '--offline',
             '--target', kani.PIN['target'], '-p', 'cdk-rsx-engine-hylix', '--lib',
             '--no-run', '--message-format=json']
    return metadata, build


def validate_native_declaration(metadata, data, cargo, env, sources):
    metadata_command, build_command = native_commands(cargo)
    kani.require(data['metadata_command'] == metadata_command and data['build_command'] == build_command
                 and metadata['environment']==env
                 and metadata['environmentSources'] == sources,
                 'Hylix histories native command/settings differ from canonical declaration')


@controlled_helpers
def native():
    run_receipt.checkout(ROOT)
    paths, output = inputs(native=True), directory('native')
    before = snapshot(paths)
    compiler = native_witness.compiler_identity()
    cargo = (Path(compiler['path']).parent / 'cargo').resolve()
    binaries = {'compiler': compiler, 'cargo': {'path': str(cargo),
                 'sha256': native_witness.executable_hash(cargo)}}
    env, env_sources = stable_authority.native_environment(output, Path(compiler['path']))
    environment=dict(env)
    declared = output / 'native-tests.json'
    declared.write_text(json.dumps(NATIVE_TESTS, indent=2) + '\n')
    receipt = run_receipt.write(ROOT, output, {'sources': before,
        'staged': {'native-tests.json': kani.sha(declared)}, 'binaries': binaries,
        'scope': 'finite complete-SDK actual Arena cache/allocation/frame native tests; '
                 'test-host snapshot restoration is not IC rollback or a formal cache ownership theorem',
        'tests': list(NATIVE_TESTS), 'environment': environment, 'environmentSources': env_sources})
    print('HYLIX_HISTORIES_NATIVE', output, flush=True)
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
        kani.require(snapshot(paths) == before, 'Native cache SDK/source changed')
        kani.require(native_witness.compiler_identity() == compiler, 'Native cache compiler changed')
        native_witness.executable_hash(cargo, binaries['cargo']['sha256'])
        kani.require(all(run_receipt.regular(Path(path)) and kani.sha(Path(path)) == digest
                         for path, digest in env_sources.items()), 'Native cache environment source changed')
        kani.require(stable_authority.dependency_snapshot(graph, SDK) == dependencies,
                     'Native cache registry dependency changed')
        kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                         for name, digest in sealed.items()), 'Earlier native cache artifact changed')

    unchanged()
    with (output / 'build.stdout').open('w') as stdout, (output / 'build.stderr').open('w') as stderr:
        built = subprocess.run(build_command, env=env, cwd=SDK, stdout=stdout, stderr=stderr, timeout=180)
    (output / 'build.exit').write_text(str(built.returncode) + '\n')
    unchanged()
    kani.require(built.returncode == 0, 'Native full-SDK Hylix test compilation failed: ' + str(output))
    rows = [json.loads(line) for line in (output / 'build.stdout').read_text().splitlines()]
    artifact = native_artifact(output, rows)
    sealed.update({name: kani.sha(output / name) for name in ('build.stdout', 'build.stderr', 'build.exit')})
    sealed[str(artifact.relative_to(output))] = native_witness.executable_hash(artifact)
    tests = {}
    for index, name in enumerate(NATIVE_TESTS):
        unchanged()
        command = [str(artifact), '--exact', 'arena::allocator_tests::' + name]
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
    seal = checkpoint_seal.capture(output, kind='hylix-histories-native', qualification={'cases': len(tests)},
                                   external=external)
    print('HYLIX_HISTORIES_NATIVE_PASS', output, seal, flush=True)
    return output, seal


def audit_native(output, metadata, seal):
    current = run_receipt.checkout(ROOT)
    record = checkpoint_seal.verify(output, seal, factory=current['factory'], sdk=current['sdk'], tools=metadata['binaries'])
    kani.require(record['kind'] == 'hylix-histories-native' and metadata['sources'] == snapshot(inputs(native=True)),
                 'Native cache source closure changed')
    compiler = native_witness.compiler_identity()
    cargo = (Path(compiler['path']).parent / 'cargo').resolve()
    kani.require(metadata['binaries'] == {'compiler': compiler, 'cargo': {'path': str(cargo),
                 'sha256': native_witness.executable_hash(cargo)}}, 'Native cache tool identity changed')
    env, sources = stable_authority.native_environment(output, Path(compiler['path']))
    data = json.loads((output / 'native.json').read_text())
    validate_native_declaration(metadata, data, cargo, env, sources)
    graph = json.loads((output / 'metadata.stdout').read_text())
    deps = stable_authority.dependency_snapshot(graph, SDK)
    kani.require(data['dependencies'] == deps and record['external'] == {**deps, **sources,
                 compiler['path']: compiler['sha256'], str(cargo): metadata['binaries']['cargo']['sha256']},
                 'Native cache external input closure differs')
    kani.require(data['metadata_exit'] == data['build_exit'] == 0
                 and (output / 'metadata.exit').read_text() == (output / 'build.exit').read_text() == '0\n'
                 and set(data['tests']) == set(NATIVE_TESTS) and metadata['tests'] == list(NATIVE_TESTS)
                 and json.loads((output / 'native-tests.json').read_text()) == list(NATIVE_TESTS),
                 'Native cache execution inventory changed')
    artifact = native_artifact(output, [json.loads(line) for line in (output / 'build.stdout').read_text().splitlines()])
    kani.require(artifact == output / data['artifact'], 'Native cache selected binary changed')
    native_witness.executable_hash(artifact)
    for index, name in enumerate(NATIVE_TESTS):
        case = data['tests'][name]
        prefix = 'case-' + str(index)
        kani.require(case == {'command': [str(artifact), '--exact', 'arena::allocator_tests::' + name],
                             'prefix': prefix, 'exit': 0}, 'Native cache test command changed')
        code = int((output / (prefix + '.exit')).read_text())
        native_case((output / (prefix + '.stdout')).read_text(),
                    (output / (prefix + '.stderr')).read_text(), code, name)


@controlled_helpers
def audit(output,seal):
    register()
    output = Path(output).resolve()
    metadata = json.loads((output / 'inputs.json').read_text())
    current = run_receipt.checkout(ROOT)
    if 'tests' in metadata:
        audit_native(output, metadata, seal)
        print('HYLIX_HISTORIES_AUDIT_PASS', output, seal, flush=True)
        return
    kind = 'hylix-histories-kani' if 'suite' in metadata else 'hylix-histories-body-control'
    record = checkpoint_seal.verify(output, seal, factory=current['factory'], sdk=current['sdk'], tools=metadata['binaries'])
    kani.require(record['kind'] == kind, 'Wrong cache artifact kind')
    paths = inputs()
    kani.require(metadata['sources'] == snapshot(paths), 'Hylix histories audit input closure changed')
    if kind == 'hylix-histories-kani':
        suite = metadata['suite']
        validate_proof_declaration(metadata, output, suite)
        verify_stage(output, suite)
        _, fragments = staged(suite)
        kani.require(metadata['sourceFragments'] == fragments and metadata['scope'] == SCOPE,
                     'Hylix histories source fragments/scope changed')
        kani.kani_install.verify(metadata['binaries'], kani.TEMP)
        code = int((output / 'run.exit').read_text())
        inventory = manifest()
        kani.validate_run(output, 'hylix-histories-' + suite, code, manifest=inventory)
        validate_report(json.loads((output / 'result.json').read_text()), suite, code, inventory)
    else:
        files, _ = staged('graph')
        files['arena.rs']=files['arena.rs'].replace(b'after.before = at;',b'after.before = slab.before;')
        kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
                         for name, data in files.items()), 'Body-control exact mutation changed')
    print('HYLIX_HISTORIES_AUDIT_PASS', output, seal, flush=True)



DEDUCTIVE_SCOPE=('arbitrary finite descriptor-map metadata replacement; exact source link_extent body with reversible '
 'receiver-type specialization to exclusive Graph and checked HashMap read/write/must seam; same origin field is framed '
 'and protected metadata-island sequence, bounded ordered nonoverlap and reciprocal-link premises are explicit; '
 'checked final metadata client retires exhausted old key and consumes caller-held pending metadata without '
 'creating a second physical allocation; no actual cache/WorkingSet correspondence, provider permission, '
 'allocator-bin/slot/header invariant, arbitrary physical history or I/O-error/IC rollback theorem')


def deductive_files(control=None):
 source=ARENA.read_text()
 slab=complete_item(source,'#[derive(Clone, Copy, Default)]\nstruct Slab')
 link=complete_item(source,'fn link_extent(')
 body=(PROOFS/'creusot/checked.rs').read_text()
 witness=(PROOFS/'creusot/witness.rs').read_text()
 if control=='semantic':witness=witness.replace('// SEMANTIC_CONTROL','proof_assert!(graph.rows@[4224].before==4160u64);')
 if control=='erasure':body=body.replace('after.before = at;','after.before = slab.before;')
 root=('#![feature(allocator_api)]\n#![allow(dead_code)]\n'
  '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little endian only");\n'
  'use creusot_std::prelude::*;\nuse creusot_std::prelude::{Clone,Default};\nuse std::collections::HashMap;\n'
  +slab+'\nconst COUNTER_MAX:u32=(1<<24)-1;\n'
  +'struct Graph {rows:HashMap<u64,Slab>,origin:u64}\n'
  +'impl Graph {#[trusted]\n'+link+'\n}\n'
  +'include!("stdlib.rs");\ninclude!("model.rs");\n#[path="checked.rs"]mod checked;\n'
  +'use checked::*;\n#[path="witness.rs"]mod witness;\n')
 result={'src/lib.rs':root.encode(),'src/checked.rs':body.encode(),'src/witness.rs':witness.encode()}
 for name in ('model.rs','stdlib.rs'):result['src/'+name]=(PROOFS/'creusot'/name).read_bytes()
 for name in ('Cargo.toml','Cargo.lock','why3find.json'):result[name]=(creusot.PROOF_DIR/name).read_bytes()
 return result


def deductive_environment(output):
 env=dict(BASE_ENVIRONMENT);tool=creusot.TOOL.resolve().name
 env.update(PATH=str(creusot.TOOL/'bin')+':'+BASE_ENVIRONMENT['PATH'],CARGO_HOME=str(creusot.INSTALL/'cargo-home'),
  CARGO_TARGET_DIR=str(creusot.INSTALL/'targets'/tool),XDG_CACHE_HOME=str(creusot.INSTALL/'cache'/tool),
  XDG_CONFIG_HOME=str(creusot.INSTALL/'config'),TMPDIR=str(output/'temp'))
 return env


def process(output,label,command,env,cap,cwd=None):
 cwd=output if cwd is None else cwd
 with (output/(label+'.stdout')).open('w') as out,(output/(label+'.stderr')).open('w') as err:
  child=subprocess.Popen(command,cwd=cwd,env=dict(env),stdout=out,stderr=err,start_new_session=True)
  capped=False
  try:code=child.wait(cap)
  except subprocess.TimeoutExpired:
   capped=True;os.killpg(child.pid,signal.SIGTERM)
   try:code=child.wait(5)
   except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL);code=child.wait()
 record={'command':command,'cwd':str(cwd),'environment':dict(env),'returncode':code,'capped':capped,'timeout_seconds':cap}
 (output/(label+'.process.json')).write_text(json.dumps(record,indent=2)+'\n')
 (output/(label+'.exit')).write_text(str(code)+'\n')
 (output/(label+'.log')).write_text((output/(label+'.stdout')).read_text()+(output/(label+'.stderr')).read_text())
 return code,capped


@controlled_helpers
def deductive_pilot(control=None):
 original=run_receipt.checkout(ROOT);before=snapshot(inputs());creusot.validate_source();creusot.validate_binaries()
 output=directory('deductive-'+str(control));(output/'temp').mkdir()
 for name,data in deductive_files(control).items():
  path=output/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
 env=deductive_environment(output)
 cmd=list(map(str,[creusot.TOOL/'bin/cargo-creusot','creusot','--erasure-check=error','--only=coma','--','--locked','--offline','--target',kani.PIN['target']]))
 print('K_DEDUCTIVE_PILOT',output,flush=True)
 code,capped=process(output,'translate',cmd,env,180)
 kani.require(snapshot(inputs())==before and run_receipt.checkout(ROOT)==original,'pilot source changed')
 print('K_PILOT_EXIT',code,capped,output,flush=True)
 return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', 'body-control', 'audit', 'deductive-pilot', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.hylix-histories.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            kani.require(args.output is not None and args.seal_sha256 is not None, 'Audit needs output and original seal SHA256')
            audit(args.output, args.seal_sha256)
            return
        if args.suite=='deductive-pilot':deductive_pilot();return
        artifacts = []
        if args.suite in ('all', 'native'): artifacts.append(native())
        if args.suite in ('all', 'body-control'): artifacts.append(body_control())
        for suite in SUITES if args.suite == 'all' else (() if args.suite in ('native', 'body-control') else (args.suite,)):
            artifacts.append(run(suite))
        for output, seal in artifacts: audit(output, seal)
        print('HYLIX_HISTORIES_COHORT', json.dumps({str(output): seal for output, seal in artifacts}), flush=True)


if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print(str(error), file=sys.stderr)
        raise SystemExit(1)
