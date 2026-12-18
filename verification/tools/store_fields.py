#!/usr/bin/env python3
"""Prove a named Hylix field edit from emitted Rust to a reloaded byte image."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

import checkpoint_seal
import kani
import native_sdk
import recorded_process
import run_receipt
import store_dirty
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/store-fields'
MANIFEST = Path(__file__).with_suffix('.toml')
CODEC = store_dirty.SDK / 'cdk-rsx-engine-hylix/src/codec.rs'
STORE = store_dirty.STORE / 'hylix.rs'
DERIVE = store_dirty.SDK / 'cdk-rsx-engine-hylix-derive/src/lib.rs'
PREFIX = 'store-fields-'
HARNESS = 'hylix::proofs::nested_writeback'
NEGATIVES = {
    'native-negative': 'native field is exactly metrics.completed',
    'encoded-negative': 'encoded field selects the named scalar after publication',
    'dirty-negative': 'one publication preserves the sibling and stores the edit',
}
SUITES = ('write', *NEGATIVES)
SCOPE = (
    'Native64. Pinned emitted repr(C) Row and Metrics over one checked 17-byte slot, '
    'all u8 tags and u64 siblings, old and new values. Actual selected Store field '
    'write, release, flush, retry and fresh whole/partial decode. Global allocation '
    'and supplied storage access. No Arena, provider TLS, full finish, Wasm or IC claim.'
)


def require(ok, message):
    kani.require(ok, 'Store fields: ' + message)


def replace(source, old, new):
    require(source.count(old) == 1, 'source seam changed: ' + old)
    return source.replace(old, new)


def field_source():
    codec = CODEC.read_text()
    pieces = [complete_item(codec, anchor) for anchor in (
        'pub struct Field<Record:', 'impl<Record: Codec, Value: Codec> Copy for Field',
        'impl<Record: Codec, Value: Codec> Clone for Field',
        'impl<Record: Codec, Value: Codec> Field<Record, Value> {',
        'pub unsafe trait FieldwiseValue:', 'macro_rules! scalars {',
        'impl Codec for u8 {', 'unsafe impl HylixValue for u8 {')]
    # The scalar policy digest is never observed at this compatible opening.
    pieces.extend(['const CODEC_POLICY: [u8; 32] = [0; 32];', 'scalars!(u64);'])
    return '\n'.join(pieces)


def write_source():
    write = complete_item(STORE.read_text(), "pub fn write_field<'a, M:")
    write = replace(write, 'pub fn write_field<', 'pub fn selected_write_field_in<')
    write = replace(write, '    field: Field<M::HylixData, T>,',
                    '    field: Field<M::HylixData, T>,\n    storage: &dyn Storage,')
    return replace(write, '.get::<M::HylixData>(record.block)?',
                   '.selected_get_in::<M::HylixData>(record.block,storage)?')


def emitted(text, suite):
    # Recompile the SDK derive output, including the native offset expressions,
    # for the verifier. Expand no application-supplied projections by hand.
    require(text.count('#[repr(C)]') == 2, 'expected exactly two emitted layout declarations')
    items = text[text.index('#[repr(C)]'):]
    require(items.count('builtin # offset_of(') == 4, 'unexpected rustc offset syntax')
    items = items.replace('builtin # offset_of(', '::core::mem::offset_of!(')
    items = items.replace('::cdk_rsx_engine_hylix::', 'crate::cdk_rsx_engine_hylix::')
    if suite in ('native-negative', 'encoded-negative'):
        left, right = 'offset_of!(Self, entered)', 'offset_of!(Self, completed)'
        if suite == 'encoded-negative':
            left = 'Field::new(0usize,'
            right = 'Field::new(0usize +\n                        <u64 as crate::cdk_rsx_engine_hylix::Codec>::SIZE,'
        pair = complete_item(items, 'impl Metrics {')
        swapped = replace(replace(replace(pair, left, '@SWAP@'), right, left), '@SWAP@', right)
        items = replace(items, pair, swapped)
    return items


def stage(suite, expansion):
    require(suite in SUITES, 'unknown suite')
    expected = tomllib.loads(MANIFEST.read_text())['expansion_sha256']
    require(hashlib.sha256(expansion.encode()).hexdigest() == expected, 'unreviewed Rust expansion')
    source, _ = store_dirty.context()
    source = '#![feature(panic_internals)]\n' + source
    engine = complete_item(source, 'mod cdk_rsx_engine_hylix {')
    source = replace(source, engine, engine[:-1] + '\n' + field_source() + '\n}')
    write = write_source()
    if suite == 'dirty-negative':
        write = replace(write, 'entry.dirty.set(true);', 'entry.dirty.set(false);')
    store = complete_item(source, 'mod hylix {')
    extra = '\n'.join([
        'use cdk_rsx_engine_hylix::Field;', write,
        '#[cfg(kani)] mod proofs { use super::*;',
        'use cdk_rsx_engine_hylix::{Error as EngineError, Result as EngineResult};',
        emitted(expansion, suite),
        'include!(' + json.dumps(str(PROOFS / 'harness.rs')) + ');', '}',
    ])
    return (replace(source, store, store[:-1] + '\n' + extra + '\n}') + '\nfn main() {}\n').encode()


def command(output):
    # Use the same unwind bounds as the whole-record miss and flush.
    args = store_dirty.expected_command(output, 'flush')
    args[args.index('--harness') + 1] = HARNESS
    return args


def environment(output):
    return dict(store_dirty.recorded_environment(), CARGO_HOME=str(output / 'cargo-home'),
                TMPDIR=str(output / 'temp'))


def inputs():
    return tuple(dict.fromkeys([
        Path(__file__), MANIFEST, *store_dirty.sources(native=True),
        *sorted(p for p in PROOFS.iterdir() if p.is_file()),
        *run_receipt.INPUTS, *recorded_process.INPUTS, *kani.kani_install.INPUTS,
        *kani.kani_obligations.INPUTS, Path(checkpoint_seal.__file__),
        Path(native_sdk.__file__), *store_dirty.native_witness.INPUTS,
    ]))


def snapshot():
    paths = inputs()
    require(all(map(run_receipt.regular, paths)), 'missing or symlinked input')
    return store_dirty.snapshot(paths)


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    require(manifest['sdk'] == store_dirty.snapshot([STORE, CODEC, DERIVE]),
            'field source changed since review')
    files = {path.relative_to(PROOFS.parent).as_posix(): kani.sha(path)
             for path in PROOFS.iterdir() if path.is_file()}
    require(manifest['files'] == files, 'fixture inventory changed')
    require(set(manifest['suites']) == {PREFIX + suite for suite in SUITES}, 'suite inventory changed')
    for suite in SUITES:
        obligations = kani.kani_obligations.required(PREFIX + suite, {HARNESS}, manifest=manifest)[HARNESS]
        require(sum(x.category == 'cover' for x in obligations) == 2, 'missing witness')
        require(sum(x.category == 'assertion' for x in obligations) == 7, 'missing assertion')
        if suite in NEGATIVES:
            marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
            require(sum(x.category == 'assertion' and x.description == marker for x in obligations) == 1,
                    'missing designated negative assertion')
    field_source()
    write_source()
    return manifest


def run_child(output, label, cmd, env, cap):
    code = recorded_process.run(output, label, cmd, env, cap, description=PREFIX + label)
    actual = recorded_process.verify(output, label, cmd, cap, env, description=PREFIX + label)
    require(code == actual, 'process exit changed')
    return code


def project():
    config = (PROOFS / 'Cargo.toml').read_text()
    dependency = json.dumps(str(store_dirty.SDK / 'cdk-rsx-engine-hylix'))
    return {
        'project/Cargo.toml': replace(config, '"../../../cdk-rsx/crates/cdk-rsx-engine-hylix"',
                                      dependency).encode(),
        'project/Cargo.lock': (PROOFS / 'Cargo.lock').read_bytes(),
        'project/layout.rs': (PROOFS / 'layout.rs').read_bytes(),
    }


def materialize(output, files):
    staged = {}
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open('xb') as stream:
            stream.write(data)
        staged[name] = hashlib.sha256(data).hexdigest()
    run_receipt.verify_staged(output, staged)
    return staged


def expand(output, tools, expected):
    (output / 'temp').mkdir()
    staged = materialize(output, project())
    env, imports = native_sdk.native_environment(output, Path(tools['compiler']['path']))
    common = ['--offline', '--locked', '--manifest-path', str(output / 'project/Cargo.toml')]
    cargo = tools['cargo']['path']
    commands = {
        'metadata': [cargo, 'metadata', *common, '--format-version=1'],
        'expand': [cargo, 'rustc', *common, '--target', kani.PIN['target'], '--lib', '--', '-Zunpretty=expanded'],
    }
    for label, cmd in commands.items():
        require(run_child(output, label, cmd, env, 120) == 0, 'native ' + label + ' failed')
        run_receipt.verify_staged(output, staged)
        if label == 'metadata':
            graph = json.loads((output / 'metadata.stdout').read_text())
            dependencies = native_sdk.dependency_snapshot(graph, output / 'project')
    require(native_sdk.dependency_snapshot(graph, output / 'project') == dependencies, 'dependency drift')
    emitted_path = output / 'expand.stdout'
    require(run_receipt.regular(emitted_path) and kani.sha(emitted_path) == expected,
            'generated codec or field expansion changed')
    staged['expand.stdout'] = expected
    return staged, {'commands': commands, 'env': env}, {**dependencies, **imports}


def register(suite):
    key = PREFIX + suite
    kani.EXPECTED_HARNESSES[key] = {HARNESS}
    if suite in NEGATIVES:
        kani.NEGATIVE_CONTROLS[key] = NEGATIVES[suite]
    return key


def verify_child(output, suite, command, env, manifest):
    code = recorded_process.verify(output, 'run', command, 150, env, description=PREFIX + 'run')
    key = register(suite)
    summary = kani.validate_run(output, key, code, manifest=manifest)
    return {'status': kani.result_status(key), 'summary': summary, 'exit': code}


def solve(output, suite, manifest):
    cmd = command(output)
    env = environment(output)
    run_child(output, 'run', cmd, env, 150)
    result = verify_child(output, suite, cmd, env, manifest)
    print('STORE_FIELDS', suite, result['status'], flush=True)
    return result


def run(suites):
    checkout = run_receipt.checkout(ROOT)
    before = snapshot()
    manifest = audit_source()
    tools = store_dirty.native_tools()[1]
    tools['kani'] = kani.kani_install.capture(kani.TEMP)
    output = Path(tempfile.mkdtemp(prefix=PREFIX, dir=kani.TEMP))
    print('STORE_FIELDS_RUN', output, flush=True)

    staged, native, external = expand(output, tools, manifest['expansion_sha256'])
    expansion = (output / 'expand.stdout').read_text()
    commands = {}
    for suite in suites:
        directory = output / suite
        staged.update(materialize(output, {suite + '/main.rs': stage(suite, expansion)}))
        (directory / 'temp').mkdir()
        commands[suite] = {'command': command(directory), 'env': environment(directory)}
    receipt = run_receipt.write(ROOT, output, {
        **checkout, 'sources': before, 'staged': staged, 'binaries': tools,
        'scope': SCOPE, 'native': native, 'checks': commands,
    })
    results = {}
    for suite in suites:
        results[suite] = solve(output / suite, suite, manifest)
        receipt.verify()
        require(snapshot() == before, 'source changed during proof')
    for suite, spec in commands.items():
        directory = output / suite
        require((directory / 'main.rs').read_bytes() == stage(suite, expansion),
                'staged proof differs from canonical source')
        require(results[suite] == verify_child(directory, suite, spec['command'], spec['env'], manifest),
                'proof result changed')
    require(store_dirty.native_tools()[1] == {k: v for k, v in tools.items() if k != 'kani'},
            'native tool changed')
    kani.kani_install.verify(tools['kani'], kani.TEMP)
    receipt.verify()
    seal = checkpoint_seal.capture(output, kind='store-fields', qualification=results, external=external)
    print('STORE_FIELDS_SEAL', output, seal, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    run(SUITES if args.suite == 'all' else (args.suite,))


if __name__ == '__main__':
    os.environ.clear()
    os.environ.update(store_dirty.BASE_ENVIRONMENT)
    try:
        main()
    except (RuntimeError, ValueError, OSError, KeyError, subprocess.SubprocessError) as error:
        print('Store fields refused:', error, file=sys.stderr)
        sys.exit(1)
