#!/usr/bin/env python3
"""Actual Hylix Pool/Buffer ownership over the unchanged 64-KiB backing."""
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

import hylix_publication as publication
import kani
import native_witness
import run_receipt

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/hylix-pool'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {
    'new': ('new.rs', {'working_set::proofs::actual_pool_construction_initializes_the_first_complete_slot'}),
    'lifetime': ('lifetime.rs', {'working_set::proofs::actual_last_buffer_keeps_pool_alive_then_destroys_the_owner'}),
    'reuse': ('reuse.rs', {'working_set::proofs::actual_two_slot_loans_drop_and_nonzero_reuse_preserve_the_neighbor'}),
    'full-research': ('full.rs', {'working_set::proofs::actual_full_pool_refuses_without_mutating_or_unpinning_live_slots'}),
}
NEGATIVES = {
    'initialization-negative': ('negative_first_initialized_byte_is_nonzero', 'NEGATIVE_CONTROL_HYLIX_POOL_INITIALIZATION'),
    'reuse-negative': ('negative_initialized_reuse_zeroes_old_nonzero_byte', 'NEGATIVE_CONTROL_HYLIX_POOL_REUSE_ZERO'),
    'release-negative': ('negative_released_slot_remains_reserved', 'NEGATIVE_CONTROL_HYLIX_POOL_RELEASE'),
    'neighbor-negative': ('negative_neighbor_changes_after_disjoint_write', 'NEGATIVE_CONTROL_HYLIX_POOL_NEIGHBOR'),
}
for label, (name, _) in NEGATIVES.items():
    SUITES[label] = ('negative.rs', {'working_set::proofs::' + name})
SCOPE = ('native64; complete unchanged actual WorkingSet/context and Memory source plus actual Block/Storage declarations; '
         'actual Pool::new/acquire/pointer, pooled Buffer::bytes/bytes_mut/drop at 512-byte slots, real u128 masks and '
         '64-KiB MaybeUninit backing; constructed first/two-slot and last-owner histories; full128-slot formal route remains unqualified research/native only; ordinary Box/Rc/UnsafeCell native memory and allocation semantics; '
         'no HashMap/FIFO/cache refill or dirty/Arena/Store publication, stable-world origin, IC rollback or Wasm theorem')


def register():
    for suite, (_, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['hylix-pool-' + suite] = names
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['hylix-pool-' + suite] = marker


def inputs():
    return list(dict.fromkeys([*publication.inputs(), Path(__file__), MANIFEST,
        *sorted(path for path in PROOFS.rglob('*') if path.is_file())]))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def staged(suite):
    if suite == 'native':
        tail = '\npub mod pool_native { use super::*; include!(' + json.dumps(str(PROOFS / 'native/client.rs')) + '); }\n'
    else:
        tail = '\n#[cfg(kani)] mod proofs { use super::*; include!(' + json.dumps(str(PROOFS / 'kani' / SUITES[suite][0])) + '); }\n'
    storage, fragments = publication.storage_source()
    entry = 'working_set::pool_native::run();' if suite == 'native' else ''
    files = {
        'main.rs': ('#![allow(dead_code,unexpected_cfgs)]\nextern crate self as cdk_rsx_platform;\n'
                    'pub mod memory;pub use memory::{MemoryError as Error,MemoryResult as Result};\n'
                    'mod storage;pub use storage::{Storage,Block};mod context;mod working_set;\n'
                    'fn main(){' + entry + '}\n').encode(),
        'working_set.rs': publication.WORKING.read_bytes() + tail.encode(),
        'context.rs': publication.CONTEXT.read_bytes(),
        'storage.rs': storage.encode(),
        'memory.rs': publication.COMPONENTS[0].read_bytes(),
    }
    for path in publication.COMPONENTS[1:]:
        files['memory/' + path.name] = path.read_bytes()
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
                     for name, data in files.items()), 'Hylix pool exact source changed')


def directory(label):
    output = kani.TEMP / ('hylix-pool-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def validate_report(report, suite, code, manifest):
    key = 'hylix-pool-' + suite
    summary = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key, SUITES[suite][1], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite][1]))
        designated = [item for rows in required.values() for item in rows
                      if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks']
                  if check['status'] == 'Failure']
        kani.require(len(designated) == 1 and len(failed) == 1
                     and kani.kani_obligations.check_identity(failed[0]) == designated[0],
                     'Hylix pool negative failed away from designated source assertion')
    return summary


def unchanged(paths, before, receipt, suite, output, tools=None):
    receipt.verify()
    kani.require(snapshot(paths) == before, 'Hylix pool source changed')
    verify_stage(output, suite)
    if tools is not None:
        kani.kani_install.verify(tools, kani.TEMP)


def run(suite):
    register()
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    manifest_bytes = MANIFEST.read_bytes()
    kani.require(kani.sha(MANIFEST) == before[str(MANIFEST.relative_to(ROOT))], 'Hylix pool manifest changed')
    manifest = tomllib.loads(manifest_bytes.decode())
    kani.kani_obligations.required('hylix-pool-' + suite, SUITES[suite][1], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'hylix-pool-kani-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(SUITES[suite][1]):
        argv += ['--harness', name]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'scope': SCOPE, 'sourceFragments': fragments, 'suite': suite, 'command': list(map(str, argv)),
        'manifest_sha256': kani.sha(MANIFEST), 'environment': {name: env[name] for name in
        ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')}})
    print('Hylix pool', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, argv)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    unchanged(paths, before, receipt, suite, output, tools)
    for name in ('result.json', 'run.log'):
        kani.require(run_receipt.regular(output / name), 'Missing/symlinked Hylix pool output: ' + name)
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    print(json.dumps({'suite': suite, 'status': 'EXPERIMENTAL_UNQUALIFIED' if suite.endswith('-research') else kani.result_status('hylix-pool-' + suite),
                      'summary': summary, 'output': str(output)}), flush=True)
    return output


def body_control():
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    output = directory('body-control')
    files, _ = stage(output, 'reuse')
    path = output / 'working_set.rs'
    source = path.read_text()
    anchor = 'self.free.set(free & !bit);'
    kani.require(source.count(anchor) == 1, 'Hylix pool source anchor changed')
    path.write_text(source.replace(anchor, 'self.free.set(free);'))
    files['working_set.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files,
        'control': 'resealed actual Pool::acquire free-bit reservation mutation'})
    try:
        verify_stage(output, 'reuse')
    except RuntimeError as error:
        kani.require(str(error) == 'Hylix pool exact source changed', 'Unrelated pool body rejection')
        receipt.verify()
        kani.require(snapshot(paths) == before, 'Pool body-control inputs changed')
        print('EXPECTED_HYLIX_POOL_BODY_REJECTION', output, flush=True)
        return output
    raise RuntimeError('Changed Hylix pool body admitted')


def native():
    run_receipt.checkout(ROOT)
    paths = inputs()
    before, compiler = snapshot(paths), native_witness.compiler_identity()
    output = directory('native')
    files, fragments = stage(output, 'native')
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'compiler': compiler,
        'sourceFragments': fragments, 'scope': SCOPE + '; finite native full-128-slot and two-loan consumer'})
    env = native_witness.environment(Path(compiler['path']))
    artifact = output / 'witness'
    command = [compiler['path'], '--edition=2024', '--target', kani.PIN['target'], '-Cpanic=unwind',
               output / 'main.rs', '-o', artifact]
    with (output / 'compile.log').open('w') as log:
        built = subprocess.run(list(map(str, command)), cwd=output, env=env,
                               stdout=log, stderr=subprocess.STDOUT, timeout=120)
    unchanged(paths, before, receipt, 'native', output)
    kani.require(native_witness.compiler_identity() == compiler, 'Native pool compiler changed')
    kani.require(built.returncode == 0 and run_receipt.regular(artifact) and os.access(artifact, os.X_OK),
                 'Hylix pool native compile failed')
    native_witness.creusot.require_no_fatal_diagnostics((output / 'compile.log').read_text(), ())
    sealed = {name: kani.sha(output / name) for name in ('witness', 'compile.log')}
    with (output / 'run.stdout').open('w') as stdout, (output / 'run.stderr').open('w') as stderr:
        ran = subprocess.run([str(artifact)], cwd=output, env=env, stdout=stdout, stderr=stderr, timeout=30)
    unchanged(paths, before, receipt, 'native', output)
    kani.require(native_witness.compiler_identity() == compiler, 'Native pool compiler changed after execution')
    kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                     for name, digest in sealed.items()), 'Native pool artifact changed')
    kani.require(ran.returncode == 0 and (output / 'run.stdout').read_text() == 'HYLIX_POOL_NATIVE_OK\n'
                 and (output / 'run.stderr').read_text() == '', 'Hylix pool native client failed')
    artifacts = {**files, **sealed, **{name: kani.sha(output / name) for name in ('run.stdout', 'run.stderr')}}
    (output / 'native.json').write_text(json.dumps({'checkout': native_witness.checkout_identity(),
        'sources': before, 'compiler': compiler, 'artifacts': artifacts, 'scope': SCOPE + '; native only'}, indent=2) + '\n')
    kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                     for name, digest in artifacts.items()), 'Native pool final inventory changed')
    print('HYLIX_POOL_NATIVE_PASS', output, flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', 'body-control', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.hylix-pool.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all', 'native'):
            native()
        if args.suite in ('all', 'body-control'):
            body_control()
        for suite in (label for label in SUITES if not label.endswith('-research')) if args.suite == 'all' else (() if args.suite in ('native', 'body-control') else (args.suite,)):
            run(suite)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Hylix pool refused:', error, file=sys.stderr)
        sys.exit(1)
