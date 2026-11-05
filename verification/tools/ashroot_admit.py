#!/usr/bin/env python3
"""Strict-erasure feasibility for the actual Ashroot admission transition."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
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


def stage(output):
    source = (ROOT / 'ashroot/src/planner.rs').read_text()
    (output / 'src').mkdir()
    context = planner.context((ROOT / 'ashroot/src/lib.rs').read_text())
    context = context.replace('pub enum Error {}', 'pub struct Error;')
    context = context.replace(planner.declaration((ROOT / 'ashroot/src/lib.rs').read_text(), 'pub enum DeleteRule {'), '')
    context = context.replace('#[derive(', '#[derive(creusot_std::prelude::DeepModel)]\n#[derive(')
    context = context.replace('#[derive(creusot_std::prelude::DeepModel)]\n#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub struct RowId<K>', '#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub struct RowId<K>')
    context += (PROOFS / 'row_model.rs').read_text()
    context = context.replace('pub struct RowId<K> {', 'pub struct RowId<K: DeepModel<DeepModelTy: OrdLogic>> {')
    originals = '\n'.join('#[trusted]\n' + item(source, 'fn ' + name + '(' if name == 'charge'
        else 'fn admit<K: Copy + Ord>(') for name in ('charge', 'admit'))
    (output / 'src/lib.rs').write_text('#![allow(dead_code, unused_imports)]\n'
        '#![feature(allocator_api)]\nuse creusot_std::prelude::{trusted, DeepModel, OrdLogic};\nuse std::collections::BTreeSet;\n'
        + context + originals.replace('K: Copy + Ord>', 'K: Copy + Ord + DeepModel<DeepModelTy: OrdLogic>>') + '\nmod proof;\n')
    checked = []
    for name in ('charge', 'admit'):
        signature = 'fn charge(' if name == 'charge' else 'fn admit<K: Copy + Ord>('
        body = item(source, signature).replace('fn ' + name, 'fn ' + name + '_checked', 1)
        if name == 'admit':
            body = body.replace('charge(', 'charge_checked(').replace('K: Copy + Ord>', 'K: Copy + Ord + DeepModel<DeepModelTy: OrdLogic>>')
        checked.append((PROOFS / (name + '.attrs')).read_text() + body)
    (output / 'src/proof.rs').write_text('use super::*;\nuse creusot_std::prelude::*;\n#[path="stdlib.rs"] mod stdlib;\n'
        + '\n'.join(checked) + '\n')
    (output / 'src/stdlib.rs').write_bytes((PROOFS / 'stdlib.rs').read_bytes())
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF_DIR / name).read_bytes())
    return {str(path.relative_to(output)): creusot.sha(path) for path in output.rglob('*') if path.is_file()}


def run():
    run_receipt.checkout(ROOT)
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    sources = [ROOT / 'ashroot/src/planner.rs', ROOT / 'ashroot/src/lib.rs',
        *sorted(PROOFS.glob('*')), Path(__file__), Path(planner.__file__), Path(run_receipt.__file__),
        Path(creusot.__file__), Path(creusot.__file__).with_suffix('.toml'),
        *creusot.FRONTEND_PATCHES,
        *[creusot.PROOF_DIR / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
    before = {str(path.relative_to(ROOT)): creusot.sha(path) for path in sources}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = creusot.TEMP / ('ashroot-admit-' + stamp + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged = stage(output)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'binaries': binaries,
        'scope': 'actual complete admit/charge bodies; strict erasure; conditional std BTreeSet and Vec leaves; '
                 'lawful deterministic Ord and logical storage purity premises; no engine ownership theorem'})
    env = creusot.environment(output)
    env['CARGO_TARGET_DIR'] = str(creusot.INSTALL / 'targets/ashroot-admit')
    env['XDG_CACHE_HOME'] = str(output / 'cache')
    print('Ashroot admit translation: ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot',
            '--erasure-check=error', 'proof', '--only=coma', '--', '--locked', '--offline'],
            cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    creusot.require(before == {name: creusot.sha(ROOT / name) for name in before}, 'Admit source changed')
    creusot.require(creusot.validate_binaries() == binaries, 'Admit compiler changed')
    creusot.require(process.returncode == 0, 'Actual admit translation rejected: ' + str(output / 'run.log'))
    print('TRANSLATED only (not proved): ' + str(output), flush=True)
    return output


if __name__ == '__main__':
    try:
        with (creusot.TEMP / '.ashroot-admit-runner.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            run()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Ashroot admit proof refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
