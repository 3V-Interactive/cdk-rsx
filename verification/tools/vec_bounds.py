#!/usr/bin/env python3
"""Qualify the actual read-only VecBounds adapter; no payload/growth model."""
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
import equality_bridge
import provider_resource
import run_receipt

ROOT = creusot.ROOT
MEMORY = provider_resource.MEMORY
REGION = MEMORY.parent / 'memory/region.rs'
QUERY = ROOT / 'verification/proofs/provider/creusot/vec_bounds_query.rs'
WITNESS = QUERY.with_name('vec_bounds_witness.rs')
PREFIX = 'queries/vec_bounds_query/'
NEW = {PREFIX + 'config_query/proof.json': 'vc_config_query',
       PREFIX + 'admitted_client/proof.json': 'vc_admitted_client',
       'claim/vec_bounds_witness/owned_queries/proof.json': 'vc_owned_queries'}
NEW.update({PREFIX + 'impl_VecBounds/' + name + '/proof.json': 'vc_' + name
            for name in ('base_query', 'pages_query', 'pool_query', 'contains_query')})
NEW.update({PREFIX + 'impl_Pool_VecBounds/' + name + '/proof.json': 'vc_' + name
            for name in ('attach_query', 'word_query', 'committed_query', 'contains_query')})
SUPPORT = ('queries/query_geometry', 'queries/range_match_correspondence',
    'owner_step_geometry', 'bit_queries/chunk_matches', 'bit_queries/first_set_bit',
    'initialize/impl_Pool_B/initialize_proof', 'updates/impl_Pool_B/mark_proof',
    'claim/marked_valid', 'validation/impl_Pool_B/validate_proof',
    'impl_Pool_B/install_store_proof', 'recovery/impl_Pool_B/into_backing_proof',
    'provider/borrow_control', 'provider/impl_PhysicalState/control',
    'provider/impl_PhysicalState/control_mut')
EXPECTED = {**NEW, **{name + '/proof.json': creusot_report.EXPECTED[name + '/proof.json'] for name in SUPPORT}}
ORIGINAL = {**creusot.ORIGINAL_SOURCE_GOALS,
    'page_pool/impl_Clone_for_VecBounds/clone.coma': frozenset(('vc_clone_VecBounds',))}
SCOPE = ('actual Copy VecBounds read-only metadata binding and exact native64 sparse byte query; '
         'separate real metadata permission, no ResourceBacking/payload/growth implementation')


def annotate(text):
    marker = '#[creusot_std::prelude::trusted]'
    creusot.require(marker not in text, 'Product target already annotated')
    staged = re.sub(r'(?m)^([ \t]*)((?:pub(?:\([^)]*\))? )?(?:unsafe )?fn )',
                    lambda m: m[1] + marker + '\n' + m[1] + m[2], text)
    recovered = re.sub(r'(?m)^[ \t]*#\[creusot_std::prelude::trusted\]\n', '', staged)
    creusot.require(recovered == text, 'Vec bounds target staging changed source')
    return staged


def audit(query):
    creusot.require(query.count('#[trusted]') == 1 and 'Ghost::conjure' not in query
        and not re.search(r'\b(?:assume|admit)\s*!?\(', query), 'Unexpected query trust')
    creusot.require('impl ResourceBacking for VecBounds' not in query,
                    'Copy query view cannot implement payload authority')
    ordinary = re.sub(r'#\[erasure\([^\n]*\)\]', '', query)
    creusot.require(not re.search(r'\.\s*(?:pool|contains|read|word|committed_pages)\s*\(', ordinary),
                    'Checked query called an unchecked original method')
    creusot.require(creusot.function_body(query, 'read_query') ==
        creusot.function_body(provider_resource.POOL.read_text(), 'read'),
        'Raw read differs from the admitted primitive')


def stage(output, control=None):
    creusot.stage(output)
    crate = output / 'src/lib.rs'
    crate.write_text(crate.read_text() + '\n#[cfg(not(all(target_pointer_width="64", target_endian="little")))]\ncompile_error!("VecBounds proof requires native64 little endian");\n')
    memory = MEMORY.read_text()
    pieces = [
        '#[derive(Clone, Copy)]\n' + provider_resource.complete_item(memory, 'struct VecBounds'),
        provider_resource.complete_item(memory, 'unsafe impl page_pool::Backing for VecBounds'),
        provider_resource.complete_item(memory, 'impl VecBounds'),
        provider_resource.complete_item(memory, 'unsafe impl RetainedBounds for VecBounds'),
        provider_resource.complete_item(memory, 'fn native_pool_config()'),
    ]
    trait = provider_resource.complete_item(REGION.read_text(), 'pub unsafe trait RetainedBounds')
    target = output / 'src/page_pool.rs'
    target.write_text(target.read_text() + '\nuse crate::page_pool;\n' + trait + '\n'
                      + '\n'.join(annotate(piece) for piece in pieces) + '\n')
    query, witness = QUERY.read_text(), WITNESS.read_text()
    audit(query)
    if control == 'erasure':
        old = 'if bytes.end <= page_pool::ROOT_BYTES {\n            return true;'
        creusot.require(query.count(old) == 1, 'Erasure control changed')
        query = query.replace(old, old.replace('return true;', 'return false;'))
    elif control == 'boundary':
        old = 'bytes.end <= ROOT_BYTES ||'
        creusot.require(query.count(old) == 1, 'Boundary control changed')
        query = query.replace(old, 'bytes.end < ROOT_BYTES ||')
    elif control == 'frame':
        old = 'assert!(image[0] == 0xa5u8);'
        creusot.require(witness.count(old) == 1, 'Frame control changed')
        witness = witness.replace(old, 'assert!(image[0] == 0x5au8);')
    (output / 'src/vec_bounds_query.rs').write_text(query)
    (output / 'src/vec_bounds_witness.rs').write_text(witness)
    for name, module in (('queries.rs', 'vec_bounds_query'), ('claim.rs', 'vec_bounds_witness')):
        path = output / 'src' / name
        path.write_text(path.read_text() + '\n#[path="' + module + '.rs"] pub(in crate::page_pool) mod ' + module + ';\n')
    return {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def run(control=None, translate=False, frontend=False):
    run_receipt.checkout(ROOT)
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    inputs = tuple(dict.fromkeys([QUERY, WITNESS, MEMORY, REGION, Path(__file__),
        Path(provider_resource.__file__), *creusot.proof_inputs(), *equality_bridge.input_paths()]))
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in inputs}
    output = creusot.TEMP / ('vec-bounds-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                            + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    bridge, bridge_paths = (None, ()) if frontend else equality_bridge.qualify(output, creusot.TOOL / 'bin/rustc', inputs)
    staged = stage(output, control)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'binaries': binaries,
        'scope': SCOPE, 'control': control, 'selected_support': SUPPORT, 'frontend_only': frontend})

    def verify():
        receipt.verify()
        creusot.require(before == {str(p.relative_to(ROOT)): creusot.sha(p) for p in inputs}, 'Bounds source changed')
        creusot.require(binaries == creusot.validate_binaries(), 'Bounds tool changed')
        if bridge is not None:
            equality_bridge.verify(bridge, output, bridge_paths)

    env = creusot.environment(output)
    command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--erasure-check=error',
               '--only=coma', '-j', '4', '--', '--locked', '--offline']
    print('VecBounds checkpoint:', output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify()
    log = (output / 'run.log').read_text()
    if control == 'erasure':
        creusot.require_erasure_rejection(log, result.returncode,
            'page_pool::proof::queries::vec_bounds_query::<impl page_pool::VecBounds>::contains_query')
        print('EXPECTED_ERASURE_REJECTION', output)
        return output
    creusot.require_no_fatal_diagnostics(log, ())
    creusot.require(result.returncode == 0, 'VecBounds translation failed: ' + str(output / 'run.log'))
    if frontend:
        print('UNQUALIFIED_FRONTEND_TRANSLATION_ONLY', output)
        return output
    root = output / 'verif/page_pool_creusot_rlib/page_pool/proof'
    all_expected = {**creusot_report.EXPECTED, **NEW}
    inventory = creusot_report.goal_inventory(root, all_expected, creusot.TOOL / 'bin/why3',
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output, env=env, output_dir=output / 'goal-inventory', translation_root=root.parent.parent,
        original_source_goals=ORIGINAL)
    verify()
    if translate:
        print('TRANSLATED_ONLY', len(inventory.goals), output)
        return output
    paths = ('queries/vec_bounds_query', 'claim/vec_bounds_witness', *SUPPORT)
    command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--only=prove', '-j', '8',
               *['page_pool/proof/' + p for p in paths], '--', '--locked', '--offline']
    with (output / 'run.log').open('a') as log:
        result = subprocess.run(list(map(str, command)), cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify()
    inventory.verify()
    log = (output / 'run.log').read_text()
    goals = {name: inventory.goals[name] for name in EXPECTED}
    if control:
        designated = (PREFIX + 'impl_VecBounds/contains_query/proof.json' if control == 'boundary'
                      else 'claim/vec_bounds_witness/owned_queries/proof.json')
        creusot.require_logical_rejection(log, result.returncode, EXPECTED[designated])
        summary = creusot_report.validate_negative_directory(root, goals, EXPECTED, designated)
        status = 'EXPECTED_REJECTION'
    else:
        creusot.require_no_fatal_diagnostics(log, ())
        creusot.require(result.returncode == 0, 'VecBounds proof failed: ' + str(output / 'run.log'))
        summary = creusot_report.validate_directory(root, goals, EXPECTED)
        status = 'PASS'
    print(json.dumps({'status': status, 'summary': summary, 'output': str(output)}), flush=True)
    return output


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('positive', 'boundary', 'frame', 'erasure', 'all'), nargs='?', default='positive')
    parser.add_argument('--translate-only', action='store_true')
    parser.add_argument('--frontend-only', action='store_true', help='type/erasure feasibility only; no producer or proof admission')
    args = parser.parse_args()
    try:
        creusot.require(not (args.translate_only or args.frontend_only) or args.action == 'positive', 'Translation requires positive')
        with (creusot.TEMP / '.vec-bounds.lock').open('w') as lease:
            fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
            for control in (None, 'boundary', 'frame', 'erasure') if args.action == 'all' else (None if args.action == 'positive' else args.action,):
                run(control, args.translate_only, args.frontend_only)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('VecBounds refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
