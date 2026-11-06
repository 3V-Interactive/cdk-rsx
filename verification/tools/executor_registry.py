#!/usr/bin/env python3
"""Actual executor registry transitions with real empty context/container types."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import os
import subprocess
import sys
import tomllib
import uuid

import kani
import native_witness
from provider_resource import complete_item
import run_receipt
import stable_authority

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/executor-registry'
MANIFEST = Path(__file__).with_suffix('.toml')
EXECUTOR = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-executor'
REGISTRY = EXECUTOR / 'src/method_registry.rs'
MACHINERY = EXECUTOR / 'src/machinery.rs'
CONTEXT_ITEMS = (
    '#[derive(Clone, Debug)]\npub(crate) struct MethodContext',
    'impl MethodContext',
    '#[derive(Copy, Clone, Eq, PartialEq, Debug)]\npub(crate) enum ContextKind',
    'new_key_type! {',
)
SUITES = {
    'inline': ('inline.rs', {'method_registry::proofs::actual_inline_constructor_mutation_and_stale_removal'}),
    'overflow': ('overflow.rs', {'method_registry::proofs::actual_overflow_free_chain_and_neighbor_contexts',
                                 'method_registry::proofs::actual_inline_preference_with_live_overflow_neighbor',
                                 'method_registry::proofs::actual_two_overflow_frees_form_exact_lifo_chain'}),
    'generation': ('generation.rs', {'method_registry::proofs::actual_supplied_inline_generation_transition_and_retirement',
                                     'method_registry::proofs::actual_supplied_overflow_generation_transition_and_retirement'}),
}
NEGATIVES = {
    'stale-negative': ('negative_removed_identity_still_resolves', 'NEGATIVE_CONTROL_EXECUTOR_STALE_ID'),
    'double-negative': ('negative_context_removed_twice', 'NEGATIVE_CONTROL_EXECUTOR_DOUBLE_REMOVE'),
    'live-negative': ('negative_removal_preserves_live_count', 'NEGATIVE_CONTROL_EXECUTOR_LIVE_COUNT'),
    'free-negative': ('negative_overflow_removal_preserves_frontier_head', 'NEGATIVE_CONTROL_EXECUTOR_FREE_HEAD'),
    'generation-negative': ('negative_exhausted_generation_wraps_into_same_slot', 'NEGATIVE_CONTROL_EXECUTOR_GENERATION_ALIAS'),
}
for label, (name, _) in NEGATIVES.items():
    SUITES[label] = ('negative.rs', {'method_registry::proofs::' + name})
SCOPE = ('native64; complete unchanged MethodRegistry source, exact actual MethodContext/ContextKind/TaskId declarations '
         'and constructors, real locked SmallVec/VecDeque/slotmap types; real empty queues only; arbitrary usize handles; '
         'Default histories bounded to inline plus two overflow slots, exact live/free chain and stale identities; '
         'separately supplied well-formed two-live-slot arbitrary nonzero u32 generation seed, no constructor reachability '
         'after billions of operations or arbitrary-history inductive invariant; allocation success native Rust semantics; '
         'no futures/polling, MethodHandle drop, TLS, callbacks, cancellation/destructor reentrancy, OOM/IC/Wasm theorem')


def register():
    for suite, (_, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['executor-registry-' + suite] = names
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['executor-registry-' + suite] = marker


def inputs():
    helpers = [path for path in (ROOT / 'verification/tools').iterdir()
               if path.is_file() and path.suffix in ('.py', '.toml', '.nix', '.patch')]
    return list(dict.fromkeys([REGISTRY, MACHINERY, EXECUTOR / 'src/lib.rs', EXECUTOR / 'Cargo.toml',
        ROOT / 'cdk-rsx/ver1/Cargo.toml', ROOT / 'cdk-rsx/ver1/Cargo.lock', *helpers,
        *native_witness.INPUTS, *sorted(path for path in PROOFS.rglob('*') if path.is_file())]))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def staged(suite):
    original = MACHINERY.read_text()
    fragments = {anchor: complete_item(original, anchor) for anchor in CONTEXT_ITEMS}
    context = ('use std::collections::VecDeque;\nuse slotmap::new_key_type;\nuse smallvec::SmallVec;\n'
               + '\n'.join(fragments.values()) + '\n'
               + 'pub(crate) fn empty_queues(value:&MethodContext)->bool { value.tasks.is_empty() && value.wakeups.is_empty() }\n')
    tail = ('\n' + ('pub(crate) mod native' if suite == 'native' else 'mod proofs') + ' { use super::*;\n'
            + 'include!(' + json.dumps(str(PROOFS / 'kani/support.rs')) + ');\n'
            + 'include!(' + json.dumps(str(PROOFS / ('native/client.rs' if suite == 'native' else 'kani/' + SUITES[suite][0]))) + '); }\n')
    if suite != 'native': tail = '\n#[cfg(kani)]' + tail
    entry = 'method_registry::native::run();' if suite == 'native' else ''
    files = {'Cargo.toml': (PROOFS / 'cargo/Cargo.toml').read_bytes(),
             'main.rs': ('#![allow(dead_code,unexpected_cfgs)]\nmod machinery;mod method_registry;\nfn main(){' + entry + '}\n').encode(),
             'method_registry.rs': REGISTRY.read_bytes() + tail.encode(),
             'machinery.rs': context.encode()}
    lock = PROOFS / 'cargo/Cargo.lock'
    if lock.exists(): files['Cargo.lock'] = lock.read_bytes()
    return files, fragments


def stage(output, suite):
    files, fragments = staged(suite)
    for name, data in files.items(): (output / name).write_bytes(data)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite):
    files, _ = staged(suite)
    kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
                     for name, data in files.items()), 'Executor registry exact source changed')


def directory(label):
    output = kani.TEMP / ('executor-registry-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    (output / 'temp').mkdir()
    return output


def environment(output, compiler=None):
    env = kani.environment() if compiler is None else native_witness.environment(Path(compiler['path']))
    home = kani.TEMP / 'product-cargo-home'
    kani.require(home.is_dir() and not home.is_symlink(), 'Preprovisioned private registry cache is required')
    env.update(CARGO_HOME=str(home), CARGO_NET_OFFLINE='true', CARGO_TARGET_DIR=str(output / 'target'),
               TMPDIR=str(output / 'temp'), RUSTFLAGS='-A dead_code --check-cfg=cfg(test)' if compiler is None else '-Cpanic=unwind')
    if compiler is not None:
        for name in ('CARGO', 'RUSTUP_TOOLCHAIN', 'CARGO_BUILD_TARGET'):
            env.pop(name, None)
    return env


def cargo_identity(compiler=None):
    cargo = (kani.KANI / 'toolchain/bin/cargo' if compiler is None else Path(compiler['path']).parent / 'cargo').resolve()
    return {'path': str(cargo), 'sha256': native_witness.executable_hash(cargo)}


def metadata(output, env, cargo):
    command = [cargo['path'], 'metadata', '--manifest-path', str(output / 'Cargo.toml'), '--locked', '--offline', '--format-version=1']
    with (output / 'metadata.json').open('w') as stdout, (output / 'metadata.stderr').open('w') as stderr:
        result = subprocess.run(command, cwd=output, env=env, stdout=stdout, stderr=stderr, timeout=60)
    (output / 'metadata-exit.json').write_text(json.dumps({'command': command, 'exit_code': result.returncode}) + '\n')
    kani.require(result.returncode == 0 and (output / 'metadata.stderr').read_text() == '', 'Executor locked offline metadata failed')
    graph = json.loads((output / 'metadata.json').read_text())
    packages = {(package['name'], package['version']) for package in graph['packages']}
    kani.require(packages == {('executor-registry-verification', '0.0.0'), ('slotmap', '1.1.1'),
                             ('smallvec', '1.15.1'), ('version_check', '0.9.5')}, 'Executor exact dependency closure changed')
    return graph, stable_authority.dependency_snapshot(graph, output)


def validate_report(report, suite, code, manifest):
    key = 'executor-registry-' + suite
    summary = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key, SUITES[suite][1], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite][1]))
        designated = [item for rows in required.values() for item in rows
                      if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks'] if check['status'] == 'Failure']
        kani.require(len(designated) == 1 and len(failed) == 1
                     and kani.kani_obligations.check_identity(failed[0]) == designated[0],
                     'Executor negative failed away from designated source assertion')
    return summary


def unchanged(paths, before, receipt, suite, output, graph, dependencies, tools=None, cargo=None, compiler=None):
    receipt.verify()
    kani.require(snapshot(paths) == before, 'Executor registry source changed')
    verify_stage(output, suite)
    kani.require(stable_authority.dependency_snapshot(graph, output) == dependencies, 'Executor dependency source changed')
    if tools is not None: kani.kani_install.verify(tools, kani.TEMP)
    if compiler is not None: kani.require(native_witness.compiler_identity() == compiler, 'Executor native compiler changed')
    if cargo is not None: kani.require(cargo_identity(compiler) == cargo, 'Executor Cargo changed')


def run(suite):
    register()
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    manifest = tomllib.loads(MANIFEST.read_text())
    kani.kani_obligations.required('executor-registry-' + suite, SUITES[suite][1], manifest=manifest)
    tools, cargo = kani.kani_install.capture(kani.TEMP), cargo_identity()
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = environment(output)
    graph, dependencies = metadata(output, env, cargo)
    argv = [kani.LAUNCHER / 'cargo-kani', '--manifest-path', output / 'Cargo.toml',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(SUITES[suite][1]): argv += ['--harness', name]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'cargo': cargo, 'dependencies': dependencies, 'scope': SCOPE, 'sourceFragments': fragments, 'suite': suite,
        'command': list(map(str, argv)), 'manifest_sha256': kani.sha(MANIFEST),
        'environment': {name: env[name] for name in ('CARGO_HOME', 'CARGO_TARGET_DIR', 'CARGO_NET_OFFLINE', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')}})
    unchanged(paths, before, receipt, suite, output, graph, dependencies, tools, cargo)
    print('Executor registry', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, argv)), cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=600)
    (output / 'process-exit.json').write_text(json.dumps({'exit_code': result.returncode}) + '\n')
    unchanged(paths, before, receipt, suite, output, graph, dependencies, tools, cargo)
    for name in ('result.json', 'run.log'):
        kani.require(run_receipt.regular(output / name), 'Missing/symlinked executor output: ' + name)
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    record = {'suite': suite, 'status': kani.result_status('executor-registry-' + suite), 'summary': summary,
              'exit_code': result.returncode, 'outputs': {name: kani.sha(output / name) for name in
                ('result.json', 'run.log', 'process-exit.json', 'metadata.json', 'metadata.stderr', 'metadata-exit.json')}}
    (output / 'qualification.json').write_text(json.dumps(record, indent=2) + '\n')
    print(json.dumps({**record, 'output': str(output)}), flush=True)
    return output


BODY_CONTROLS = {
    'generation-body-control': ('slot.generation = id.generation.get().checked_add(1).and_then(NonZeroU32::new);',
                                'slot.generation = Some(id.generation);'),
    'free-body-control': ('self.free_head = id.slot;', 'self.free_head = free_head;'),
}


def body_control(label):
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    output = directory(label)
    files, _ = stage(output, 'overflow')
    path = output / 'method_registry.rs'
    anchor, mutation = BODY_CONTROLS[label]
    source = path.read_text()
    kani.require(source.count(anchor) == 1, 'Executor body-control source anchor changed')
    path.write_text(source.replace(anchor, mutation))
    files['method_registry.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'control': label})
    try:
        verify_stage(output, 'overflow')
    except RuntimeError as error:
        kani.require(str(error) == 'Executor registry exact source changed', 'Unrelated executor body rejection')
        receipt.verify()
        kani.require(snapshot(paths) == before, 'Executor body-control sources changed')
        print('EXPECTED_EXECUTOR_BODY_REJECTION', label, output, flush=True)
        return output
    raise RuntimeError('Changed executor body admitted')


def native():
    run_receipt.checkout(ROOT)
    paths = inputs()
    before, compiler = snapshot(paths), native_witness.compiler_identity()
    cargo = cargo_identity(compiler)
    output = directory('native')
    files, fragments = stage(output, 'native')
    env = environment(output, compiler)
    graph, dependencies = metadata(output, env, cargo)
    command = [cargo['path'], 'build', '--manifest-path', str(output / 'Cargo.toml'), '--locked', '--offline']
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'compiler': compiler, 'cargo': cargo,
        'dependencies': dependencies, 'scope': SCOPE + '; finite native 128 rounds of 17 slots plus boundary generation seeds',
        'sourceFragments': fragments, 'command': command,
        'environment': {name: env[name] for name in ('CARGO_HOME', 'CARGO_TARGET_DIR', 'CARGO_NET_OFFLINE', 'RUSTFLAGS', 'RUSTC')}})
    with (output / 'compile.stdout').open('w') as stdout, (output / 'compile.stderr').open('w') as stderr:
        built = subprocess.run(command, cwd=output, env=env, stdout=stdout, stderr=stderr, timeout=120)
    (output / 'compile-exit.json').write_text(json.dumps({'exit_code': built.returncode}) + '\n')
    unchanged(paths, before, receipt, 'native', output, graph, dependencies, cargo=cargo, compiler=compiler)
    artifact = output / 'target/debug/executor-registry-verification'
    kani.require(built.returncode == 0 and run_receipt.regular(artifact) and os.access(artifact, os.X_OK), 'Executor native build failed')
    native_witness.creusot.require_no_fatal_diagnostics((output / 'compile.stderr').read_text(), ())
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in sorted((output / 'target').rglob('*')) if path.is_file()}
    kani.require(all(not (output / name).is_symlink() for name in artifacts), 'Symlinked native executor artifact')
    with (output / 'run.stdout').open('w') as stdout, (output / 'run.stderr').open('w') as stderr:
        ran = subprocess.run([str(artifact)], cwd=output, env=env, stdout=stdout, stderr=stderr, timeout=30)
    unchanged(paths, before, receipt, 'native', output, graph, dependencies, cargo=cargo, compiler=compiler)
    kani.require(ran.returncode == 0 and (output / 'run.stdout').read_text() == 'EXECUTOR_REGISTRY_NATIVE_OK\n'
                 and (output / 'run.stderr').read_text() == '', 'Executor native client failed')
    artifacts.update({name: kani.sha(output / name) for name in ('compile.stdout', 'compile.stderr', 'compile-exit.json',
        'metadata.json', 'metadata.stderr', 'metadata-exit.json', 'run.stdout', 'run.stderr')})
    kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                     for name, digest in artifacts.items()), 'Executor native artifact changed')
    record = {'checkout': native_witness.checkout_identity(), 'sources': before, 'compiler': compiler, 'cargo': cargo,
        'dependencies': dependencies, 'artifacts': {**files, **artifacts}, 'metadata_exit_code': 0,
        'compile_exit_code': built.returncode, 'run_exit_code': ran.returncode, 'scope': SCOPE + '; native only'}
    (output / 'native.json').write_text(json.dumps(record, indent=2) + '\n')
    print('EXECUTOR_REGISTRY_NATIVE_PASS', output, flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', *BODY_CONTROLS, *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.executor-registry.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all', 'native'): native()
        for label in BODY_CONTROLS if args.suite == 'all' else (args.suite,) if args.suite in BODY_CONTROLS else ():
            body_control(label)
        for suite in SUITES if args.suite == 'all' else (args.suite,) if args.suite in SUITES else ():
            run(suite)


if __name__ == '__main__':
    try:
        main()
    except (OSError, RuntimeError, subprocess.CalledProcessError, subprocess.TimeoutExpired, KeyError, ValueError, TypeError) as error:
        print(str(error), file=sys.stderr)
        raise SystemExit(1)
