#!/usr/bin/env python3
"""Strict-erasure feasibility for the actual Ashroot admission transition."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import re
import tomllib
import subprocess
import sys
import uuid

import ashroot_planner as planner
import creusot
import creusot_report
import run_receipt
from platform_providers import item

ROOT = planner.ROOT
PROOFS = ROOT / 'verification/proofs/ashroot/creusot'
EXPECTED = {'charge_checked/proof.json': 'vc_charge_checked',
            'admit_checked/proof.json': 'vc_admit_checked_K',
            'admit_two_owned/proof.json': 'vc_admit_two_owned'}
KEY_BOUNDS = 'K: Copy + Ord + DeepModel<DeepModelTy: OrdLogic>'


def audit_targets(source, targets):
    """Removing only inserted attributes/bounds must restore full source items."""
    for name in ('charge', 'admit'):
        signature = 'fn charge(' if name == 'charge' else 'fn admit<K: Copy + Ord>('
        staged_signature = signature.replace('K: Copy + Ord', KEY_BOUNDS)
        target = item(targets, staged_signature)
        if name == 'admit':
            target = target.replace(KEY_BOUNDS, 'K: Copy + Ord')
        creusot.require(target.encode() == item(source, signature).encode(),
                        'Admit erasure target differs from complete source item: ' + name)
    restored = targets.replace('#[trusted]\n', '').replace(KEY_BOUNDS, 'K: Copy + Ord')
    creusot.require(restored == '\n'.join(item(source, 'fn charge(' if name == 'charge'
        else 'fn admit<K: Copy + Ord>(') for name in ('charge', 'admit')),
        'Admit erasure target attributes/inventory differ from source')


def audit_checked(source):
    source = re.sub(r'//[^\n]*', '', source)
    source = re.sub(r'#\[erasure\(super::(?:admit|charge)\)\]', '', source)
    creusot.require(not re.search(r'\b(?:admit|charge|trusted|assume|conjure|external_body)\b', source),
                    'Unchecked admit target or assumption referenced by checked code')


def stage(output, control=None):
    source = (ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs').read_bytes().decode()
    (output / 'src').mkdir()
    context = planner.context((ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs').read_text())
    context = context.replace('pub enum Error {}', 'pub struct Error;')
    context = context.replace(planner.declaration((ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs').read_text(), 'pub enum DeleteRule {'), '')
    context = context.replace('#[derive(', '#[derive(creusot_std::prelude::DeepModel)]\n#[derive(')
    context = context.replace('#[derive(creusot_std::prelude::DeepModel)]\n#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub struct RowId<K>', '#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub struct RowId<K>')
    context += (PROOFS / 'row_model.rs').read_text()
    context = context.replace('pub struct RowId<K> {', 'pub struct RowId<K: DeepModel<DeepModelTy: OrdLogic>> {')
    originals = '\n'.join('#[trusted]\n' + item(source, 'fn ' + name + '(' if name == 'charge'
        else 'fn admit<K: Copy + Ord>(') for name in ('charge', 'admit'))
    originals = originals.replace('K: Copy + Ord', KEY_BOUNDS)
    audit_targets(source, originals)
    (output / 'src/lib.rs').write_text('#![allow(dead_code, unused_imports)]\n'
        '#![recursion_limit="256"]\n'
        '#![feature(allocator_api)]\nuse creusot_std::prelude::{trusted, DeepModel, OrdLogic};\nuse std::collections::BTreeSet;\n'
        + context + originals + '\nmod proof;\n')
    checked = []
    for name in ('charge', 'admit'):
        signature = 'fn charge(' if name == 'charge' else 'fn admit<K: Copy + Ord>('
        body = item(source, signature).replace('fn ' + name, 'fn ' + name + '_checked', 1)
        if name == 'admit':
            body = body.replace('charge(', 'charge_checked(').replace('K: Copy + Ord', KEY_BOUNDS)
        attrs = (PROOFS / (name + '.attrs')).read_text()
        creusot.require(not re.search(r'\b(?:trusted|assume|conjure|external_body)\b', attrs), 'Unchecked admit proof annotation')
        if name == 'admit' and control == 'erasure':
            creusot.require(body.count('rows.push(row);') == 1, 'Admit erasure anchor changed')
            body = body.replace('rows.push(row);', 'rows.push(row); rows.push(row);')
        if name == 'admit' and control == 'semantic':
            attrs += '#[ensures(result == Ok(()) && !stdlib::contents(*null_rows).contains(row.deep_model()) ==> (^rows)@ == rows@)]\n'
        checked.append(attrs + body)
    client = (PROOFS / 'client.rs').read_text()
    creusot.require(not re.search(r'\b(?:trusted|assume|conjure|external_body)\b', client), 'Unchecked admit client')
    if control == 'client-semantic':
        anchor = 'pub fn admit_two_owned('
        creusot.require(client.count(anchor) == 1, 'Admit client control anchor changed')
        client = client.replace(anchor, '#[ensures(result.4 == Ok(()) ==> result.0@.len() == 1)]\n' + anchor)
    proof = 'use super::*;\nuse creusot_std::prelude::*;\n#[path="stdlib.rs"] mod stdlib;\n' + '\n'.join(checked) + '\n' + client
    audit_checked(proof)
    (output / 'src/proof.rs').write_text(proof)
    (output / 'src/stdlib.rs').write_bytes((PROOFS / 'stdlib.rs').read_bytes())
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF_DIR / name).read_bytes())
    return {str(path.relative_to(output)): creusot.sha(path) for path in output.rglob('*') if path.is_file()}


def run(control=None, translate_only=False):
    run_receipt.checkout(ROOT)
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    sources = [ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs', ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs',
        *sorted(PROOFS.glob('*')), Path(__file__), Path(planner.__file__), *run_receipt.INPUTS,
        Path(creusot.__file__), Path(creusot_report.__file__), Path(creusot.__file__).with_suffix('.toml'),
        Path(planner.kani.__file__), Path(planner.kani.__file__).with_suffix('.toml'),
        Path(__file__).with_name('platform_providers.py'),
        *creusot.FRONTEND_PATCHES,
        *[creusot.PROOF_DIR / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
    before = {str(path.relative_to(ROOT)): creusot.sha(path) for path in sources}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = creusot.TEMP / ('ashroot-admit-' + stamp + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged = stage(output, control)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'binaries': binaries, 'control': control,
        'scope': 'actual complete admit/charge bodies; strict erasure; conditional std BTreeSet and Vec leaves; '
                 'pure deterministic Eq/Ord agree with injective deep-model identity and logical order; '
                 'owning u64 two-admission consumer; no engine ownership theorem'})
    env = creusot.environment(output)
    env['CARGO_TARGET_DIR'] = str(creusot.INSTALL / 'targets/ashroot-admit')
    env['XDG_CACHE_HOME'] = str(output / 'cache')
    print('Ashroot admit translation: ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot',
            '--erasure-check=error', 'proof', '--only=coma', '--', '--locked', '--offline'],
            cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    def verify_inputs():
        receipt.verify()
        creusot.validate_source()
        creusot.require(before == {name: creusot.sha(ROOT / name) for name in before}, 'Admit source changed')
        creusot.require(creusot.validate_binaries() == binaries, 'Admit compiler changed')
    verify_inputs()
    log = (output / 'run.log').read_text()
    if control == 'erasure':
        creusot.require_erasure_rejection(log, process.returncode, 'proof::admit_checked')
        print('EXPECTED_ERASURE_REJECTION: ' + str(output), flush=True)
        return output
    creusot.require(process.returncode == 0, 'Actual admit translation rejected: ' + str(output / 'run.log'))
    creusot.require_no_fatal_diagnostics(log, [])
    translation = output / 'verif/page_pool_creusot_rlib'
    root = translation / 'proof'
    for path in root.rglob('*.coma'):
        programs = re.findall(r'^let\s+([A-Za-z_][A-Za-z0-9_\x27]*)', path.read_text(), re.M)
        creusot.require(not any(re.match(r'(?:clone|eq|cmp|partial_cmp|fmt)_(?:RowId|Error|Limits)', name)
                                for name in programs), 'Unchecked derived planner helper imported')
    originals = tomllib.loads((PROOFS / 'original_goals.toml').read_text())['original_source_goals']
    inventory = creusot_report.goal_inventory(root, EXPECTED, creusot.TOOL / 'bin/why3',
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output, env=env, output_dir=output / 'goal-inventory', translation_root=translation,
        original_source_goals=originals)
    verify_inputs()
    if translate_only:
        print('TRANSLATED only (not proved): ' + str(output), flush=True)
        return output
    with (output / 'run.log').open('a') as log:
        process = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot',
            '--only=prove', '-j', '4', 'proof', '--', '--locked', '--offline'],
            cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify_inputs()
    inventory.verify()
    log = (output / 'run.log').read_text()
    if control in ('semantic', 'client-semantic'):
        designated = 'admit_two_owned/proof.json' if control == 'client-semantic' else 'admit_checked/proof.json'
        creusot.require_logical_rejection(log, process.returncode, EXPECTED[designated])
        summary = creusot_report.validate_negative_directory(root, inventory, EXPECTED, designated)
        status = 'EXPECTED_SEMANTIC_REJECTION'
    else:
        creusot.require_no_fatal_diagnostics(log, [])
        creusot.require(process.returncode == 0, 'Admit proof failed: ' + str(output / 'run.log'))
        summary = creusot_report.validate_directory(root, inventory, EXPECTED)
        status = 'PASS'
    print(json.dumps({'status': status, 'summary': summary, 'output': str(output)}, indent=2), flush=True)
    return output


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('positive', 'erasure', 'semantic', 'client-semantic', 'all'), nargs='?', default='positive')
    parser.add_argument('--translate-only', action='store_true')
    args = parser.parse_args()
    try:
        with creusot.cache_lease():
            with (creusot.TEMP / '.ashroot-admit-runner.lock').open('w') as lock:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                for control in (None, 'erasure', 'semantic', 'client-semantic') if args.action == 'all' else (None if args.action == 'positive' else args.action,):
                    run(control, args.translate_only)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Ashroot admit proof refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
