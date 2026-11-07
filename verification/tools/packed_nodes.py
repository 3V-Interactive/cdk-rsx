#!/usr/bin/env python3
"""Strict-erasure packed-node byte sequences with explicit standard-library leaves."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import uuid

import checkpoint_seal
import creusot
import creusot_report
import run_receipt
from provider_resource import complete_item

ROOT = creusot.ROOT
PROOFS = ROOT / 'verification/proofs/packed-nodes/creusot'
BASE = ROOT / 'cdk-rsx/ver1/crates'
MAP = BASE / 'cdk-rsx-collections/src/hylix/map.rs'
CODEC = BASE / 'cdk-rsx-engine-hylix/src/codec.rs'
ARENA = CODEC.with_name('arena.rs')
MANIFEST = Path(__file__).with_suffix('.toml')
STDLIB = PROOFS / 'stdlib.rs'
METHODS = ('children_at', 'encoded_size', 'key_offset', 'value_offset',
           'open_entry', 'close_entry', 'truncate_encoded', 'copy_entry', 'copy_child', 'merge_encoded')
EXPECTED = {**{'impl_Native/' + name + '_checked/proof.json': 'vc_' + name + '_checked' for name in METHODS},
            'owning_planes/proof.json': 'vc_owning_planes', 'owning_children/proof.json': 'vc_owning_children',
            'owning_merge/proof.json': 'vc_owning_merge',
            'copied_slice_points/proof.json': 'vc_copied_slice_points'}
CONTROLS = {
    'row-negative': ('node.bytes@[10] == 17u8', 'node.bytes@[10] == 29u8', 'owning_planes/proof.json'),
    'value-negative': ('target.bytes@[9] == 29u8', 'target.bytes@[9] == 17u8', 'owning_planes/proof.json'),
    'child-negative': ('target.bytes@[10] == 7u8', 'target.bytes@[10] == 3u8', 'owning_children/proof.json'),
    'merge-negative': ('key(left,1) == 20u8', 'key(left,1) == 10u8', 'owning_merge/proof.json'),
}
ENV_KEYS = ('PATH', 'CARGO_HOME', 'CARGO_TARGET_DIR', 'XDG_CACHE_HOME', 'XDG_CONFIG_HOME',
            'RUSTUP_AUTO_INSTALL', 'RUSTC', 'RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS',
            'LD_LIBRARY_PATH', 'LD_PRELOAD', 'LD_AUDIT')
SCOPE = ('native64; selected Map<u8,u8> methods and exact EncodedNode Vec representation; '
    'explicit specialization K::SIZE=1,V::SIZE=1,Block::SIZE=16 and a static-only Native context; '
    'actual source capacity/degree/node constants, capacity31 and transient32; quantified initialized '
    'key/value/child sequence and header/exterior frames; no reserved-capacity premise; '
    'pinned byte-only standard Vec resize/truncate and slice copy_within (private marker with sole u8 implementation), u16 endian laws plus Creusot std laws '
    'are TCB, not proofs of std internals or allocator/reallocation; no arbitrary codec widths, '
    'physical owner origin/nested lifetime/general tree/order, overflow split storage publication, '
    'engine/Store or Wasm/IC/compiler theorem')


def inputs():
    helpers = sorted(path for path in (ROOT / 'verification/tools').iterdir()
                     if path.is_file() and path.suffix in ('.py', '.toml', '.nix', '.patch'))
    return list(dict.fromkeys([MAP, CODEC, ARENA, MANIFEST, *helpers,
        *sorted(path for path in PROOFS.rglob('*') if path.is_file()),
        *[creusot.PROOF_DIR / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): creusot.sha(path) for path in paths}


def audit_stdlib():
    pin = tomllib.loads(MANIFEST.read_text())
    creusot.require(set(pin) == {'stdlib'} and set(pin['stdlib']) == {'sha256'}
                    and creusot.sha(STDLIB) == pin['stdlib']['sha256'], 'Unreviewed packed-node standard-library laws')
    source = re.sub(r'//[^\n]*', '', STDLIB.read_text())
    creusot.require(re.findall(r'\bimpl\s+Byte\s+for\s+(\w+)\s*\{', source) == ['u8']
        and source.count('trait Byte: Copy {}') == 1 and 'pub trait Byte' not in source
        and 'impl<T:Byte,A:Allocator>' in source and 'impl<T:Byte> [T]' in source,
        'Packed-node byte laws must have the sole private u8 implementation')


def normalize(source):
    return source.replace('K::SIZE', '1usize').replace('V::SIZE', '1usize').replace('Block::SIZE', '16usize')


def source_parts():
    source = MAP.read_text()
    fragments = {}
    def take(marker):
        value = complete_item(source, marker)
        fragments[marker] = hashlib.sha256(value.encode()).hexdigest()
        return value
    creusot.require('const SIZE: usize = 1;' in complete_item(CODEC.read_text(), 'impl Codec for u8 {')
        and 'const SIZE: usize = 16;' in complete_item(ARENA.read_text(), 'impl Codec for Block {'),
        'Concrete packed-node codec geometry changed')
    constants = []
    for name in ('NODE_HEADER', 'TARGET_NODE'):
        lines = [line for line in source.splitlines() if line.startswith('const ' + name + ':')]
        creusot.require(len(lines) == 1, 'Packed-node global geometry changed')
        constants += lines
    original_impl = take('impl<K: HylixValue, V: HylixValue> Map<K, V> {\n    const CAPACITY:')
    geometry = normalize(original_impl[original_impl.index('    const CAPACITY:'):original_impl.index('    pub const fn new()')])
    creusot.require(geometry.count('const ') == 3, 'Packed-node associated geometry changed')
    geometry = re.sub(r'(?m)^(    )(const (?:CAPACITY|DEGREE|NODE_SIZE):)',
        r'\1#[trusted]\n\1#[creusot_std::prelude::constant(eval)]\n\1\2', geometry)
    bodies = {name: normalize(take('fn ' + name + '(')) for name in METHODS}
    native = ('use creusot_std::prelude::*;\n' + '\n'.join(constants) + '\n' + take('struct EncodedNode {')
              + '\nstruct Native;\nimpl Native {\n' + geometry + '\n'
              + '\n'.join('#[trusted]\n' + bodies[name] for name in METHODS) + '\n}\n')
    return native, bodies, fragments


def checked_source(control=None):
    _, bodies, _ = source_parts()
    spec = tomllib.loads((PROOFS / 'contracts.toml').read_text())
    creusot.require(set(spec) == {'methods', 'ghost'} and set(spec['methods']) == set(METHODS)
        and set(spec['ghost']) == {'right_children', 'right_values', 'right_keys'}, 'Packed-node contract inventory changed')
    checked = [(PROOFS / 'logic.rs').read_text(), 'impl Native {']
    for name in METHODS:
        body = bodies[name].replace('fn ' + name + '(', 'fn ' + name + '_checked(', 1)
        for helper in METHODS:
            body = body.replace('Self::' + helper + '(', 'Self::' + helper + '_checked(')
        if name == 'merge_encoded':
            anchors = {
                'right_children': 'left.bytes[to..to + (right.count + 1) * 16usize]\n                .copy_from_slice(&right.bytes[from..]);',
                'right_values': 'left.bytes[to..to + right.count * 1usize]\n            .copy_from_slice(&right.bytes[from..from + right.count * 1usize]);',
                'right_keys': 'left.bytes[to..to + right.count * 1usize]\n            .copy_from_slice(&right.bytes[NODE_HEADER..Self::key_offset_checked(right.count)]);',
            }
            for key, anchor in anchors.items():
                creusot.require(body.count(anchor) == 1, 'Packed-node ghost frame anchor changed: ' + key)
                body = body.replace(anchor, anchor + '\n' + spec['ghost'][key])
        if control == 'erasure' and name == 'open_entry':
            anchor = 'Self::key_offset_checked(index + 1),'
            creusot.require(body.count(anchor) == 1, 'Packed-node erasure anchor changed')
            body = body.replace(anchor, 'Self::key_offset_checked(index),')
        checked += ['#[erasure(super::Native::' + name + ')]\n' + spec['methods'][name] + '\n' + body]
    checked += ['}']
    client = (PROOFS / 'client.rs').read_text()
    if control in CONTROLS:
        old, new, _ = CONTROLS[control]
        creusot.require(client.count(old) == 1, 'Packed-node semantic control anchor changed')
        client = client.replace(old, new)
    checked += [client]
    text = '\n'.join(checked)
    code = re.sub(r'//[^\n]*', '', text)
    creusot.require(not re.search(r'\b(?:trusted|ignore|assume|conjure|external_body)\b', code),
                    'Unchecked packed-node proof assumption')
    ordinary = re.sub(r'#\[erasure\([^\n]*\)\]', '', code)
    creusot.require(not re.search(r'\b(?:Native|Self)::(?:' + '|'.join(METHODS) + r')\s*\(', ordinary),
                    'Unchecked packed-node erasure target used as a callee')
    return text


def staged(control=None):
    audit_stdlib()
    native, _, fragments = source_parts()
    files = {'src/lib.rs': ('#![allow(dead_code,unused_imports)]\n#![feature(allocator_api)]\n'
             + native + '\nmod laws;\nmod proof;\n').encode(),
             'src/laws.rs': STDLIB.read_bytes(), 'src/proof.rs': checked_source(control).encode()}
    files.update({name: (creusot.PROOF_DIR / name).read_bytes()
                  for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')})
    return files, fragments


def stage(output, control=None):
    files, fragments = staged(control)
    for name, content in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
    return {name: creusot.sha(output / name) for name in files}, fragments


def verify_stage(output, control=None):
    files, _ = staged(control)
    creusot.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == value
                       for name, value in files.items()), 'Packed-node exact source changed')


def environment(output):
    env = creusot.environment(output)
    env.update(CARGO_TARGET_DIR=str(creusot.INSTALL / 'targets/packed-nodes'),
               XDG_CACHE_HOME=str(output / 'cache'), RUSTUP_AUTO_INSTALL='0')
    for key in ('LD_PRELOAD', 'LD_AUDIT'): env.pop(key, None)
    return env


def directory(label):
    output = creusot.TEMP / ('packed-nodes-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                             + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def command(output, phase):
    suffix = ['--', '--locked', '--offline']
    if phase == 'translate':
        return list(map(str, [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--erasure-check=error',
                             'proof', '--only=coma', *suffix]))
    return list(map(str, [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--only=prove', '-j', '4', 'proof', *suffix]))


def execute(output, phase, env):
    argv = command(output, phase)
    with (output / (phase + '.log')).open('w') as log:
        process = subprocess.run(argv, cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / (phase + '-process.json')).write_text(json.dumps({'command': argv, 'returncode': process.returncode}) + '\n')
    return process.returncode


def goal_inventory(output, env, target=None, destination=None):
    translation = output / 'verif/page_pool_creusot_rlib' if target is None else target
    return creusot_report.goal_inventory(translation / 'proof', EXPECTED, creusot.TOOL / 'bin/why3',
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output, env=env, output_dir=output / 'goal-inventory' if destination is None else destination,
        translation_root=translation)


def validate_reports(output, inventory, control, code):
    log = (output / 'translate.log').read_text() + (output / 'prove.log').read_text()
    root = output / 'verif/page_pool_creusot_rlib/proof'
    creusot.require(set(inventory.goals if isinstance(inventory, creusot_report.GoalInventory) else inventory) == set(EXPECTED),
                    'Packed-node complete proof-file population changed')
    if control in CONTROLS:
        path = CONTROLS[control][2]
        creusot.require_logical_rejection(log, code, EXPECTED[path])
        return creusot_report.validate_negative_directory(root, inventory, EXPECTED, path)
    creusot.require(type(code) is int and code == 0, 'Packed-node proof search failed')
    creusot.require_no_fatal_diagnostics(log, ())
    return creusot_report.validate_directory(root, inventory, expected=EXPECTED)


def run(control=None):
    run_receipt.checkout(ROOT)
    audit_stdlib()
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    paths = inputs()
    before = snapshot(paths)
    output = directory(control or 'positive')
    files, fragments = stage(output, control)
    env = environment(output)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'binaries': binaries,
        'scope': SCOPE, 'control': control, 'sourceFragments': fragments,
        'environment': {key: env.get(key) for key in ENV_KEYS}})
    def unchanged():
        receipt.verify()
        creusot.require(snapshot(paths) == before, 'Packed-node source changed')
        verify_stage(output, control)
        creusot.validate_source()
        creusot.require(creusot.validate_binaries() == binaries, 'Packed-node tools changed')
    print('Packed nodes', control or 'positive', output, flush=True)
    translated = execute(output, 'translate', env)
    unchanged()
    if control == 'erasure':
        creusot.require_erasure_rejection((output / 'translate.log').read_text(), translated,
            'proof::<impl Native>::open_entry_checked')
        qualification = {'control': control, 'status': 'EXPECTED_ERASURE_REJECTION', 'translate_exit': translated}
    else:
        creusot.require(translated == 0, 'Packed-node translation failed')
        creusot.require_no_fatal_diagnostics((output / 'translate.log').read_text(), ())
        inventory = goal_inventory(output, env)
        creusot.require(set(inventory.goals) == set(EXPECTED), 'Packed-node expected function population changed')
        (output / 'goals.json').write_text(json.dumps({'goals': {k: sorted(v) for k, v in inventory.goals.items()},
                                                     'hashes': inventory.hashes}, indent=2) + '\n')
        unchanged()
        proved = execute(output, 'prove', env)
        unchanged()
        inventory.verify()
        summary = validate_reports(output, inventory, control, proved)
        qualification = {'control': control, 'status': 'EXPECTED_SEMANTIC_REJECTION' if control else 'PASS',
                         'summary': summary, 'translate_exit': translated, 'prove_exit': proved}
    digest = checkpoint_seal.capture(output, kind='packed-nodes', qualification=qualification)
    print('PACKED_NODES_PASS', control or 'positive', output, digest, flush=True)
    return output


def source_body():
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    output = directory('source-body')
    files, _ = stage(output)
    path = output / 'src/lib.rs'
    anchor = b'Self::key_offset(index + 1),'
    creusot.require(path.read_bytes().count(anchor) == 1, 'Packed-node source-body anchor changed')
    path.write_bytes(path.read_bytes().replace(anchor, b'Self::key_offset(index),'))
    files['src/lib.rs'] = creusot.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'binaries': {},
        'control': 'source-body', 'scope': SCOPE})
    try:
        verify_stage(output)
    except RuntimeError as error:
        creusot.require(str(error) == 'Packed-node exact source changed', 'Wrong source-body refusal')
        receipt.verify()
        creusot.require(snapshot(paths) == before, 'Packed-node source-body inputs changed')
        digest = checkpoint_seal.capture(output, kind='packed-nodes',
            qualification={'control': 'source-body', 'status': 'EXPECTED_SOURCE_REJECTION'})
        print('PACKED_NODES_SOURCE_REJECTION', output, digest, flush=True)
        return output
    raise RuntimeError('Resealed changed packed-node original admitted')


def audit(output, expected_seal):
    output = Path(output)
    raw = (output / 'inputs.json').read_bytes()
    data = json.loads(raw)
    record = checkpoint_seal.verify(output, expected_seal, factory=data['factory'], sdk=data['sdk'], tools=data['binaries'])
    creusot.require(record['kind'] == 'packed-nodes', 'Wrong packed-node checkpoint kind')
    qualification = record['qualification']
    control = qualification['control']
    receipt = run_receipt.Receipt(ROOT, output, raw,
        tuple((key, data[key]) for key in ('factory', 'sdk', 'factory_status', 'sdk_status')), tuple(data['staged'].items()))
    receipt.verify()
    creusot.require(data['sources'] == snapshot(inputs()) and data['scope'] == SCOPE and data['control'] == control,
                    'Packed-node audited source/scope changed')
    if control == 'source-body':
        files, _ = staged()
        files['src/lib.rs'] = files['src/lib.rs'].replace(b'Self::key_offset(index + 1),', b'Self::key_offset(index),')
        creusot.require(all((output / name).read_bytes() == value for name, value in files.items())
            and data['binaries'] == {} and qualification['status'] == 'EXPECTED_SOURCE_REJECTION', 'Packed-node source control changed')
        try: verify_stage(output)
        except RuntimeError as error: creusot.require(str(error) == 'Packed-node exact source changed', 'Wrong audited source refusal')
        else: raise RuntimeError('Audited source mutation admitted')
    else:
        creusot.require(control is None or control in (*CONTROLS, 'erasure'), 'Unknown packed-node control')
        verify_stage(output, control)
        creusot.validate_source()
        creusot.require(data['binaries'] == creusot.validate_binaries() and data['sourceFragments'] == source_parts()[2],
                        'Packed-node audited tools/fragments changed')
        env = environment(output)
        creusot.require(data['environment'] == {key: env.get(key) for key in ENV_KEYS}, 'Packed-node audited environment changed')
        phases = ['translate'] if control == 'erasure' else ['translate', 'prove']
        for phase in phases:
            process = json.loads((output / (phase + '-process.json')).read_text())
            creusot.require(process['command'] == command(output, phase) and type(process['returncode']) is int
                and process['returncode'] == qualification[phase + '_exit'], 'Packed-node actual process changed')
        if control == 'erasure':
            creusot.require(qualification['status'] == 'EXPECTED_ERASURE_REJECTION', 'Wrong audited erasure status')
            creusot.require_erasure_rejection((output / 'translate.log').read_text(), qualification['translate_exit'],
                'proof::<impl Native>::open_entry_checked')
        else:
            original = output / 'verif/page_pool_creusot_rlib'
            saved = json.loads((output / 'goals.json').read_text())
            hashes = creusot_report.input_hashes((original, creusot.TOOL / 'share/why3find/packages/creusot'),
                                                (creusot.TOOL / 'bin/why3', creusot.TOOL / 'creusot_why3.conf'))
            creusot.require(saved['hashes'] == hashes, 'Packed-node audited translation/imports changed')
            with tempfile.TemporaryDirectory(prefix='packed-node-audit-', dir=creusot.TEMP) as temporary:
                temporary = Path(temporary)
                copied = temporary / 'translation'
                for path in original.rglob('*.coma'):
                    target = copied / path.relative_to(original)
                    target.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(path, target)
                inventory = goal_inventory(output, env, target=copied, destination=temporary / 'goals')
                creusot.require(saved['goals'] == {key: sorted(value) for key, value in inventory.goals.items()},
                                'Packed-node audited independent goals changed')
                creusot.require(qualification['translate_exit'] == 0, 'Packed-node audited translation did not pass')
                summary = validate_reports(output, inventory, control, qualification['prove_exit'])
                creusot.require(summary == qualification['summary']
                    and qualification['status'] == ('EXPECTED_SEMANTIC_REJECTION' if control else 'PASS'),
                    'Packed-node audited result changed')
                inventory.verify()
    receipt.verify()
    creusot.require(creusot.sha(output / checkpoint_seal.NAME) == expected_seal, 'Packed-node audited seal changed')
    print('PACKED_NODES_AUDIT_PASS', control or 'positive', output, flush=True)
    return qualification


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('all', 'positive', *CONTROLS, 'erasure', 'source-body', 'audit'), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (creusot.TEMP / '.packed-nodes.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.action == 'audit':
            creusot.require(args.output is not None and args.seal_sha256 is not None, 'Audit requires original output/seal')
            audit(args.output, args.seal_sha256)
            return
        outputs = []
        actions = (None, *CONTROLS, 'erasure', 'source-body') if args.action == 'all' else (None if args.action == 'positive' else args.action,)
        for action in actions: outputs.append(source_body() if action == 'source-body' else run(action))
        if args.action == 'all':
            output = directory('cohort')
            artifacts = [{'output': str(path), 'seal_sha256': creusot.sha(path / checkpoint_seal.NAME),
                'control': json.loads((path / checkpoint_seal.NAME).read_text())['qualification']['control']} for path in outputs]
            (output / 'cohort.json').write_text(json.dumps({'checkout': run_receipt.checkout(ROOT), 'artifacts': artifacts}, indent=2) + '\n')
            print('PACKED_NODES_COHORT', output / 'cohort.json', creusot.sha(output / 'cohort.json'), flush=True)


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Packed nodes refused:', error, file=sys.stderr)
        sys.exit(1)
