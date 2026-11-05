#!/usr/bin/env python3
"""Check actual native zero-body bounds/frames under an explicit slice-fill TCB."""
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
import run_receipt
import creusot_report
import provider_resource
import standard_contracts

ROOT = creusot.ROOT
PROOF = ROOT / 'verification/proofs/provider/creusot/zero.rs'
FILL = PROOF.with_name('copy_fill.rs')
EXPECTED = {
    'impl_VecBacking/zero_proof/proof.json': 'vc_zero_proof',
    'dirty_reuse_zero_witness/proof.json': 'vc_dirty_reuse_zero_witness',
    'empty_zero_witness/proof.json': 'vc_empty_zero_witness',
}
CONTROLS = {
    'erasure': ('self.0[bytes].fill(0);', 'self.0[bytes].fill(1);'),
    'semantic': ('assert!(bytes[page_pool::PAGE_BYTES * 2] == 0xa5u8);',
                 'assert!(bytes[page_pool::PAGE_BYTES * 2] == 0u8);'),
}


def audit_source(source):
    creusot.require(not re.search(r'#\[[^\]\n]*\b(?:trusted|assume|ignore|external_body)\b', source)
                    and not re.search(r'\b(?:assume|admit|conjure)\s*!?\s*\(', source),
                    'Native zero proof must not assume an algorithm')
    creusot.require(source.count('extern_spec!') == 0, 'Unreviewed slice-fill contract')
    standard_contracts.audit_copy_fill(FILL.read_text())
    erasure = [line.strip() for line in source.splitlines() if '#[erasure(' in line]
    creusot.require(erasure == ["#[erasure(<VecBacking<'_> as page_pool::Backing>::zero)]"],
                    'Unexpected native zero erasure target')
    native = provider_resource.complete_item(provider_resource.MEMORY.read_text(),
                                             "unsafe impl page_pool::Backing for VecBacking<'_>")
    creusot.require(creusot.function_body(source, 'zero_proof') == creusot.function_body(native, 'zero'),
                    'Native zero shadow body is not byte-identical to production')
    code = '\n'.join(line for line in source.splitlines() if not line.strip().startswith('#[erasure('))
    code = re.sub(r'//[^\n]*', '', code)
    creusot.require(not re.search(r'(?:\.\s*zero\s*\(|::\s*zero\b)', code),
                    'Original unverified zero target used as a proof callee')


def stage(output, control):
    source = PROOF.read_text()
    audit_source(source)
    if control:
        old, new = CONTROLS[control]
        creusot.require(source.count(old) == 1, 'Native zero control anchor changed')
        source = source.replace(old, new)
    pool = provider_resource.POOL.read_text()
    constants = [line for line in pool.splitlines() if line.startswith('pub const PAGE_BYTES:')]
    creusot.require(len(constants) == 1, 'Native zero page geometry changed')
    (output / 'src').mkdir()
    (output / 'src/lib.rs').write_text('#![allow(dead_code,unexpected_cfgs)]\n'
        '#[cfg(not(all(target_pointer_width="64",target_endian="little")))]\n'
        'compile_error!("native zero suite requires native64 little-endian");\nmod native;\n')
    (output / 'src/native.rs').write_text('mod page_pool { use core::ops::Range;\n'
        '#[creusot_std::prelude::trusted]\n#[creusot_std::prelude::constant(eval)]\n'
        + constants[0] + '\n' + provider_resource.complete_item(pool, 'pub unsafe trait Backing')
        + '\n}\n' + provider_resource.native_source(provider_resource.MEMORY.read_text())
        + '\n#[path="copy_fill.rs"] mod copy_fill;\n#[path="zero.rs"] mod zero;\n')
    (output / 'src/zero.rs').write_text(source)
    (output / 'src/copy_fill.rs').write_bytes(FILL.read_bytes())
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF.parent / name).read_bytes())
    return {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def validate_reports(proof_root, inventory, control, exit_code, log):
    provider_resource.validate_diagnostics(log, exit_code, 'vc_dirty_reuse_zero_witness' if control == 'semantic' else None)
    if control is None:
        return creusot_report.validate_directory(proof_root, inventory, expected=EXPECTED)
    creusot.require(control == 'semantic', 'Unexpected native zero report control')
    inventory.verify()
    found = {p.relative_to(proof_root).as_posix(): p for p in proof_root.rglob('proof.json')}
    creusot.require(set(found) == set(EXPECTED), 'Incomplete native zero control reports')
    summary = {'files': len(found), 'goal_count': 0, 'prover_leaves': 0, 'open_goals': 0}
    for relative, main in EXPECTED.items():
        creusot.require(not found[relative].is_symlink(), 'Native zero report symlink refused')
        goals = creusot_report.report_goals(creusot_report.parse_report(found[relative].read_text()), main)
        creusot.require(set(goals) == inventory.goals[relative], 'Native zero goal inventory differs')
        for name, node in goals.items():
            designated = relative == 'dirty_reuse_zero_witness/proof.json' and name == main
            leaves, opened = creusot_report.proof_counts(node, allow_open=designated)
            creusot.require(not designated or opened == 1, 'Expected exactly one false frame assertion')
            summary['prover_leaves'] += leaves
            summary['open_goals'] += opened
        summary['goal_count'] += len(goals)
    creusot.require(summary['open_goals'] == 1, 'Missing designated native zero rejection')
    return summary


def run(control):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    output = creusot.TEMP / ('zero-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                             + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    inputs = [PROOF, FILL, Path(standard_contracts.__file__), provider_resource.MEMORY, provider_resource.POOL,
              Path(__file__), Path(run_receipt.__file__), Path(provider_resource.__file__), Path(creusot.__file__),
              Path(creusot.__file__).with_suffix('.toml'), Path(creusot.__file__).with_suffix('.nix'),
              Path(creusot_report.__file__),
              *creusot.FRONTEND_PATCHES,
              *[creusot.PROOF.parent / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in inputs}
    staged = stage(output, control)
    creusot.require(not creusot.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'SDK is dirty')
    receipt = run_receipt.write(ROOT, output, {
        'factory': creusot.git(ROOT, 'rev-parse', 'HEAD'),
        'sdk': creusot.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
        'sources': before, 'staged': staged, 'binaries': binaries, 'control': control,
        'scope': 'actual native zero-body; explicit trusted Copy-slice fill; no compiled memset proof',
    })
    env = creusot.environment(output)
    command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--erasure-check=error',
               '--only=coma', '-j', '4', 'native/zero', '--', '--locked']
    with (output / 'run.log').open('w') as log:
        result = subprocess.run([str(x) for x in command], cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    provider_resource.verify_inputs(inputs, before, binaries, receipt)
    if control == 'erasure':
        log = (output / 'run.log').read_text()
        expected = "error: failed #[erasure] check for native::zero::<impl native::VecBacking<'_>>::zero_proof"
        errors = [line for line in log.splitlines() if line.startswith(('error', 'Error:'))]
        creusot.require(result.returncode == 1 and errors and errors[0] == expected
            and all(line == expected or creusot.one_error_compiler_summary(line)
                    or line == 'error: aborting due to 1 previous error' or line == 'Error: Compilation failed'
                    for line in errors) and errors.count(expected) == 1,
            'Changed native zero body failed for an unrelated reason')
        summary = {'status': 'EXPECTED_ZERO_ERASURE_REJECTION'}
    else:
        creusot.require(result.returncode == 0, 'Native zero translation failed: ' + str(output))
        proof_root = output / 'verif/page_pool_creusot_rlib/native/zero'
        inventory = creusot_report.goal_inventory(proof_root, EXPECTED, creusot.TOOL / 'bin/why3',
            translation_root=output / 'verif/page_pool_creusot_rlib',
            load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
            config=creusot.TOOL / 'creusot_why3.conf', cwd=output, env=env, output_dir=output / 'goal-inventory')
        command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--only=prove', '-j', '4',
                   'native/zero', '--', '--locked']
        with (output / 'run.log').open('a') as log:
            result = subprocess.run([str(x) for x in command], cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
        provider_resource.verify_inputs(inputs, before, binaries, receipt)
        creusot.require(result.returncode == (1 if control else 0), 'Unexpected native zero outcome')
        summary = validate_reports(proof_root, inventory, control, result.returncode, (output / 'run.log').read_text())
    print(json.dumps({'suite': control or 'positive', 'summary': summary, 'output': str(output)}, indent=2), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('positive', 'semantic', 'erasure', 'all'), nargs='?', default='all')
    args = parser.parse_args()
    with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        for control in (None, 'semantic', 'erasure') if args.suite == 'all' else (None if args.suite == 'positive' else args.suite,):
            run(control)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Native zero verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
