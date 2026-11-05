#!/usr/bin/env python3
"""Check actual VecBacking nonallocating growth over arbitrary native Vec contents."""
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

ROOT = creusot.ROOT
PROOF = ROOT / 'verification/proofs/provider/creusot/native_provider_growth.rs'
EXPECTED = {
    'impl_VecBacking/grow_to_proof/proof.json': 'vc_grow_to_proof',
    **{name + '/proof.json': 'vc_' + name for name in (
        'empty_no_growth_witness', 'sufficient_capacity_witness',
        'overflow_rejection_witness', 'partial_image_frame_witness')},
}
CONTROLS = {
    'erasure': ('pages.checked_mul(page_pool::PAGE_BYTES)',
                'pages.checked_mul(page_pool::PAGE_BYTES - 1)'),
    'semantic': ('assert!(bytes[0] == 0xa5u8);',
                 'assert!(bytes[0] == 0u8);'),
}


def audit_source(source):
    creusot.require(not re.search(r'#\[[^\]\n]*\b(?:trusted|assume|ignore|external_body)\b', source)
                    and not re.search(r'\b(?:assume|admit|conjure)\s*!?\s*\(', source),
                    'Native growth proof must not assume an algorithm')
    creusot.require(source.count('extern_spec!') == 0, 'Native growth must not add standard-library assumptions')
    erasure = [line.strip() for line in source.splitlines() if '#[erasure(' in line]
    creusot.require(erasure == ["#[erasure(<VecBacking<'_> as page_pool::Backing>::grow_to)]"],
                    'Unexpected native growth erasure target')
    native = provider_resource.complete_item(provider_resource.MEMORY.read_text(),
                                             "unsafe impl page_pool::Backing for VecBacking<'_>")
    creusot.require(creusot.function_body(source, 'grow_to_proof') == creusot.function_body(native, 'grow_to'),
                    'Native growth shadow body is not byte-identical to production')
    code = '\n'.join(line for line in source.splitlines() if not line.strip().startswith('#[erasure('))
    code = re.sub(r'//[^\n]*', '', code)
    creusot.require(not re.search(r'(?:\.\s*(?:pages|grow_to|control_ptr|zero)\s*\(|::\s*(?:pages|grow_to|control_ptr|zero)\b)', code),
                    'Original unverified provider target used as a proof callee')


def stage(output, control):
    source = PROOF.read_text()
    audit_source(source)
    if control:
        old, new = CONTROLS[control]
        creusot.require(source.count(old) == 1, 'Native growth control anchor changed')
        source = source.replace(old, new)
    pool = provider_resource.POOL.read_text()
    constants = [line for line in pool.splitlines() if line.startswith('pub const PAGE_BYTES:')]
    creusot.require(len(constants) == 1, 'Native growth page geometry changed')
    (output / 'src').mkdir()
    (output / 'src/lib.rs').write_text('#![allow(dead_code,unexpected_cfgs)]\n'
        '#[cfg(not(all(target_pointer_width="64",target_endian="little")))]\n'
        'compile_error!("native growth suite requires native64 little-endian");\nmod native;\n')
    (output / 'src/native.rs').write_text('mod page_pool { use core::ops::Range;\n'
        '#[creusot_std::prelude::trusted]\n#[creusot_std::prelude::constant(eval)]\n'
        + constants[0] + '\n' + provider_resource.complete_item(pool, 'pub unsafe trait Backing')
        + '\n}\n' + provider_resource.native_source(provider_resource.MEMORY.read_text())
        + '\n#[path="native_provider_growth.rs"] mod growth;\n')
    (output / 'src/native_provider_growth.rs').write_text(source)
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF.parent / name).read_bytes())
    return {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def validate_reports(proof_root, inventory, control, exit_code, log):
    provider_resource.validate_diagnostics(log, exit_code, 'vc_sufficient_capacity_witness' if control == 'semantic' else None)
    if control is None:
        return creusot_report.validate_directory(proof_root, inventory, expected=EXPECTED)
    creusot.require(control == 'semantic', 'Unexpected native growth report control')
    inventory.verify()
    found = {p.relative_to(proof_root).as_posix(): p for p in proof_root.rglob('proof.json')}
    creusot.require(set(found) == set(EXPECTED) == set(inventory.goals),
                    'Incomplete native growth control reports/inventory')
    summary = {'files': len(found), 'goal_count': 0, 'prover_leaves': 0, 'open_goals': 0}
    for relative, main in EXPECTED.items():
        creusot.require(not found[relative].is_symlink(), 'Native growth report symlink refused')
        goals = creusot_report.report_goals(creusot_report.parse_report(found[relative].read_text()), main)
        creusot.require(set(goals) == inventory.goals[relative], 'Native growth goal inventory differs')
        for name, node in goals.items():
            designated = relative == 'sufficient_capacity_witness/proof.json' and name == main
            leaves, opened = creusot_report.proof_counts(node, allow_open=designated)
            creusot.require(not designated or opened == 1, 'Expected exactly one false frame assertion')
            summary['prover_leaves'] += leaves
            summary['open_goals'] += opened
        summary['goal_count'] += len(goals)
    creusot.require(summary['open_goals'] == 1 and summary['prover_leaves'] > 0,
                    'Missing designated native growth rejection or closed support')
    return summary


def run(control):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    output = creusot.TEMP / ('native-growth-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                             + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    inputs = [PROOF, provider_resource.MEMORY, provider_resource.POOL,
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
        'scope': 'actual VecBacking growth body; nonallocating paths only; arbitrary native Vec contents',
    })
    env = creusot.environment(output)
    command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--erasure-check=error',
               '--only=coma', '-j', '4', 'native/growth', '--', '--locked', '--offline']
    with (output / 'run.log').open('w') as log:
        result = subprocess.run([str(x) for x in command], cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    provider_resource.verify_inputs(inputs, before, binaries, receipt)
    if control == 'erasure':
        log = (output / 'run.log').read_text()
        expected = "error: failed #[erasure] check for native::growth::<impl native::VecBacking<'_>>::grow_to_proof"
        errors = [line for line in log.splitlines() if line.startswith(('error', 'Error:'))]
        creusot.require(result.returncode == 1 and errors and errors[0] == expected
            and all(line == expected or creusot.one_error_compiler_summary(line)
                    or line == 'error: aborting due to 1 previous error' or line == 'Error: Compilation failed'
                    for line in errors) and errors.count(expected) == 1,
            'Changed native growth body failed for an unrelated reason')
        summary = {'status': 'EXPECTED_NATIVE_GROWTH_ERASURE_REJECTION'}
    else:
        creusot.require(result.returncode == 0, 'Native growth translation failed: ' + str(output))
        proof_root = output / 'verif/page_pool_creusot_rlib/native/growth'
        inventory = creusot_report.goal_inventory(proof_root, EXPECTED, creusot.TOOL / 'bin/why3',
            translation_root=output / 'verif/page_pool_creusot_rlib',
            load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
            config=creusot.TOOL / 'creusot_why3.conf', cwd=output, env=env, output_dir=output / 'goal-inventory')
        command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--only=prove', '-j', '4',
                   'native/growth', '--', '--locked', '--offline']
        with (output / 'run.log').open('a') as log:
            result = subprocess.run([str(x) for x in command], cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
        provider_resource.verify_inputs(inputs, before, binaries, receipt)
        creusot.require(result.returncode == (1 if control else 0), 'Unexpected native growth outcome')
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
        print('Native growth verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
