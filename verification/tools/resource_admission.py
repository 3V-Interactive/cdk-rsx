#!/usr/bin/env python3
"""Qualify the complete byte-core producer and designated resource controls."""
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
import equality_bridge

PREFIX = 'provider/resource_admission/'
EXTRA = {
    'root': ('negative_root_frame', '''
pub(super) fn negative_root_frame() {
    let mut image = creusot_std::vec![0xa5u8; PAGE_BYTES * 2];
    assert!(match initialize_and_install_borrowed_image(&mut image, false) { Ok(()) => true, Err(_) => false });
    assert!(image[0] == 0x5au8);
}
'''),
    'count': ('negative_receiver_count', '''
#[check(ghost)]
#[requires(physical_bound(*backing, **state) && backing.pages < usize::MAX)]
fn negative_receiver_count(backing: &BorrowedBacking, state: Ghost<&PhysicalState>) {
    let wrong = backing.pages + 1;
    receiver_count_is_required(backing, state, wrong);
    proof_assert!(page_count(**state) == wrong);
}
'''),
    'overlap': ('negative_overlapping_loan', '''
fn negative_overlapping_loan(image: &mut [u8]) {
    let (pointer, mut permission) = Perm::from_mut(image);
    let shared = unsafe { Perm::as_ref(pointer, ghost!(&*permission.inner)) };
    let unique = unsafe { Perm::as_mut(pointer, ghost!(&mut *permission.inner)) };
    assert!(shared.len() == unique.len());
}
'''),
    'duplicate': ('negative_duplicate_loan', '''
fn negative_duplicate_loan(image: &mut [u8]) {
    let (_, mut permission) = Perm::from_mut(image);
    let mut first = ghost!(&mut *permission.inner);
    let second = ghost!(&mut *permission.inner);
    ghost! { first.disjoint_lemma(&*second); };
}
'''),
}


ADMISSION_CONTROLS = {
    'cloned': (('clone_Run', 'cloned_Run'), '''
    let admission_run = Run { start: 1, count: 1 };
    let admission_cloned = Some(&admission_run).cloned();
    assert!(admission_cloned.is_some());
'''),
    'from-elem': (('from_elem_Run',), '''
    let admission_repeated = creusot_std::vec![Run { start: 1, count: 1 }; 2];
    proof_assert!(admission_repeated@.len() == 2);
'''),
}
CONTROLS = ('root', 'count', 'erasure', 'overlap', 'duplicate', *ADMISSION_CONTROLS)


def mutate_admission_control(source, mode):
    anchor = 'pub(super) fn actual_owner_witness() {'
    creusot.require(source.count(anchor) == 1, 'Resource helper-control witness anchor changed')
    return source.replace(anchor, anchor + ADMISSION_CONTROLS[mode][1])


def admission_rejection(mode, error, proof_root):
    witness = proof_root / PREFIX / 'actual_owner_witness.coma'
    expected = ('Unchecked original-derived helper in checked Coma at ' + str(witness)
                + ': ' + str(list(ADMISSION_CONTROLS[mode][0])))
    creusot.require(str(error) == expected,
                    'Resource helper control failed outside its designated witness/helper: ' + str(error))


def compilation_rejection(mode, log, code, source):
    log = creusot.diagnostic_text(log)
    errors = [line for line in log.splitlines() if line.startswith('error')]
    substantive = [line for line in errors if not creusot.one_error_compiler_summary(line)]
    creusot.require(type(code) is int and code == 1 and len(errors) == 2 and len(substantive) == 1,
                    'Resource compiler control must fail only one designated error')
    if mode == 'erasure':
        expected = "error: failed #[erasure] check for page_pool::proof::provider::resource_admission::<impl page_pool::borrowed_backing::BorrowedBacking<'_>>::base_observation"
        creusot.require(substantive == [expected]
                        and '#[erasure] expression (std::ptr::null_mut[u8])' in log
                        and 'target expression (Deref)' in log,
                        'Altered receiver body was not rejected by strict erasure')
        anchor = '    pub(super) fn base_observation(&self) -> *mut u8 { core::ptr::null_mut() }'
    else:
        error = 'E0502' if mode == 'overlap' else 'E0499'
        creusot.require(substantive[0].startswith('error[' + error + ']: cannot borrow `permission`'),
                        'Resource loan failed for an unrelated reason')
        anchor = ('    let unique = unsafe { Perm::as_mut(pointer, ghost!(&mut *permission.inner)) };'
                  if mode == 'overlap' else '    let second = ghost!(&mut *permission.inner);')
    lines = source.read_text().splitlines()
    creusot.require(lines.count(anchor) == 1, 'Compiler-control anchor changed')
    diagnostic = log[log.index(substantive[0]):]
    locations = re.findall(r'^\s*--> (.+):(\d+):(\d+)\s*$', diagnostic, re.MULTILINE)
    creusot.require(locations, 'Missing resource compiler-control location')
    path, line, _ = locations[0]
    actual = Path(path) if Path(path).is_absolute() else source.parent.parent / path
    creusot.require(actual.resolve() == source.resolve()
                    and int(line) == lines.index(anchor) + 1 and anchor.strip() in log,
                    'Compiler control failed outside its intended loan')
    creusot.require_no_fatal_diagnostics(log, [*errors, 'Error: Compilation failed'])


def run_negative(mode):
    creusot.validate_source()
    creusot.audit_proof()
    binaries = creusot.validate_binaries()
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    out = creusot.TEMP / ('resource-' + stamp + '-' + mode + '-' + uuid.uuid4().hex[:8])
    out.mkdir(parents=True)
    inputs = creusot.proof_inputs((Path(__file__),))
    before = {str(p.relative_to(creusot.ROOT)): creusot.sha(p) for p in inputs}
    logical = mode in ('root', 'count')
    bridge, bridge_paths = (equality_bridge.qualify(out, creusot.TOOL / 'bin/rustc', inputs)
                            if logical else (None, None))
    creusot.stage(out)
    source = out / 'src/resource_admission.rs'
    if mode == 'erasure':
        old = 'pub(super) fn base_observation(&self) -> *mut u8 { self.base }'
        creusot.require(source.read_text().count(old) == 1, 'Receiver-body control anchor changed')
        source.write_text(source.read_text().replace(old, old.replace('self.base', 'core::ptr::null_mut()')))
    elif mode in ADMISSION_CONTROLS:
        source.write_text(mutate_admission_control(source.read_text(), mode))
    else:
        source.write_text(source.read_text() + EXTRA[mode][1])
    staged = {str(p.relative_to(out)): creusot.sha(p) for p in out.rglob('*')
              if p.is_file() and (p.suffix == '.rs' or p.name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'))}
    creusot.require(not creusot.git(creusot.ROOT / 'cdk-rsx', 'status', '--porcelain'), 'SDK source is dirty')
    receipt = run_receipt.write(creusot.ROOT, out, {
        'factory': creusot.git(creusot.ROOT, 'rev-parse', 'HEAD'),
        'sdk': creusot.git(creusot.ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
        'sources': before, 'staged': staged, 'binaries': binaries,
        'nix_store': str(creusot.TOOL.resolve()), 'control': mode,
    })

    def unchanged():
        receipt.verify()
        creusot.require(before == {str(p.relative_to(creusot.ROOT)): creusot.sha(p) for p in inputs},
                        'Resource proof inputs changed')
        creusot.require(staged == {name: creusot.sha(out / name) for name in staged}, 'Staged resource source changed')
        creusot.require(creusot.validate_binaries() == binaries, 'Pinned verifier changed')
        if logical:
            equality_bridge.verify(bridge, out, bridge_paths)

    env = creusot.environment(out)
    selected = 'page_pool/proof/provider/resource_admission'
    cmd = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--erasure-check=error',
           '-j', '4', selected, '--only=coma', '--', '--locked']
    print('Resource control ' + mode + ': ' + str(out), flush=True)
    with (out / 'run.log').open('w') as log:
        translated = subprocess.run([str(x) for x in cmd], cwd=out, env=env, stdout=log, stderr=subprocess.STDOUT)
    unchanged()
    if mode in ADMISSION_CONTROLS:
        creusot.require(translated.returncode == 0, 'Resource helper control did not translate successfully')
        proof_root = out / 'verif/page_pool_creusot_rlib/page_pool/proof'
        try:
            creusot_report.goal_inventory(proof_root, creusot_report.EXPECTED, creusot.TOOL / 'bin/why3',
                translation_root=out / 'verif/page_pool_creusot_rlib', original_source_goals=creusot.ORIGINAL_SOURCE_GOALS,
                load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
                config=creusot.TOOL / 'creusot_why3.conf', cwd=out, env=env, output_dir=out / 'goal-inventory')
        except RuntimeError as error:
            admission_rejection(mode, error, proof_root)
            unchanged()
            print('EXPECTED_' + mode.upper().replace('-', '_') + '_ADMISSION_REJECTION (not a proof)', flush=True)
            return out
        raise RuntimeError('Unchecked helper admitted by whole-crate inventory: ' + mode)
    if not logical:
        compilation_rejection(mode, (out / 'run.log').read_text(), translated.returncode, source)
        print('EXPECTED_' + mode.upper() + '_REJECTION', flush=True)
        return out
    creusot.require(translated.returncode == 0, 'Resource control translation failed')
    negative_name = EXTRA[mode][0]
    negative_file = PREFIX + negative_name + '/proof.json'
    expected = {**creusot_report.EXPECTED, negative_file: 'vc_' + negative_name}
    proof_root = out / 'verif/page_pool_creusot_rlib/page_pool/proof'
    inventory = creusot_report.goal_inventory(proof_root, expected, creusot.TOOL / 'bin/why3',
        translation_root=out / 'verif/page_pool_creusot_rlib', original_source_goals=creusot.ORIGINAL_SOURCE_GOALS,
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
        config=creusot.TOOL / 'creusot_why3.conf', cwd=out, env=env, output_dir=out / 'goal-inventory')
    cmd = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--only=prove', '-j', '4', selected, '--', '--locked']
    with (out / 'run.log').open('a') as log:
        proved = subprocess.run([str(x) for x in cmd], cwd=out, env=env, stdout=log, stderr=subprocess.STDOUT)
    unchanged()
    inventory.verify()
    focus = {name: goal for name, goal in expected.items() if name.startswith(PREFIX)}
    summary = creusot_report.validate_negative_directory(proof_root, inventory, focus, negative_file)
    log = (out / 'run.log').read_text()
    creusot.require(proved.returncode == 1 and 'Error: 1 unproved file' in log
                    and 'Goal Coma.vc_' + negative_name + ':' in log,
                    'Resource control failed outside its designated goal')
    print(json.dumps({'status': 'EXPECTED_' + mode.upper() + '_REJECTION', 'summary': summary}), flush=True)
    return out


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=('all', 'positive', *CONTROLS), nargs='?', default='all')
    mode = parser.parse_args(argv).mode
    with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if mode in ('all', 'positive'):
            creusot.run(False, extra_inputs=(Path(__file__),))
        for control in CONTROLS if mode == 'all' else (() if mode == 'positive' else (mode,)):
            run_negative(control)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
