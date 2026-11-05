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
import buddy_clear_bridge
import buddy_steps_bridge
import buddy_fragments
import bin_live_count
import kani_obligations
from provider_resource import complete_item

ROOT = creusot.ROOT
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs'
PROOF = ROOT / 'verification/proofs/allocator/creusot/buddy.rs'
HELPERS = ('tree_start', 'block_bytes', 'tree_index', 'order_word_mask', 'order_bit_mask', 'ceil64', 'set_free', 'largest_order')
EXPECTED = {name + '_proof/proof.json': 'vc_' + name + '_proof' for name in HELPERS if name != 'ceil64'}
EXPECTED['ceil64_model_checked/proof.json'] = 'vc_ceil64_model_checked'
EXPECTED['set_free_resource_client/proof.json'] = 'vc_set_free_resource_client'
EXPECTED['clear_free_resource_client/proof.json'] = 'vc_clear_free_resource_client'
EXPECTED['free_count_checked/proof.json'] = 'vc_free_count_checked'
EXPECTED.update({'coalesce/release_metadata_proof/proof.json': 'vc_release_metadata_proof',
                 'coalesce/release_live_count_proof/proof.json': 'vc_release_live_count_proof',
                 'coalesce/release_nonfinal_client/proof.json': 'vc_release_nonfinal_client',
                 'coalesce/release_nonfinal_owning_client/proof.json': 'vc_release_nonfinal_owning_client',
                 'coalesce/release_last_count_owning_client/proof.json': 'vc_release_last_count_owning_client',
                 'coalesce/merge_coverage_all/proof.json': 'vc_merge_coverage_all',
                 'coalesce/insertion_coverage_all/proof.json': 'vc_insertion_coverage_all',
                 'coalesce/coalesce_resource_client/proof.json': 'vc_coalesce_resource_client',
                 'coalesce/coalesce_merge_resource_client/proof.json': 'vc_coalesce_merge_resource_client'})


def audit_checked_source(source):
    banned = {*HELPERS, 'clear_free', 'free_count', 'proof_release_metadata', 'proof_release_live_count'}
    erasures = {'erasure(super::' + name + ')' for name in HELPERS}
    erasures.update(('erasure(super::clear_free)', 'erasure(super::coverage::free_count)',
                     'erasure(super::super::proof_release_metadata)', 'erasure(super::super::proof_release_live_count)'))
    items, ordinary, cursor = kani_obligations.tokens(source), [], 0
    while cursor < len(items):
        if items[cursor].text == '#' and cursor + 1 < len(items) and items[cursor + 1].text == '[':
            end = kani_obligations.closing(items, cursor + 1)
            attribute = items[cursor + 2:end]
            creusot.require(not any(item.text in {'trusted', 'assume', 'ignore', 'external_body'} for item in attribute),
                            'Allocator proof has an unchecked assumption')
            if attribute and attribute[0].text == 'erasure':
                creusot.require(''.join(item.text for item in attribute) in erasures, 'Unreviewed allocator erasure target')
                cursor = end + 1
                continue
        ordinary.append(items[cursor].text)
        cursor += 1
    creusot.require(not any(ordinary[index:index + 4] == ['Ghost', ':', ':', 'conjure'] for index in range(len(ordinary))),
                    'Allocator proof has an unchecked assumption')
    creusot.require(not any(token in banned for token in ordinary),
                    'Original trusted target referenced by checked algorithm')


def stage(output, control):
    product = PRODUCT.read_text()
    proof = PROOF.read_text()
    audit_checked_source(proof)
    coalesce = PROOF.with_name('coalesce.rs').read_text()
    audit_checked_source(coalesce)
    targets = re.findall(r'#\[erasure\(super::(\w+)\)\]', proof)
    creusot.require(tuple(targets) == HELPERS, 'Allocator erasure target inventory changed')
    if control == 'erasure':
        anchor = 'fn block_bytes_proof(order: usize) -> usize { MIN_BLOCK << order }'
        creusot.require(proof.count(anchor) == 1, 'Allocator erasure control anchor changed')
        proof = proof.replace(anchor, anchor.replace('MIN_BLOCK << order', 'MIN_BLOCK << (order + 1)'))
    elif control == 'semantic':
        anchor = '#[ensures(result == width(order))]'
        creusot.require(proof.count(anchor) == 1, 'Allocator semantic control anchor changed')
        proof = proof.replace(anchor, anchor + '\n#[ensures(result == 0usize)]')
    elif control == 'coalesce-erasure':
        creusot.require(coalesce.count('order += 1;') == 1, 'Coalescing erasure control anchor changed')
        coalesce = coalesce.replace('order += 1;', 'order += 2;')
    elif control == 'prefix-erasure':
        anchor = '(*Perm::as_mut(page, ghost!(&mut **own))).live_spans -= 1;'
        creusot.require(coalesce.count(anchor) == 1, 'Release prefix erasure anchor changed')
        coalesce = coalesce.replace(anchor, anchor.replace('-= 1;', '-= 2;'))
    elif control == 'frame-semantic':
        anchor = '#[ensures((^*own).val().live_spans == (**own).val().live_spans && (^*own).val().band == (**own).val().band)]'
        creusot.require(coalesce.count(anchor) == 1, 'Coalescing frame control anchor changed')
        coalesce = coalesce.replace(anchor, anchor + '\n#[ensures((^*own).val().live_spans@ == (**own).val().live_spans@ + 1)]')
    elif control == 'coverage-semantic':
        anchor = '== free_prefix((**own).val().free@, cell, 8) + pending(offset, order, cell))]'
        creusot.require(coalesce.count(anchor) == 2, 'Universal release control anchor changed')
        false_post = ('\n#[ensures(forall<cell: usize> cell < 256usize ==> '
                      'free_prefix((^*own).val().free@, cell, 8) '
                      '== free_prefix((**own).val().free@, cell, 8) + pending(offset, order, cell) + 1)]')
        coalesce = coalesce.replace(anchor, anchor + false_post, 1)
    elif control not in (None, 'numeric-model'):
        raise RuntimeError('Unexpected allocator control')
    constants = [line for line in product.splitlines() if re.match(r'^(?:pub )?const (?:PAGE|MIN_BLOCK|ORDERS|CELLS|TREE_BITS|TREE_WORDS):', line)]
    creusot.require(len(constants) == 6, 'Allocator source constant inventory changed')
    targets = []
    for name in HELPERS:
        signature = ('unsafe fn ' if name == 'set_free' else 'fn ' if name in ('ceil64', 'largest_order') else 'const fn ') + name + '('
        target_source = product if name != 'ceil64' else buddy_numeric.MODEL.read_text()
        targets.append('#[trusted]\n' + complete_item(target_source, signature))
    targets.append('#[trusted]\n' + complete_item(product, 'unsafe fn clear_free('))
    fragment, _receipt = buddy_fragments.stage(product.encode(), 'coalesce')
    targets.append(fragment.decode().replace('#[cfg(kani)]', '#[trusted]'))
    prefix, _receipt = bin_live_count.stage(product.encode())
    targets.append(prefix.decode().replace('#[cfg(kani)]', '#[trusted]'))
    (output / 'src').mkdir()
    (output / 'src/lib.rs').write_text('#![allow(dead_code)]\n#![recursion_limit="256"]\n'
        '#[cfg(not(all(target_pointer_width="64", target_endian="little")))]\n'
        'compile_error!("allocator refinement is native64 little-endian");\n'
        'use creusot_std::prelude::*;\n'
        + '\n'.join('#[trusted]\n#[constant(eval)]\n' + line for line in constants)
        + '\n#[repr(C)]\n' + complete_item(product, 'struct PageHeader {')
        + '\n' + '\n'.join(targets)
        + '\nmod coverage { use super::*; #[trusted] #[constant(eval)]\n'
        + next(line for line in (ROOT / 'verification/proofs/allocator/shared/coverage.rs').read_text().splitlines() if line.startswith('pub(crate) const LEVEL_STARTS:'))
        + '\n#[trusted]\n' + complete_item((ROOT / 'verification/proofs/allocator/shared/coverage.rs').read_text(), 'pub(crate) fn free_count(') + '\n}\n'
        + '\n#[path="buddy.rs"] mod proof;\n')
    (output / 'src/buddy.rs').write_text(proof)
    numeric = buddy_numeric.SPEC.read_text()
    if control == 'numeric-model':
        anchor = '#[ensures(result@ == (self@ + 63) / 64)]'
        creusot.require(numeric.count(anchor) == 1, 'Numeric model-control anchor changed')
        numeric = numeric.replace(anchor, '#[ensures(result@ == self@ / 64)]')
    (output / 'src/numeric.rs').write_text(numeric)
    (output / 'src/clear.rs').write_bytes(buddy_clear_bridge.IMPORT.read_bytes())
    (output / 'src/steps.rs').write_bytes(buddy_steps_bridge.IMPORT.read_bytes())
    (output / 'src/coalesce.rs').write_text(coalesce)
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF_DIR / name).read_bytes())
    return {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def require_logical_rejection(log, exit_code, main_goal):
    creusot.require(type(exit_code) is int and exit_code == 1, 'Unexpected logical control exit code')
    errors = re.findall(r'^(?:Error:|error:|error\[[^]]+\]:).*$', log, re.M)
    creusot.require(re.findall(r'^Goal Coma\.([^:\s]+):', log, re.M) == [main_goal]
        and errors == ['Error: 1 unproved file', "Error: 'why3find prove' failed"]
        and 'panicked at' not in log and 'internal compiler error' not in log,
        'Unexpected logical control diagnostics')


def run(control, translate_only=False):
    checkout = {name: creusot.git(where, 'rev-parse', 'HEAD') for name, where in
                (('factory', ROOT), ('sdk', ROOT / 'cdk-rsx'))}
    creusot.require(not creusot.git(ROOT, 'status', '--porcelain'), 'Allocator proof requires a clean factory')
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    buddy_numeric.audit()
    buddy_clear_bridge.audit()
    buddy_steps_bridge.audit()
    paths = list(dict.fromkeys([PRODUCT, PROOF, Path(__file__), Path(creusot.__file__),
             Path(creusot.__file__).with_suffix('.toml'), Path(creusot_report.__file__), Path(creusot_frontend.__file__),
             Path(__file__).with_name('provider_resource.py'), *buddy_numeric.INPUTS, *buddy_clear_bridge.INPUTS, *buddy_steps_bridge.INPUTS, PROOF.with_name('coalesce.rs'), Path(kani_obligations.__file__), Path(buddy_fragments.__file__), Path(bin_live_count.__file__), ROOT / 'verification/proofs/allocator/shared/coverage.rs', *creusot.FRONTEND_PATCHES,
             *[creusot.PROOF_DIR / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]))
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}
    creusot.require(not creusot.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Allocator source proof requires a clean SDK')
    output = creusot.TEMP / ('allocator-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged = stage(output, control)
    (output / 'inputs.json').write_text(json.dumps({
        **checkout,
        'sources': before, 'staged': staged, 'control': control, 'binaries': binaries,
    }, indent=2) + '\n')
    metadata_sha = creusot.sha(output / 'inputs.json')

    def verify_inputs():
        creusot.validate_source()
        creusot.require(before == {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}, 'Allocator proof source changed')
        creusot.require(all((output / name).is_file() and not (output / name).is_symlink()
                            for name in ('inputs.json', *staged)), 'Allocator metadata/staged input is missing or symlinked')
        creusot.require(staged == {name: creusot.sha(output / name) for name in staged}, 'Allocator staged proof changed')
        creusot.require(metadata_sha == creusot.sha(output / 'inputs.json'), 'Allocator metadata changed')
        creusot.require(creusot.validate_binaries() == binaries, 'Allocator verifier changed')
        creusot.require(checkout == {name: creusot.git(where, 'rev-parse', 'HEAD') for name, where in
            (('factory', ROOT), ('sdk', ROOT / 'cdk-rsx'))}, 'Allocator checkout changed')
        creusot.require(not creusot.git(ROOT, 'status', '--porcelain'), 'Allocator factory changed')
        creusot.require(not creusot.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Allocator SDK changed')

    print('Allocator source proof: ' + str(output), flush=True)
    argv = [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error',
            'proof', '--only=coma', '--', '--locked', '--offline']
    env = creusot.environment(output)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(argv, cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify_inputs()
    if control in ('erasure', 'coalesce-erasure', 'prefix-erasure'):
        creusot.require(result.returncode == 1, 'Allocator changed body did not produce its exact rejection exit')
        target = {'erasure': 'proof::block_bytes_proof', 'coalesce-erasure': 'proof::coalesce::release_metadata_proof',
                  'prefix-erasure': 'proof::coalesce::release_live_count_proof'}[control]
        creusot_frontend.require_rejection((output / 'run.log').read_text(),
            'failed #[erasure] check for ' + target)
        print('EXPECTED_ERASURE_REJECTION (compiler control, no theorem)', flush=True)
        return
    creusot.require(result.returncode == 0, 'Allocator translation failed: ' + str(output / 'run.log'))
    root = output / 'verif/page_pool_creusot_rlib/proof'
    inventory = creusot_report.goal_inventory(root, EXPECTED, creusot.TOOL / 'bin/why3',
        translation_root=output / 'verif/page_pool_creusot_rlib',
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output, env=env, output_dir=output / 'goal-inventory')
    if translate_only:
        inventory.verify()
        verify_inputs()
        print('TRANSLATED (not proved; no primitive theorem imported)', flush=True)
        return
    # Qualification precedes every proof search/consumption, rather than ordinary
    # authoring/type errors. All original and translated inputs stay frozen.
    with (creusot.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        bridge, bridge_paths = buddy_numeric.qualify(output, paths)
        bitmap, bitmap_paths = buddy_clear_bridge.qualify(output, paths)
        footprint, footprint_paths = buddy_steps_bridge.qualify(output, paths, bitmap, bitmap_paths)
    verify_inputs()
    inventory.verify()
    buddy_numeric.verify(bridge, output, bridge_paths)
    buddy_clear_bridge.verify(bitmap, output, bitmap_paths)
    buddy_steps_bridge.verify(footprint, output, footprint_paths)
    selected = 'proof/ceil64_model_checked' if control == 'numeric-model' else 'proof'
    with (output / 'run.log').open('a') as log:
        result = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove', '-j', '4', selected, '--', '--locked', '--offline'],
            cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify_inputs()
    inventory.verify()
    buddy_numeric.verify(bridge, output, bridge_paths)
    buddy_clear_bridge.verify(bitmap, output, bitmap_paths)
    buddy_steps_bridge.verify(footprint, output, footprint_paths)
    if control == 'numeric-model':
        require_logical_rejection((output / 'run.log').read_text(), result.returncode, 'vc_ceil64_model_checked')
        relative = 'ceil64_model_checked/proof.json'
        found = {p.relative_to(root).as_posix() for p in root.rglob('proof.json')}
        creusot.require(found == {relative}, 'Unexpected numeric-model reports')
        report = creusot_report.parse_report((root / relative).read_text())
        creusot_report.validate_expected_rejection(report, EXPECTED[relative], inventory.goals[relative])
        print('EXPECTED_NUMERIC_MODEL_REJECTION', flush=True)
    elif control in ('semantic', 'frame-semantic', 'coverage-semantic'):
        target = 'block_bytes_proof/proof.json' if control == 'semantic' else 'coalesce/release_metadata_proof/proof.json'
        require_logical_rejection((output / 'run.log').read_text(), result.returncode, EXPECTED[target])
        creusot_report.validate_negative_directory(root, inventory, EXPECTED, target)
        print('EXPECTED_SEMANTIC_REJECTION', flush=True)
    else:
        creusot.require(result.returncode == 0, 'Allocator proof failed: ' + str(output / 'run.log'))
        print('PASS ' + str(creusot_report.validate_directory(root, inventory, expected=EXPECTED)), flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('positive', 'erasure', 'coalesce-erasure', 'prefix-erasure', 'semantic', 'frame-semantic', 'coverage-semantic', 'numeric-model', 'all'), default='all', nargs='?')
    parser.add_argument('--translate-only', action='store_true')
    args = parser.parse_args()
    try:
        with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            for control in (None, 'erasure', 'coalesce-erasure', 'prefix-erasure', 'semantic', 'frame-semantic', 'coverage-semantic', 'numeric-model') if args.action == 'all' else (None if args.action == 'positive' else args.action,): run(control, args.translate_only)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Allocator proof refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
