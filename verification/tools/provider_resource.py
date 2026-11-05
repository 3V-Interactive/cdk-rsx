#!/usr/bin/env python3
"""Check actual native page observations and an owning split-byte-loan pilot."""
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

ROOT = creusot.ROOT
PROOF = ROOT / 'verification/proofs/provider/creusot/admission.rs'
MEMORY = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/memory.rs'
POOL = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/memory/page_pool.rs'
EXPECTED = {
    'admit/proof.json': 'vc_admit',
    'impl_VecBacking/pages_proof/proof.json': 'vc_pages_proof',
    'write_control_while_root_loaned/proof.json': 'vc_write_control_while_root_loaned',
    **{name + '/proof.json': 'vc_' + name for name in (
        'one_page_witness', 'empty_witness', 'partial_page_witness', 'two_page_witness')},
}


def complete_item(source, signature):
    creusot.require(source.count(signature) == 1, 'Source anchor missing or ambiguous: ' + signature)
    start = source.index(signature)
    opening = source.index('{', start)
    depth, end = 1, opening + 1
    while depth:
        creusot.require(end < len(source), 'Truncated source item: ' + signature)
        depth += (source[end] == '{') - (source[end] == '}')
        end += 1
    return source[start:end]


def native_source(memory):
    declaration = "struct VecBacking<'a>(&'a mut Vec<u8>);"
    creusot.require(memory.count(declaration) == 1, 'Native provider declaration changed')
    original = declaration + '\n' + complete_item(memory, "unsafe impl page_pool::Backing for VecBacking<'_>")
    marker = '#[creusot_std::prelude::trusted]'
    creusot.require(marker not in original, 'Unexpected product proof annotation')
    staged, count = re.subn(r'(?m)^([ \t]*)((?:unsafe )?fn )',
        lambda m: m[1] + marker + '\n' + m[1] + m[2], original)
    creusot.require(count == 4, 'Unexpected native Backing method set')
    recovered = re.sub(r'(?m)^[ \t]*#\[creusot_std::prelude::trusted\]\n', '', staged)
    creusot.require(recovered == original, 'Native target source staging changed bytes')
    return staged


def audit_proof(source):
    creusot.require(not re.search(r'#\[[^\]\n]*\b(?:trusted|assume|ignore|external_body)\b', source),
                    'Proof must not add a trusted/ignored algorithm')
    creusot.require('Ghost::conjure' not in source, 'Proof must not manufacture a permission')
    erasure_lines = [line.strip() for line in source.splitlines() if '#[erasure(' in line]
    creusot.require(erasure_lines == ["#[erasure(<VecBacking<'_> as page_pool::Backing>::pages)]"],
                    'Unexpected producer erasure target or inline target body')
    ordinary = '\n'.join(line for line in source.splitlines() if not line.strip().startswith('#[erasure('))
    creusot.require(not re.search(r'(?:\.\s*(?:pages|grow_to|control_ptr|zero)\s*\(|::\s*(?:pages|grow_to|control_ptr|zero)\b)', ordinary),
                    'Original trusted target used as proof callee')


def stage(output, control):
    memory, pool = MEMORY.read_text(), POOL.read_text()
    constants = []
    for name in ('PAGE_BYTES', 'ROOT_BYTES'):
        matches = [line for line in pool.splitlines() if line.startswith('pub const ' + name + ':')]
        creusot.require(len(matches) == 1, 'Product constant changed: ' + name)
        constants.append('#[creusot_std::prelude::trusted]\n#[creusot_std::prelude::constant(eval)]\n' + matches[0])
    text = PROOF.read_text()
    audit_proof(text)
    if control == 'erasure':
        old, new = 'self.0.len() / page_pool::PAGE_BYTES', 'self.0.len() / page_pool::PAGE_BYTES + 1'
    elif control == 'semantic':
        old, new = 'assert!(bytes[0] == 0xa5u8);', 'assert!(bytes[0] == 0x5au8);'
    elif control == 'alias':
        old = 'let mut resource = admit(&mut backing).unwrap();'
        # First one-page witness only. The later resource use keeps the loan live.
        new = old + '\n        backing.0.resize(page_pool::PAGE_BYTES * 2, 0);'
    else:
        old = new = None
    if old is not None:
        creusot.require(text.count(old) == (2 if control == 'alias' else 1), 'Control anchor changed')
        text = text.replace(old, new, 1)
    (output / 'src').mkdir()
    (output / 'src/lib.rs').write_text('#![allow(dead_code,unexpected_cfgs)]\n'
        '#[cfg(not(all(target_pointer_width="64", target_endian="little")))]\n'
        'compile_error!("provider resource suite requires native64 little-endian");\nmod native;\n')
    (output / 'src/native.rs').write_text('mod page_pool { use core::ops::Range;\n'
        + '\n'.join(constants) + '\n' + complete_item(pool, 'pub unsafe trait Backing')
        + '\n}\n' + native_source(memory) + '\n#[path="admission.rs"] mod proof;\n')
    (output / 'src/admission.rs').write_text(text)
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF.parent / name).read_bytes())
    return {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def validate_diagnostics(log, exit_code, goal):
    plain = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', log)
    errors = re.findall(r'^[ \t]*(?:Error:|error:|error\[[^]]+\]:).*$', plain, re.M)
    errors = [line.strip() for line in errors]
    expected = ['Error: 1 unproved file', "Error: 'why3find prove' failed"] if goal else []
    creusot.require(type(exit_code) is int and exit_code == (1 if goal else 0)
                    and errors == expected, 'Unexpected native proof exit/root diagnostics')
    if goal:
        creusot.require(re.findall(r'^Goal Coma\.([^:\s]+):', plain, re.M) == [goal],
                        'Native semantic control failed outside its exact main goal')
    creusot.require(not re.search(r'^[ \t]*(?:thread\b.*\bpanicked at\b|panicked at\b|'
        r'internal compiler error\b|LLVM ERROR:|FATAL(?: ERROR| EXCEPTION)?:|ERROR:|'
        r'terminate called\b|Segmentation fault\b|Bus error\b|Killed(?:\s|$)|Aborted(?:\s|$))',
        '\n'.join(line for line in plain.splitlines() if line.strip() not in expected),
        re.M | re.I), 'Fatal native compiler/prover diagnostic')
    for line in plain.splitlines():
        if line.lstrip().startswith('{'):
            try:
                message = json.loads(line)
            except (ValueError, TypeError):
                continue
            if isinstance(message, dict) and message.get('reason') == 'compiler-message':
                message = message.get('message')
            creusot.require(not isinstance(message, dict) or message.get('level') not in ('error', 'fatal', 'ice'),
                            'Fatal JSON native compiler diagnostic')


def validate_reports(proof_root, inventory, control, exit_code, log):
    validate_diagnostics(log, exit_code, 'vc_one_page_witness' if control == 'semantic' else None)
    if isinstance(inventory, creusot_report.GoalInventory):
        inventory.verify()
        expected_goals = inventory.goals
    else:
        expected_goals = inventory
    if control is None:
        result = creusot_report.validate_directory(proof_root, inventory, expected=EXPECTED)
        return {**result, 'open_goals': 0}
    creusot.require(control == 'semantic', 'Unexpected report control')
    found = {p.relative_to(proof_root).as_posix(): p for p in proof_root.rglob('proof.json')}
    creusot.require(set(found) == set(EXPECTED) == set(expected_goals),
                    'Missing or unexpected provider report/inventory')
    summary = {'files': len(found), 'goal_count': 0, 'prover_leaves': 0, 'open_goals': 0}
    for relative, path in found.items():
        creusot.require(not path.is_symlink(), 'Provider report symlink refused')
        report = creusot_report.parse_report(path.read_text())
        if relative != 'one_page_witness/proof.json':
            result = creusot_report.validate_report(report, EXPECTED[relative], expected_goals[relative])
            summary['goal_count'] += result['goal_count']
            summary['prover_leaves'] += result['prover_leaves']
            continue
        goals = creusot_report.report_goals(report, EXPECTED[relative])
        creusot.require(set(goals) == set(expected_goals[relative]),
                        'Missing or unexpected semantic-control goal')
        for name, node in goals.items():
            deliberate = name == 'vc_one_page_witness'
            leaves, opened = creusot_report.proof_counts(node, allow_open=deliberate)
            creusot.require(not deliberate or opened == 1,
                            'Semantic control must leave exactly its designated goal open')
            summary['prover_leaves'] += leaves
            summary['open_goals'] += opened
        summary['goal_count'] += len(goals)
    creusot.require(summary['prover_leaves'] > 0 and summary['open_goals'] == 1,
                    'Unexpected semantic-control proof outcome')
    return summary


def validate_compile_control(log, exit_code, control):
    errors = [line for line in log.splitlines() if line.startswith('error')]
    substantive = [line for line in errors if not creusot.one_error_compiler_summary(line)]
    creusot.require(exit_code == 1 and len(errors) == 2 and len(substantive) == 1,
                    'Compiler control must fail only its designated error')
    if control == 'erasure':
        expected = "error: failed #[erasure] check for native::proof::<impl native::VecBacking<'_>>::pages_proof"
        creusot.require(substantive == [expected] and 'mismatched statement' in log,
                        'Changed source body was not rejected by strict erasure')
    else:
        expected = 'error[E0499]: cannot borrow `*backing.0` as mutable more than once at a time'
        creusot.require(substantive == [expected] and 'first borrow later used here' in log,
                        'Live-loan growth was not rejected at its expected borrow')


def verify_inputs(inputs, before, binaries, receipt):
    receipt.verify()
    creusot.require(before == {str(p.relative_to(ROOT)): creusot.sha(p) for p in inputs},
                    'Provider input changed during proof')
    creusot.require(creusot.validate_binaries() == binaries, 'Pinned verifier changed during proof')
    creusot.require(not creusot.git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
                    'SDK source changed during proof')


def run(control=None):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = creusot.TEMP / ('provider-' + stamp + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    inputs = [MEMORY, POOL, PROOF, Path(__file__), Path(run_receipt.__file__), Path(creusot.__file__),
        Path(creusot.__file__).with_suffix('.toml'), Path(creusot.__file__).with_suffix('.nix'),
        Path(creusot_report.__file__), *creusot.FRONTEND_PATCHES,
        *[creusot.PROOF.parent / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in inputs}
    staged = stage(output, control)
    creusot.require(not creusot.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'SDK source is dirty')
    receipt = run_receipt.write(ROOT, output, {
        'factory': creusot.git(ROOT, 'rev-parse', 'HEAD'),
        'sdk': creusot.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
        'sources': before, 'staged': staged, 'binaries': binaries,
        'nix_store': str(creusot.TOOL.resolve()), 'control': control,
        'scope': 'native64 source pages; proof-side exclusive Vec byte loans; no u64/opaque-key/Wasm transport',
    })
    command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--erasure-check=error',
               '-j', '4', 'native/proof', '--only=coma', '--', '--locked']
    print('Provider ' + (control or 'positive') + ': ' + str(output), flush=True)
    env = creusot.environment(output)
    env['CARGO_TERM_COLOR'] = 'never'
    with (output / 'run.log').open('w') as log:
        translation = subprocess.run([str(x) for x in command], cwd=output,
            env=env, stdout=log, stderr=subprocess.STDOUT)
    verify_inputs(inputs, before, binaries, receipt)
    if control in ('erasure', 'alias'):
        validate_compile_control((output / 'run.log').read_text(), translation.returncode, control)
        summary = {'status': 'EXPECTED_' + ('ERASURE' if control == 'erasure' else 'BORROW') + '_REJECTION'}
    else:
        creusot.require(translation.returncode == 0, 'Provider translation failed')
        proof_root = output / 'verif/page_pool_creusot_rlib/native/proof'
        inventory = creusot_report.goal_inventory(
            proof_root, EXPECTED, creusot.TOOL / 'bin/why3',
            translation_root=output / 'verif/page_pool_creusot_rlib',
            load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
            config=creusot.TOOL / 'creusot_why3.conf', cwd=output, env=env,
            output_dir=output / 'goal-inventory')
        (output / 'goal-inventory.json').write_text(json.dumps({
            'goals': {name: sorted(goals) for name, goals in inventory.goals.items()},
            'inputs': inventory.hashes,
        }, indent=2) + '\n')
        command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--only=prove',
                   '-j', '4', 'native/proof', '--', '--locked']
        with (output / 'run.log').open('a') as log:
            process = subprocess.run([str(x) for x in command], cwd=output,
                env=env, stdout=log, stderr=subprocess.STDOUT)
        verify_inputs(inputs, before, binaries, receipt)
        inventory.verify()
        creusot.require(process.returncode == (1 if control == 'semantic' else 0),
                        'Provider proof did not complete as expected')
        summary = validate_reports(proof_root, inventory, control, process.returncode, (output / 'run.log').read_text())
    print(json.dumps({'suite': control or 'positive', 'summary': summary, 'output': str(output)}, indent=2))
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('positive', 'semantic', 'erasure', 'alias', 'all'), nargs='?', default='all')
    args = parser.parse_args()
    creusot.TEMP.mkdir(exist_ok=True)
    with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        for control in (None, 'semantic', 'erasure', 'alias') if args.suite == 'all' else (None if args.suite == 'positive' else args.suite,):
            run(control)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Provider verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
