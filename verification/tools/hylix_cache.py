#!/usr/bin/env python3
"""Actual Hylix decoded-cache methods over an explicit exclusive byte-provider seam."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import re
import subprocess
import sys
import tomllib
import uuid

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
PROOFS = ROOT / 'verification/proofs/hylix-cache'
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
POSITIVES = (
    'actual_slab_codec_round_trip',
    'actual_descriptor_collision_preserves_pending_and_publishes_before_reuse',
    'actual_unscoped_save_and_invalid_descriptor_reads',
    'actual_header_exact_keys_invalidation_reuse_and_save',
    'actual_discard_clears_pending_caches_without_publication',
)
SUITES = {name.removeprefix('actual_'): ('positive.rs', {'arena::proofs::' + name})
          for name in POSITIVES}
NEGATIVES = {
    'key-negative': ('negative_header_slot_is_enough_for_identity', 'NEGATIVE_CONTROL_HYLIX_CACHE_EXACT_KEY'),
    'invalidation-negative': ('negative_retired_header_remains_cached', 'NEGATIVE_CONTROL_HYLIX_CACHE_INVALIDATION'),
    'eviction-negative': ('negative_dirty_victim_was_not_published', 'NEGATIVE_CONTROL_HYLIX_CACHE_DIRTY_EVICTION'),
}
for label, (name, _) in NEGATIVES.items():
    SUITES[label] = ('negative.rs', {'arena::proofs::' + name})
NATIVE_TESTS = (
    'bounded_descriptor_cache_hits_and_collisions_preserve_exact_keys_and_reassignment',
    'dirty_descriptor_survives_immutable_collision_and_flushes_before_mutable_replacement',
    'read_only_descriptor_save_aborts_before_changing_cached_metadata',
    'partial_descriptor_finish_failure_aborts_and_host_restores_complete_snapshot',
    'discard_and_drop_never_flush_pending_decoded_descriptors',
    'cached_headers_track_bounds_reuse_and_read_only_resize_without_backing_reads',
    'fixed_slab_header_keys_spread_and_exact_invalidation_preserves_a_colliding_live_key',
    'cached_tokens_cannot_resurrect_from_imitated_headers_after_empty_slab_coalescing',
)
SCOPE = ('native64 exact selected Arena/Block/Header/Slab/Allocator declarations, production16-slot arrays, '
         'complete actual descriptor/header-cache methods and Slab codec, supplied owning8192-byte '
         'Memory plus provider frame/I/O behavior; concrete collision histories with symbolic descriptor '
         'fields/header generations and actual byte writes; no actual WorkingSet/hash-map/allocator '
         'construction, whole-engine invariant, IC authority, compiler or Wasm/IC refinement theorem')


def register():
    for suite, (_, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['hylix-cache-' + suite] = names
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['hylix-cache-' + suite] = marker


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


def selected_arena():
    source = ARENA.read_text()
    fragments = {marker: complete_item(source, marker) for marker in DECLARATIONS + METHODS}
    start = source.index('const MAGIC:')
    end = source.index('#[derive(Clone, Copy)]\nstruct Header')
    constants = source[start:end]
    kani.require(constants.count('const DESCRIPTOR_CACHE_ENTRIES: usize = 16;') == 1
                 and constants.count('const HEADER_CACHE_ENTRIES: usize = 16;') == 1,
                 'Hylix cache production geometry changed')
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
                     for name, data in files.items()), 'Hylix cache canonical source changed')


def directory(label):
    output = kani.TEMP / ('hylix-cache-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def validate_report(report, suite, code, manifest):
    key = 'hylix-cache-' + suite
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
                     'Hylix cache negative failed away from designated source assertion')
    return result


def check_sources(paths, before, receipt, suite, output, tools):
    receipt.verify()
    kani.require(snapshot(paths) == before, 'Hylix cache source changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)


def run(suite):
    register()
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    manifest = tomllib.loads(MANIFEST.read_text())
    kani.kani_obligations.required('hylix-cache-' + suite, SUITES[suite][1], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'hylix-cache-kani-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(SUITES[suite][1]): argv += ['--harness', name]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'binaries': tools,
        'scope': SCOPE, 'sourceFragments': fragments, 'suite': suite, 'command': list(map(str, argv)),
        'manifest_sha256': kani.sha(MANIFEST), 'environment': {name: env[name] for name in
        ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')}})
    print('HYLIX_CACHE_RUN', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, argv)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'run.exit').write_text(str(result.returncode) + '\n')
    check_sources(paths, before, receipt, suite, output, tools)
    summary = kani.validate_run(output, 'hylix-cache-' + suite, result.returncode, manifest=manifest)
    validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    seal = checkpoint_seal.capture(output, kind='hylix-cache-kani', qualification={'suite': suite, 'summary': summary})
    print('HYLIX_CACHE_PASS', suite, output, seal, flush=True)
    return output, seal


def body_control():
    run_receipt.checkout(ROOT)
    paths, output = inputs(), directory('body-control')
    before = snapshot(paths)
    files, _ = stage(output, 'header_exact_keys_invalidation_reuse_and_save')
    path = output / 'arena.rs'
    source = path.read_text()
    anchor = 'if *cached == block {'
    kani.require(source.count(anchor) == 1, 'Hylix exact key body anchor changed')
    path.write_text(source.replace(anchor, 'if cached.generation == block.generation {'))
    files['arena.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'binaries': {},
        'control': 'resealed omitted allocation offset from cached header comparison'})
    try:
        verify_stage(output, 'header_exact_keys_invalidation_reuse_and_save')
    except RuntimeError as error:
        kani.require(str(error) == 'Hylix cache canonical source changed', 'Unrelated cache body rejection')
        receipt.verify()
        kani.require(snapshot(paths) == before, 'Cache control inputs changed')
        seal = checkpoint_seal.capture(output, kind='hylix-cache-body-control', qualification={'status': 'EXPECTED_REJECTION'})
        print('HYLIX_CACHE_BODY_REJECTED', output, seal, flush=True)
        return output, seal
    raise RuntimeError('Altered Hylix exact-key comparison admitted')


def audit(output, seal):
    register()
    output = Path(output).resolve()
    metadata = json.loads((output / 'inputs.json').read_text())
    current = run_receipt.checkout(ROOT)
    kind = 'hylix-cache-kani' if 'suite' in metadata else 'hylix-cache-body-control'
    record = checkpoint_seal.verify(output, seal, factory=current['factory'], sdk=current['sdk'], tools=metadata['binaries'])
    kani.require(record['kind'] == kind, 'Wrong cache artifact kind')
    paths = inputs()
    kani.require(metadata['sources'] == snapshot(paths), 'Hylix cache audit input closure changed')
    if kind == 'hylix-cache-kani':
        suite = metadata['suite']
        verify_stage(output, suite)
        _, fragments = staged(suite)
        kani.require(metadata['sourceFragments'] == fragments and metadata['scope'] == SCOPE,
                     'Hylix cache source fragments/scope changed')
        kani.kani_install.verify(metadata['binaries'], kani.TEMP)
        code = int((output / 'run.exit').read_text())
        kani.validate_run(output, 'hylix-cache-' + suite, code, manifest=tomllib.loads(MANIFEST.read_text()))
        validate_report(json.loads((output / 'result.json').read_text()), suite, code, tomllib.loads(MANIFEST.read_text()))
    else:
        files, _ = staged('header_exact_keys_invalidation_reuse_and_save')
        files['arena.rs'] = files['arena.rs'].replace(b'if *cached == block {', b'if cached.generation == block.generation {')
        kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
                         for name, data in files.items()), 'Body-control exact mutation changed')
    print('HYLIX_CACHE_AUDIT_PASS', output, seal, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'body-control', 'audit', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.hylix-cache.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            kani.require(args.output is not None and args.seal_sha256 is not None, 'Audit needs output and original seal SHA256')
            audit(args.output, args.seal_sha256)
            return
        artifacts = []
        if args.suite in ('all', 'body-control'): artifacts.append(body_control())
        for suite in SUITES if args.suite == 'all' else (() if args.suite == 'body-control' else (args.suite,)):
            artifacts.append(run(suite))
        for output, seal in artifacts: audit(output, seal)
        print('HYLIX_CACHE_COHORT', json.dumps({str(output): seal for output, seal in artifacts}), flush=True)


if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print(str(error), file=sys.stderr)
        raise SystemExit(1)
