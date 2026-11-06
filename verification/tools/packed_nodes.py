#!/usr/bin/env python3
"""Exact production Hylix packed-node movement over owning native byte vectors."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import subprocess
import sys
import tomllib
import uuid

import kani
import run_receipt
import checkpoint_seal
from provider_resource import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/packed-nodes'
SDK = ROOT / 'cdk-rsx/ver1/crates'
MAP = SDK / 'cdk-rsx-collections/src/hylix/map.rs'
ARENA = SDK / 'cdk-rsx-engine-hylix/src/arena.rs'
CODEC = ARENA.with_name('codec.rs')
MANIFEST = Path(__file__).with_suffix('.toml')
METHODS = ('encoded_size', 'key_offset', 'value_offset', 'children_at',
           'empty_encoded', 'write_encoded', 'allocate_encoded', 'open_entry',
           'encode_entry', 'truncate_encoded', 'copy_entry', 'copy_child',
           'close_entry', 'merge_encoded', 'split_overflow')
SUITES = {
    'open': ('movement.rs', 'open_preserves_every_surviving_plane_byte'),
    'close': ('movement.rs', 'close_preserves_every_surviving_plane_byte'),
    'truncate': ('movement.rs', 'truncate_preserves_exact_prefix'),
    'copy-entry': ('movement.rs', 'copy_entry_changes_only_selected_pair'),
    'copy-child': ('movement.rs', 'copy_child_changes_only_selected_identity_bytes'),
    'merge': ('movement.rs', 'merge_preserves_concatenated_planes'),
    'split': ('split.rs', 'overflow_split_and_rejoin_preserve_source_order'),
    'open-negative': ('negative.rs', 'negative_open_does_not_shift_rows'),
    'value-negative': ('negative.rs', 'negative_copy_uses_adjacent_value'),
    'child-negative': ('negative.rs', 'negative_merge_duplicates_first_right_child'),
}
NEGATIVES = {
    'open-negative': 'NEGATIVE_PACKED_OPEN_UNSHIFTED_ROW',
    'value-negative': 'NEGATIVE_PACKED_COPY_WRONG_VALUE',
    'child-negative': 'NEGATIVE_PACKED_MERGE_DUPLICATE_CHILD',
}
SCOPE = (
    'native64; exact selected production Map<u8,u8> packed-node methods, actual Vec<u8>, '
    'capacity31/degree16/582-byte allocation/600-byte transient overflow and 16-byte Block; '
    'source-selected Codec/HylixValue traits, u8 and u64 scalar codecs, Block declaration/codec; '
    'arbitrary initialized native byte images with explicitly constructed header/count/leaf and real reserved600-byte input Vec workspaces; '
    'symbolic valid row/child/byte observers for bounded local sequence transitions; '
    'successful supplied two-allocation Storage recorder for owning split/remove/merge; '
    'no general B-tree history/order, nested-value lifetime/drop/allocator origin, actual stable '
    'provider/cache copy refinement, source tree admission, Store, compiler/VM or IC theorem; '
    'Storage trait projects allocate/write and unused codec policy hash is supplied zero')


def register():
    for suite, (_, function) in SUITES.items():
        kani.EXPECTED_HARNESSES['packed-nodes-' + suite] = {'proofs::' + function}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['packed-nodes-' + suite] = marker


def inputs():
    helpers = [path for path in (ROOT / 'verification/tools').iterdir()
               if path.is_file() and path.suffix in ('.py', '.toml', '.nix', '.patch')]
    return list(dict.fromkeys([MAP, ARENA, CODEC, MANIFEST,
        ROOT / 'cdk-rsx/ver1/rust-toolchain.toml', *helpers,
        *sorted(path for path in PROOFS.rglob('*') if path.is_file())]))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def selected_source():
    """Select unchanged bodies; only absent, unused trait surface is projected."""
    source, arena, codec = MAP.read_text(), ARENA.read_text(), CODEC.read_text()
    fragments = {}

    def take(text, marker, label=None):
        item = complete_item(text, marker)
        fragments[label or marker] = hashlib.sha256(item.encode()).hexdigest()
        return item

    constants = []
    for name in ('NODE_HEADER', 'TARGET_NODE'):
        lines = [line for line in source.splitlines() if line.startswith('const ' + name + ':')]
        kani.require(len(lines) == 1, 'Packed-node global geometry changed')
        constants += lines
        fragments[name] = hashlib.sha256(lines[0].encode()).hexdigest()
    implementation = take(source, 'impl<K: HylixValue, V: HylixValue> Map<K, V> {\n    const CAPACITY:')
    start, end = implementation.index('    const CAPACITY:'), implementation.index('    pub const fn new()')
    geometry = implementation[start:end]
    kani.require(geometry.count('const ') == 3 and 'const DEGREE:' in geometry and 'const NODE_SIZE:' in geometry,
                 'Packed-node associated geometry changed')
    fragments['Map::geometry'] = hashlib.sha256(geometry.encode()).hexdigest()
    selected = [take(source, 'pub struct Map<K: HylixValue, V: HylixValue> {'),
                take(source, 'struct EncodedNode {'), take(source, 'struct Promotion {')]
    selected += ['impl<K: HylixValue,V: HylixValue> Map<K,V> {', geometry]
    selected += [take(source, 'fn ' + name + '(', 'Map::' + name) for name in METHODS if name != 'split_overflow']
    selected += ['}', take(source, 'pub trait Key<Q: ?Sized = Self>: HylixValue {'),
                 take(source, 'impl<T: HylixValue + Ord> Key<T> for T {'),
                 'impl<K: Key<K>, V: HylixValue> Map<K,V> {',
                 take(source, 'fn split_overflow(', 'Map::split_overflow'), '}']
    codecs = [take(codec, 'pub trait Codec: Sized {'),
              take(codec, "pub unsafe trait HylixValue: Codec + 'static {"),
              take(codec, 'macro_rules! scalars {'), 'scalars!(u64);',
              take(codec, 'impl Codec for u8 {'), take(codec, 'unsafe impl HylixValue for u8 {')]
    blocks = [take(arena, '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Block'),
              take(arena, 'impl Block {'), take(arena, 'impl Codec for Block {'),
              take(arena, 'unsafe impl HylixValue for Block {')]
    program = ('use core::{marker::PhantomData,cmp::Ordering};\n'
        + '\n'.join(constants + codecs + blocks) + '\n'
        + 'pub trait Storage {fn allocate(&mut self,len:u64)->Result<Block>;'
          'fn write(&mut self,block:Block,at:u64,bytes:&[u8])->Result<()>;}\n'
        + '\n'.join(selected) + '\n')
    return program, fragments


def staged(suite):
    source, fragments = selected_source()
    filename = SUITES[suite][0]
    return {'main.rs': ('#![allow(dead_code,unexpected_cfgs)]\nextern crate core;\n'
        + 'extern crate self as cdk_rsx_source_policy;\n'
          '#[macro_export] macro_rules! source_policy {($($token:tt)*) => {[0u8;32]};}\n'
        + source + '\ninclude!(' + json.dumps(str(PROOFS / 'support.rs')) + ');\n'
        + '#[cfg(kani)] mod proofs { include!(' + json.dumps(str(PROOFS / 'kani' / filename)) + '); }\n'
        + 'fn main() {}\n').encode()}, fragments


def stage(output, suite):
    files, fragments = staged(suite)
    for name, data in files.items():
        (output / name).write_bytes(data)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite):
    files, _ = staged(suite)
    kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
                     for name, data in files.items()), 'Packed-node exact source changed')


def directory(label):
    output = kani.TEMP / ('packed-nodes-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def command(output, suite):
    return list(map(str, [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact',
        '--harness', 'proofs::' + SUITES[suite][1], '--export-json', output / 'result.json']))


def validate_report(report, suite, code, manifest):
    key = 'packed-nodes-' + suite
    summary = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key, {'proofs::' + SUITES[suite][1]}, manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
        designated = [item for rows in required.values() for item in rows
                      if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks']
                  if check['status'] == 'Failure']
        kani.require(len(designated) == len(failed) == 1
                     and kani.kani_obligations.check_identity(failed[0]) == designated[0],
                     'Packed-node negative failed away from designated source assertion')
    return summary


def seal(output, metadata):
    return checkpoint_seal.capture(output, kind='packed-nodes', qualification=metadata)


def environment(output):
    env = kani.environment()
    env['CARGO_HOME'] = str(output / 'cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    return env


def run(suite):
    register()
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    manifest = tomllib.loads(MANIFEST.read_text())
    required = kani.kani_obligations.required('packed-nodes-' + suite,
        {'proofs::' + SUITES[suite][1]}, manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = environment(output)
    argv = command(output, suite)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files,
        'binaries': tools, 'scope': SCOPE, 'sourceFragments': fragments, 'suite': suite,
        'command': argv, 'inventory': {h: [o.check() for o in rows] for h, rows in required.items()},
        'environment': {key: env[key] for key in ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')}})
    print('Packed nodes', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        child = subprocess.run(argv, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'process.json').write_text(json.dumps({'command': argv, 'returncode': child.returncode}) + '\n')
    receipt.verify()
    kani.require(snapshot(paths) == before, 'Packed-node source changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)
    summary = kani.validate_run(output, 'packed-nodes-' + suite, child.returncode, manifest=manifest)
    validate_report(json.loads((output / 'result.json').read_text()), suite, child.returncode, manifest)
    seal_hash = seal(output, {'suite': suite, 'child_exit': child.returncode,
        'summary': summary, 'status': kani.result_status('packed-nodes-' + suite)})
    print('PACKED_NODES_PASS', suite, output, seal_hash, flush=True)
    return output


def body_control():
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    output = directory('body-control')
    files, _ = stage(output, 'open')
    path = output / 'main.rs'
    old = b'Self::key_offset(index + 1),'
    kani.require(path.read_bytes().count(old) == 1, 'Packed-node mutation anchor changed')
    path.write_bytes(path.read_bytes().replace(old, b'Self::key_offset(index),'))
    files['main.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'binaries': {},
        'control': 'resealed changed actual open_entry key destination'})
    try:
        verify_stage(output, 'open')
    except RuntimeError as error:
        kani.require(str(error) == 'Packed-node exact source changed', 'Wrong packed-node body rejection')
        receipt.verify()
        kani.require(snapshot(paths) == before, 'Packed-node body-control input changed')
        seal_hash = seal(output, {'suite': 'body-control', 'status': 'EXPECTED_PACKED_NODE_BODY_REJECTION'})
        print('PACKED_NODES_BODY_REJECTION', output, seal_hash, flush=True)
        return output
    raise RuntimeError('Changed packed-node body admitted')


def audit(output, expected_seal):
    output = Path(output)
    record = output / checkpoint_seal.NAME
    kani.require(run_receipt.regular(record) and kani.sha(record) == expected_seal, 'Packed-node result seal changed')
    raw = (output / 'inputs.json').read_bytes()
    data = json.loads(raw)
    artifact = checkpoint_seal.verify(output, expected_seal, factory=data['factory'], sdk=data['sdk'], tools=data['binaries'])
    kani.require(artifact['kind'] == 'packed-nodes', 'Wrong packed-node checkpoint kind')
    sealed = artifact['qualification']
    receipt = run_receipt.Receipt(ROOT, output, raw,
        tuple((name, data[name]) for name in ('factory', 'sdk', 'factory_status', 'sdk_status')),
        tuple(data['staged'].items()))
    receipt.verify()
    kani.require(data['sources'] == snapshot(inputs()), 'Packed-node audited sources changed')
    suite = sealed['suite']
    if suite in SUITES:
        register()
        verify_stage(output, suite)
        kani.kani_install.verify(data['binaries'], kani.TEMP)
        kani.require(data['sourceFragments'] == selected_source()[1]
            and data['command'] == command(output, suite) and data['suite'] == suite and data['scope'] == SCOPE,
            'Packed-node audited source fragments/command/scope changed')
        env = environment(output)
        kani.require(data['environment'] == {key: env[key] for key in ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')},
                     'Packed-node audited environment changed')
        manifest = tomllib.loads(MANIFEST.read_text())
        required = kani.kani_obligations.required('packed-nodes-' + suite,
            {'proofs::' + SUITES[suite][1]}, manifest=manifest)
        kani.require(data['inventory'] == {h: [o.check() for o in rows] for h, rows in required.items()},
                     'Packed-node audited inventory changed')
        process = json.loads((output / 'process.json').read_text())
        kani.require(type(process['returncode']) is int and process['returncode'] == sealed['child_exit']
                     and process['command'] == data['command'], 'Packed-node actual child exit/command changed')
        kani.validate_diagnostics((output / 'run.log').read_text())
        summary = validate_report(json.loads((output / 'result.json').read_text()), suite, process['returncode'], manifest)
        kani.require(summary == sealed['summary'] and sealed['status'] == kani.result_status('packed-nodes-' + suite),
                     'Packed-node audited summary/status changed')
    elif suite == 'body-control':
        expected, _ = staged('open')
        expected['main.rs'] = expected['main.rs'].replace(b'Self::key_offset(index + 1),', b'Self::key_offset(index),')
        kani.require(all((output / name).read_bytes() == content for name, content in expected.items()),
                     'Packed-node body control changed')
        kani.require(data['control'] == 'resealed changed actual open_entry key destination' and data['binaries'] == {},
                     'Packed-node body-control scope changed')
        try:
            verify_stage(output, 'open')
        except RuntimeError as error:
            kani.require(str(error) == 'Packed-node exact source changed'
                and sealed['status'] == 'EXPECTED_PACKED_NODE_BODY_REJECTION', 'Wrong audited body rejection')
        else:
            raise RuntimeError('Audited changed packed-node body admitted')
    else:
        raise RuntimeError('Unknown packed-node sealed suite')
    receipt.verify()
    kani.require(kani.sha(record) == expected_seal, 'Packed-node seal changed during audit')
    print('PACKED_NODES_AUDIT_PASS', suite, output, flush=True)
    return sealed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'audit', 'body-control', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.packed-nodes.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            kani.require(args.output is not None and args.seal_sha256 is not None, 'Audit requires original output/seal')
            audit(args.output, args.seal_sha256)
            return
        outputs = []
        if args.suite in ('all', 'body-control'):
            outputs.append(body_control())
        for suite in SUITES if args.suite == 'all' else (() if args.suite == 'body-control' else (args.suite,)):
            outputs.append(run(suite))
        if args.suite == 'all':
            cohort = directory('cohort')
            mapping = [{'output': str(output), 'seal_sha256': kani.sha(output / checkpoint_seal.NAME),
                        'suite': json.loads((output / checkpoint_seal.NAME).read_text())['qualification']['suite']} for output in outputs]
            (cohort / 'cohort.json').write_text(json.dumps({'checkout': run_receipt.checkout(ROOT), 'artifacts': mapping}, indent=2) + '\n')
            print('PACKED_NODES_COHORT', cohort / 'cohort.json', kani.sha(cohort / 'cohort.json'), flush=True)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Packed nodes refused:', error, file=sys.stderr)
        sys.exit(1)
