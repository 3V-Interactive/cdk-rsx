#!/usr/bin/env python3
"""Check actual buddy splitting with universal same-execution cell conservation."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import allocator_refinement as allocator
import buddy_fragments
import buddy_numeric
import buddy_clear_bridge
import buddy_steps_bridge
import creusot
import creusot_frontend
import creusot_report
import kani_obligations

ROOT = creusot.ROOT
PROOF = ROOT / 'verification/proofs/allocator/creusot/acquire.rs'
NAMES = ('split_geometry', 'split_coverage_all', 'split_metadata_proof',
         'split_seven_levels_resource_client', 'split_no_levels_resource_client')
EXPECTED = {**allocator.EXPECTED,
            **{'acquire/' + name + '/proof.json': 'vc_' + name for name in NAMES}}


def split_fragment(source):
    acquire = buddy_fragments.unique_between(source, b'    unsafe fn acquire_span(', b'    unsafe fn release_span(')
    fragment = buddy_fragments.unique_between(acquire, b'            while found > order {',
                                              b'            self.rebin_page(page, previous_bin);')
    creusot.require(fragment.endswith(b'            (*page).live_spans += 1;\n'),
                    'Acquisition counter boundary changed')
    wrapper = (b'\n#[trusted]\nunsafe fn proof_split_metadata(page: *mut PageHeader, offset: usize, '
               b'mut found: usize, order: usize) {\n    unsafe {\n' + fragment + b'    }\n}\n')
    creusot.require(wrapper.count(fragment) == 1, 'Split fragment was not retained exactly')
    return wrapper


def audit(source):
    attribute = '#[erasure(super::super::proof_split_metadata)]'
    creusot.require(source.count(attribute) == 1, 'Unexpected split erasure inventory')
    ordinary = source.replace(attribute, '')
    allocator.audit_checked_source(ordinary)
    creusot.require('proof_split_metadata' not in [t.text for t in kani_obligations.tokens(ordinary)],
                    'Original split target referenced by checked code')


def stage(output, control):
    proof = PROOF.read_text()
    audit(proof)
    if control == 'erasure':
        creusot.require(proof.count('            found -= 1;') == 1, 'Split erasure anchor changed')
        proof = proof.replace('            found -= 1;', '            found -= 2;')
    elif control == 'semantic':
        anchor = '#[ensures((^*own).val().live_spans@ == (**own).val().live_spans@ + 1)]'
        creusot.require(proof.count(anchor) == 1, 'Split semantic anchor changed')
        proof = proof.replace(anchor, anchor + '\n#[ensures((^*own).val().live_spans == (**own).val().live_spans)]')
    elif control == 'coverage':
        anchor = '== free_prefix((**own).val().free@, cell, 8) + pending(offset, found, cell))]'
        creusot.require(proof.count(anchor) == 1, 'Universal conservation control anchor changed')
        proof = proof.replace(anchor, anchor.replace('cell))]', 'cell) + 1)]'))
    elif control is not None:
        raise RuntimeError('Unknown acquisition control')
    allocator.stage(output, None)
    main = output / 'src/lib.rs'
    main.write_bytes(main.read_bytes() + split_fragment(allocator.PRODUCT.read_bytes()))
    buddy = output / 'src/buddy.rs'
    buddy.write_text(buddy.read_text() + '\n#[path="acquire.rs"] mod acquire;\n')
    (output / 'src/acquire.rs').write_text(proof)
    return {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def run(control=None, translate_only=False):
    checkout = {name: creusot.git(where, 'rev-parse', 'HEAD') for name, where in
                (('factory', ROOT), ('sdk', ROOT / 'cdk-rsx'))}
    creusot.require(not creusot.git(ROOT, 'status', '--porcelain'), 'Acquisition proof requires a clean factory')
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    buddy_steps_bridge.audit()
    paths = list(dict.fromkeys([PROOF, Path(__file__), Path(allocator.__file__),
        *allocator.PROOF.parent.glob('*.rs'), Path(buddy_fragments.__file__), Path(allocator.bin_live_count.__file__),
        Path(kani_obligations.__file__), *buddy_numeric.INPUTS, *buddy_clear_bridge.INPUTS,
        *buddy_steps_bridge.INPUTS, Path(creusot.__file__), Path(creusot.__file__).with_suffix('.toml'),
        Path(creusot_report.__file__), Path(creusot_frontend.__file__),
        ROOT / 'verification/tools/provider_resource.py', *creusot.FRONTEND_PATCHES,
        *[creusot.PROOF_DIR / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]))
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}
    creusot.require(not creusot.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'SDK must be clean')
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = creusot.TEMP / ('buddy-acquire-' + stamp + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged = stage(output, control)
    metadata = {**checkout, 'sources': before, 'staged': staged, 'binaries': binaries, 'control': control}
    (output / 'inputs.json').write_text(json.dumps(metadata, indent=2) + '\n')
    metadata_sha = creusot.sha(output / 'inputs.json')

    def verify():
        creusot.validate_source()
        creusot.require(before == {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}, 'Acquisition sources changed')
        creusot.require(all((output / name).is_file() and not (output / name).is_symlink()
                            for name in ('inputs.json', *staged)),
                        'Acquisition metadata/staged input is missing or symlinked')
        creusot.require(staged == {name: creusot.sha(output / name) for name in staged}, 'Acquisition staging changed')
        creusot.require(metadata_sha == creusot.sha(output / 'inputs.json'), 'Acquisition metadata changed')
        creusot.require(creusot.validate_binaries() == binaries, 'Acquisition tools changed')
        creusot.require(checkout == {name: creusot.git(where, 'rev-parse', 'HEAD') for name, where in
            (('factory', ROOT), ('sdk', ROOT / 'cdk-rsx'))}, 'Acquisition checkout changed')
        creusot.require(not creusot.git(ROOT, 'status', '--porcelain'), 'Acquisition factory changed')
        creusot.require(not creusot.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'SDK changed')

    env = creusot.environment(output)
    print('Buddy acquisition proof: ' + str(output), flush=True)
    command = [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error',
               'proof', '--only=coma', '--', '--locked', '--offline']
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(command, cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify()
    if control == 'erasure':
        creusot.require(result.returncode == 1, 'Changed splitting body did not return its exact rejection code')
        creusot_frontend.require_rejection((output / 'run.log').read_text(),
            'failed #[erasure] check for proof::acquire::split_metadata_proof')
        print('EXPECTED_ERASURE_REJECTION', flush=True)
        return
    creusot.require(result.returncode == 0, 'Acquisition translation failed: ' + str(output / 'run.log'))
    reports = output / 'verif/page_pool_creusot_rlib/proof'
    inventory = creusot_report.goal_inventory(reports, EXPECTED, creusot.TOOL / 'bin/why3',
        translation_root=reports.parent, load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
        config=creusot.TOOL / 'creusot_why3.conf', cwd=output, env=env, output_dir=output / 'goal-inventory')
    if translate_only:
        inventory.verify(); verify()
        print('TRANSLATED (not proved)', flush=True)
        return
    with (creusot.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        numeric, numeric_paths = buddy_numeric.qualify(output, paths)
        bitmap, bitmap_paths = buddy_clear_bridge.qualify(output, paths)
        footprint, footprint_paths = buddy_steps_bridge.qualify(output, paths, bitmap, bitmap_paths)

    def qualified():
        verify(); inventory.verify()
        buddy_numeric.verify(numeric, output, numeric_paths)
        buddy_clear_bridge.verify(bitmap, output, bitmap_paths)
        buddy_steps_bridge.verify(footprint, output, footprint_paths)
    qualified()
    with (output / 'run.log').open('a') as log:
        result = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove', '-j', '4',
                                 'proof', '--', '--locked', '--offline'],
                                cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    qualified()
    if control in ('semantic', 'coverage'):
        allocator.require_logical_rejection((output / 'run.log').read_text(), result.returncode, 'vc_split_metadata_proof')
        creusot_report.validate_negative_directory(reports, inventory, EXPECTED, 'acquire/split_metadata_proof/proof.json')
        print('EXPECTED_SEMANTIC_REJECTION', flush=True)
    else:
        creusot.require(result.returncode == 0, 'Acquisition proof failed: ' + str(output / 'run.log'))
        print('PASS ' + str(creusot_report.validate_directory(reports, inventory, expected=EXPECTED)), flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('positive', 'erasure', 'semantic', 'coverage', 'all'), default='all', nargs='?')
    parser.add_argument('--translate-only', action='store_true')
    args = parser.parse_args()
    try:
        with creusot.cache_lease():
            with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                for control in (None, 'erasure', 'semantic', 'coverage') if args.action == 'all' else (None if args.action == 'positive' else args.action,):
                    run(control, args.translate_only)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Acquisition proof refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
