#!/usr/bin/env python3
"""Check strict-erasure buddy source contracts; never assume allocator ownership."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import re
import subprocess
import sys
import uuid

import creusot
import creusot_report
import creusot_frontend
import buddy_numeric
from provider_resource import complete_item

ROOT = creusot.ROOT
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs'
PROOF = ROOT / 'verification/proofs/allocator/creusot/buddy.rs'
HELPERS = ('tree_start', 'block_bytes', 'tree_index', 'order_word_mask', 'order_bit_mask', 'ceil64')
EXPECTED = {name + '_proof/proof.json': 'vc_' + name + '_proof' for name in HELPERS if name != 'ceil64'}
EXPECTED['ceil64_model_checked/proof.json'] = 'vc_ceil64_model_checked'


def stage(output, control):
    product = PRODUCT.read_text()
    proof = PROOF.read_text()
    creusot.require(not re.search(r'#\[[^\]\n]*\b(?:trusted|assume|ignore|external_body)\b', proof)
                    and 'Ghost::conjure' not in proof, 'Allocator proof has an unchecked assumption')
    targets = re.findall(r'#\[erasure\(super::(\w+)\)\]', proof)
    creusot.require(tuple(targets) == HELPERS, 'Allocator erasure target inventory changed')
    for name in HELPERS:
        # Exact targets must never be used as callable trusted proof dependencies.
        ordinary = '\n'.join(line for line in proof.splitlines() if '#[erasure(' not in line)
        creusot.require(not re.search(r'(?<![\w])' + name + r'\s*\(', ordinary), 'Original target used as proof callee')
    if control == 'erasure':
        anchor = 'fn block_bytes_proof(order: usize) -> usize { MIN_BLOCK << order }'
        creusot.require(proof.count(anchor) == 1, 'Allocator erasure control anchor changed')
        proof = proof.replace(anchor, anchor.replace('MIN_BLOCK << order', 'MIN_BLOCK << (order + 1)'))
    elif control == 'semantic':
        anchor = '#[ensures(result == width(order))]'
        creusot.require(proof.count(anchor) == 1, 'Allocator semantic control anchor changed')
        proof = proof.replace(anchor, anchor + '\n#[ensures(result == 0usize)]')
    elif control not in (None, 'numeric-model'):
        raise RuntimeError('Unexpected allocator control')
    constants = [line for line in product.splitlines() if re.match(r'^(?:pub )?const (?:PAGE|MIN_BLOCK|ORDERS|CELLS|TREE_BITS|TREE_WORDS):', line)]
    creusot.require(len(constants) == 6, 'Allocator source constant inventory changed')
    targets = []
    for name in HELPERS:
        signature = ('const fn ' if name != 'ceil64' else 'fn ') + name + '('
        target_source = product if name != 'ceil64' else buddy_numeric.MODEL.read_text()
        targets.append('#[trusted]\n' + complete_item(target_source, signature))
    (output / 'src').mkdir()
    (output / 'src/lib.rs').write_text('#![allow(dead_code)]\n'
        '#[cfg(not(all(target_pointer_width="64", target_endian="little")))]\n'
        'compile_error!("allocator refinement is native64 little-endian");\n'
        'use creusot_std::prelude::*;\n'
        + '\n'.join('#[trusted]\n#[constant(eval)]\n' + line for line in constants)
        + '\n' + '\n'.join(targets) + '\n#[path="buddy.rs"] mod proof;\n')
    (output / 'src/buddy.rs').write_text(proof)
    numeric = buddy_numeric.SPEC.read_text()
    if control == 'numeric-model':
        anchor = '#[ensures(result@ == (self@ + 63) / 64)]'
        creusot.require(numeric.count(anchor) == 1, 'Numeric model-control anchor changed')
        numeric = numeric.replace(anchor, '#[ensures(result@ == self@ / 64)]')
    (output / 'src/numeric.rs').write_text(numeric)
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF_DIR / name).read_bytes())
    return {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def run(control):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    paths = [PRODUCT, PROOF, Path(__file__), Path(creusot.__file__),
             Path(creusot.__file__).with_suffix('.toml'), Path(creusot_report.__file__), Path(creusot_frontend.__file__),
             Path(__file__).with_name('provider_resource.py'), *buddy_numeric.INPUTS, *creusot.FRONTEND_PATCHES,
             *[creusot.PROOF_DIR / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}
    output = creusot.TEMP / ('allocator-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    with (creusot.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        bridge, bridge_paths = buddy_numeric.qualify(output, paths)
    staged = stage(output, control)
    (output / 'inputs.json').write_text(json.dumps({
        'factory': creusot.git(ROOT, 'rev-parse', 'HEAD'), 'sdk': creusot.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
        'sources': before, 'staged': staged, 'control': control, 'binaries': binaries,
    }, indent=2) + '\n')
    sdk_status = creusot.git(ROOT / 'cdk-rsx', 'status', '--porcelain')
    creusot.require(not sdk_status, 'Allocator source proof requires a clean SDK')
    print('Allocator source proof: ' + str(output), flush=True)
    argv = [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error',
            'proof', '--only=coma', '--', '--locked', '--offline']
    env = creusot.environment(output)
    buddy_numeric.verify(bridge, output, bridge_paths)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(argv, cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    if control == 'erasure':
        log = (output / 'run.log').read_text()
        creusot.require(result.returncode != 0, 'Allocator changed body accepted')
        creusot_frontend.require_rejection(log, 'failed #[erasure] check for proof::block_bytes_proof')
        print('EXPECTED_ERASURE_REJECTION', flush=True)
    else:
        creusot.require(result.returncode == 0, 'Allocator translation failed: ' + str(output / 'run.log'))
        root = output / 'verif/page_pool_creusot_rlib/proof'
        inventory = creusot_report.goal_inventory(root, EXPECTED, creusot.TOOL / 'bin/why3',
            load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
            cwd=output, env=env, output_dir=output / 'goal-inventory')
        selected = 'proof/ceil64_model_checked' if control == 'numeric-model' else 'proof'
        with (output / 'run.log').open('a') as log:
            result = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove', '-j', '4', selected, '--', '--locked', '--offline'],
                cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
        buddy_numeric.verify(bridge, output, bridge_paths)
        if control == 'numeric-model':
            creusot.require(result.returncode != 0, 'False numeric model mapping accepted')
            relative = 'ceil64_model_checked/proof.json'
            found = {p.relative_to(root).as_posix() for p in root.rglob('proof.json')}
            creusot.require(found == {relative}, 'Unexpected numeric-model reports')
            report = creusot_report.parse_report((root / relative).read_text())
            creusot_report.validate_expected_rejection(report, EXPECTED[relative], inventory.goals[relative])
            inventory.verify()
            print('EXPECTED_NUMERIC_MODEL_REJECTION', flush=True)
        elif control == 'semantic':
            creusot.require(result.returncode != 0, 'False allocator postcondition accepted')
            names = set(EXPECTED)
            found = {p.relative_to(root).as_posix() for p in root.rglob('proof.json')}
            creusot.require(found == names, 'Incomplete allocator control reports')
            for name, main in EXPECTED.items():
                report = creusot_report.parse_report((root / name).read_text())
                if name == 'block_bytes_proof/proof.json':
                    creusot_report.validate_expected_rejection(report, main, inventory.goals[name])
                else: creusot_report.validate_report(report, main, inventory.goals[name])
            inventory.verify()
            print('EXPECTED_SEMANTIC_REJECTION', flush=True)
        else:
            creusot.require(result.returncode == 0, 'Allocator proof failed: ' + str(output / 'run.log'))
            print('PASS ' + str(creusot_report.validate_directory(root, inventory, expected=EXPECTED)), flush=True)
    buddy_numeric.verify(bridge, output, bridge_paths)
    creusot.require(before == {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}, 'Allocator proof source changed')
    creusot.require(staged == {name: creusot.sha(output / name) for name in staged}, 'Allocator staged proof changed')
    creusot.require(creusot.validate_binaries() == binaries, 'Allocator verifier changed')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('positive', 'erasure', 'semantic', 'numeric-model', 'all'), default='all', nargs='?')
    args = parser.parse_args()
    try:
        with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            for control in (None, 'erasure', 'semantic', 'numeric-model') if args.action == 'all' else (None if args.action == 'positive' else args.action,): run(control)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Allocator proof refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
