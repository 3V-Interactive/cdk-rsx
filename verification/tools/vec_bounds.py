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
import native_callbacks
import native_witness
import provider_resource
import run_receipt
import checkpoint_seal
import composition_checkpoint

ROOT = creusot.ROOT
MEMORY = provider_resource.MEMORY
REGION = MEMORY.parent / 'memory/region.rs'
QUERY = ROOT / 'verification/proofs/provider/creusot/vec_bounds_query.rs'
WITNESS = QUERY.with_name('vec_bounds_witness.rs')
DIRECT = QUERY.with_name('direct_bytes_frontend.rs')
BINDING = QUERY.with_name('vec_bounds_binding.rs')
NATIVE = ROOT / 'verification/proofs/provider/native/direct_bytes.rs'
PREFIX = 'queries/vec_bounds_query/'
NEW = {PREFIX + 'config_query/proof.json': 'vc_config_query',
       PREFIX + 'installation_owner_frame/proof.json': 'vc_installation_owner_frame',
       PREFIX + 'rejecting_page/proof.json': 'vc_rejecting_page',
       PREFIX + 'single_store_page/proof.json': 'vc_single_store_page',
       PREFIX + 'admitted_client/proof.json': 'vc_admitted_client',
       'claim/vec_bounds_witness/owned_queries/proof.json': 'vc_owned_queries',
       'provider/vec_bounds_binding/expose/proof.json': 'vc_expose'}
NEW.update({PREFIX + 'impl_VecBounds/' + name + '/proof.json': 'vc_' + name
            for name in ('base_query', 'pages_query', 'pool_query', 'contains_query')})
NEW.update({PREFIX + 'impl_Pool_VecBounds/' + name + '/proof.json': 'vc_' + name
            for name in ('attach_query', 'word_query', 'committed_query', 'contains_query')})
SUPPORT = ('lifecycle/initialized_is_saved_valid', 'owner_region_frame', 'queries/query_geometry', 'queries/range_match_correspondence',
    'owner_step_geometry', 'bit_queries/chunk_matches', 'bit_queries/first_set_bit',
    'initialize/impl_Pool_B/initialize_proof', 'updates/impl_Pool_B/mark_proof',
    'claim/marked_valid', 'validation/impl_Pool_B/validate_proof',
    'impl_Pool_B/install_store_proof', 'recovery/impl_Pool_B/into_backing_proof',
    'provider/borrow_control', 'provider/impl_PhysicalState/control',
    'provider/impl_PhysicalState/control_mut')
EXPECTED = dict(NEW)
PROVE_PATHS = ('queries/vec_bounds_query', 'claim/vec_bounds_witness', 'provider/vec_bounds_binding')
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
    creusot.require(re.findall(r'#\[(?:[a-z_:]+::)?trusted\][\s\S]*?\bfn ([a-z_]+)', query) == ['read_query'],
                    'The only trusted query function must be read_query')
    ceil = '''extern_spec! {
    impl usize {
        #[requires(rhs > 0usize)]
        #[ensures(result@ == (self@ + rhs@ - 1) / rhs@)]
        const fn div_ceil(self, rhs: usize) -> usize;
    }
}'''
    creusot.require(query.count('extern_spec!') == 1
        and provider_resource.complete_item(query, 'extern_spec!') == ceil,
        'Unexpected standard arithmetic contract')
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


def audit_witness(witness):
    creusot.require(not re.search(r'#\[[^\]\n]*\b(?:requires|trusted|ignore|external_body)\b', witness)
        and 'Ghost::conjure' not in witness and not re.search(r'\b(?:assume|admit)\s*!?\(', witness),
        'Owning witness must be unconditional and checked')
    creusot.require('let pages = image.len() / PAGE_BYTES;' in witness
        and 'Perm::from_mut(&mut image[..])' in witness, 'Page bounds must come from the real owner')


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
    audit_witness(witness)
    if control == 'erasure':
        old = 'if bytes.end <= page_pool::ROOT_BYTES {\n            return true;'
        creusot.require(query.count(old) == 1, 'Erasure control changed')
        query = query.replace(old, old.replace('return true;', 'return false;'))
    elif control == 'derive':
        old = 'bounds.contains_query(bytes, metadata)'
        creusot.require(query.count(old) == 1, 'Clone control changed')
        query = query.replace(old, 'bounds.clone().contains_query(bytes, metadata)')
    elif control == 'boundary':
        old = 'assert!(view.contains_query(0..ROOT_BYTES, metadata));'
        creusot.require(witness.count(old) == 1, 'Boundary control changed')
        witness = witness.replace(old, old.replace('assert!(view', 'assert!(!view'))
    elif control == 'origin':
        old = 'let view = VecBounds { pointer: base as *mut u8, pages };'
        creusot.require(witness.count(old) == 1, 'Origin control changed')
        witness = witness.replace(old, 'let view = VecBounds { pointer: payload_start, pages };')
    elif control == 'frame':
        old = 'assert!(image[0] == 0xa5u8);'
        creusot.require(witness.count(old) == 1, 'Frame control changed')
        witness = witness.replace(old, 'assert!(image[0] == 0x5au8);')
    (output / 'src/vec_bounds_query.rs').write_text(query)
    (output / 'src/vec_bounds_witness.rs').write_text(witness)
    binding = BINDING.read_text()
    creusot.require(not re.search(r'#\[[^\]\n]*\b(?:trusted|ignore|external_body)\b', binding)
        and 'Ghost::conjure' not in binding and not re.search(r'\b(?:assume|admit)\s*!?\(', binding),
        'Image admission must be checked, without permission fabrication')
    (output / 'src/vec_bounds_binding.rs').write_text(binding)
    for name, module in (('queries.rs', 'vec_bounds_query'), ('claim.rs', 'vec_bounds_witness'),
                         ('provider.rs', 'vec_bounds_binding')):
        path = output / 'src' / name
        path.write_text(path.read_text() + '\n#[path="' + module + '.rs"] pub(in crate::page_pool) mod ' + module + ';\n')
    return {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def byte_frontend_stage(output):
    stage(output)
    source = MEMORY.read_text()
    item = provider_resource.complete_item
    trait = item(source, 'pub unsafe trait Memory')
    implementation = item(source, 'unsafe impl Memory for VecMemory')
    names = ('with_retained_bytes', 'with_retained_bytes_mut')
    narrowed_trait = 'pub unsafe trait Memory {\n' + '\n'.join(
        item(trait, 'fn ' + n + '<T>') for n in names) + '\n}'
    narrowed_impl = 'unsafe impl Memory for VecMemory {\n' + '\n'.join(
        item(implementation, 'fn ' + n + '<T>') for n in names) + '\n}'
    helpers = 'impl VecMemory {\n' + item(source, 'fn bounds(&self)') + '\n' + item(
        source, 'fn check_range(&self,') + '\n}'
    target = output / 'src/page_pool.rs'
    target.write_text(target.read_text() + '\n#[path="direct_bytes_native.rs"] mod direct_bytes_native;\n')
    (output / 'src/direct_bytes_native.rs').write_text('use crate::page_pool;\n'
        'use super::{VecBounds, RetainedBounds};\n#[path="byte_error.rs"] mod byte_error;\n'
        'use byte_error::{MemoryError as Error, MemoryResult as Result};\n'
        + item(source, 'pub struct VecMemory') + '\n' + annotate(narrowed_trait) + '\n'
        + annotate(narrowed_impl) + '\n' + annotate(helpers)
        + '\n#[path="direct_bytes_frontend.rs"] mod direct_bytes_frontend;\n')
    error = (MEMORY.parent / 'memory/error.rs').read_text()
    old = '#[derive(Debug, Clone, PartialEq, Eq)]'
    creusot.require(error.count(old) == 1, 'MemoryError derive changed')
    (output / 'src/byte_error.rs').write_text(error.replace(old,
        '#[derive(Debug, Clone, PartialEq, Eq, creusot_std::prelude::DeepModel)]'))
    (output / 'src/direct_bytes_frontend.rs').write_bytes(DIRECT.read_bytes())


def complement(frontend):
    """Explicit frontend/native complement, never a formal producer ticket."""
    run_receipt.checkout(ROOT)
    before_paths = tuple(dict.fromkeys([QUERY, WITNESS, BINDING, DIRECT, NATIVE, Path(__file__),
        Path(native_callbacks.__file__), *native_callbacks.sources(),
        *native_witness.INPUTS, *creusot.proof_inputs()]))
    before = native_witness.snapshot(before_paths)
    label = 'byte-frontend' if frontend else 'byte-native'
    output = creusot.TEMP / ('vec-bounds-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    if frontend:
        identity = creusot.validate_binaries()
        byte_frontend_stage(output)
        command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--erasure-check=error',
                   '--only=coma', '-j', '4', '--', '--locked', '--offline']
        env = creusot.environment(output)
    else:
        identity = native_witness.compiler_identity()
        native_callbacks.stage(output)
        (output / 'main.rs').write_bytes(NATIVE.read_bytes())
        command = [identity['path'], '--edition=2024', '--target', equality_bridge.TARGET,
                   '-Cpanic=unwind', output / 'main.rs', '-o', output / 'witness']
        env = native_witness.environment(Path(identity['path']))
    staged = {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged,
        'tool': identity, 'scope': label + '; explicitly not a formal physical callback theorem'})
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=output, env=env,
                                stdout=log, stderr=subprocess.STDOUT, timeout=120)
    receipt.verify()
    creusot.require(before == native_witness.snapshot(before_paths), 'Complement source changed')
    creusot.require(identity == (creusot.validate_binaries() if frontend
                    else native_witness.compiler_identity()), 'Complement tool changed')
    creusot.require(result.returncode == 0, 'Complement failed: ' + str(output / 'run.log'))
    if frontend:
        creusot.require_no_fatal_diagnostics((output / 'run.log').read_text(), ())
        print('UNQUALIFIED_DIRECT_BYTES_FRONTEND_ONLY', output)
    else:
        artifact = native_witness.executable_hash(output / 'witness')
        with (output / 'native.log').open('w') as log:
            result = subprocess.run([str(output / 'witness')], cwd=output, env=env,
                stdout=log, stderr=subprocess.STDOUT, timeout=30)
        creusot.require(result.returncode == 0 and (output / 'native.log').read_text()
                        == 'actual_direct_byte_callbacks_ok\n', 'Native byte callback context failed')
        receipt.verify()
        creusot.require(before == native_witness.snapshot(before_paths), 'Native source changed')
        creusot.require(native_witness.compiler_identity() == identity, 'Native compiler changed')
        native_witness.executable_hash(output / 'witness', artifact)
        print('PASS_FINITE_NATIVE_COMPLEMENT', output)
    return output


def run(control=None, translate=False, frontend=False, upstream=None, upstream_sha256=None):
    run_receipt.checkout(ROOT)
    proves = not translate and not frontend and control not in ('erasure', 'derive')
    creusot.require(bool(upstream) == bool(upstream_sha256), 'Both upstream map pins are required')
    creusot.require(not proves or upstream is not None, 'Local query proof requires the exact core/claim upstream map')
    upstream_record = None if upstream is None else {'path': str(Path(upstream).resolve()), 'sha256': upstream_sha256}
    if proves:
        composition_checkpoint.upstream(upstream_record['path'], upstream_sha256)
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    inputs = tuple(dict.fromkeys([QUERY, WITNESS, BINDING, MEMORY, REGION, Path(__file__),
        Path(provider_resource.__file__), Path(composition_checkpoint.__file__),
        *creusot.proof_inputs(), *equality_bridge.input_paths()]))
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in inputs}
    output = creusot.TEMP / ('vec-bounds-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                            + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    bridge, bridge_paths = (None, ()) if frontend else equality_bridge.qualify(output, creusot.TOOL / 'bin/rustc', inputs)
    staged = stage(output, control)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'binaries': binaries,
        'scope': SCOPE, 'control': control, 'reused_support': SUPPORT, 'upstream': upstream_record,
        'local_reports': sorted(EXPECTED), 'frontend_only': frontend})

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
    try:
        inventory = creusot_report.goal_inventory(root, all_expected, creusot.TOOL / 'bin/why3',
            load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
            cwd=output, env=env, output_dir=output / 'goal-inventory', translation_root=root.parent.parent,
            original_source_goals=ORIGINAL)
    except RuntimeError as error:
        if control != 'derive':
            raise
        expected = ('Unchecked original-derived helper in checked Coma at '
            + str(root / 'queries/vec_bounds_query/admitted_client.coma') + ": ['clone_VecBounds']")
        creusot.require(str(error) == expected, 'Clone control failed for an unrelated reason: ' + str(error))
        verify()
        print('EXPECTED_UNPROVED_VECBOUNDS_CLONE_REJECTION', output)
        return output
    creusot.require(control != 'derive', 'Unproved VecBounds Clone reached the checked inventory')
    verify()
    print('UNPROVED_ORIGINAL_SOURCE:', json.dumps({'files': len(inventory.original_source_goals),
        'goals': sum(map(len, inventory.original_source_goals.values()))}), flush=True)
    if translate:
        print('TRANSLATED_ONLY', len(inventory.goals), output)
        return output
    creusot.require(sum(len(inventory.goals[name]) for name in EXPECTED) == 86,
                    'Local query obligation scope differs from the reviewed 15-report scope')
    parents, upstream_bindings = composition_checkpoint.query_upstream(output / 'goal-inventory',
        upstream_record['path'], upstream_sha256)
    verify(); inventory.verify()
    command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--only=prove', '-j', '8',
               *['page_pool/proof/' + p for p in PROVE_PATHS], '--', '--locked', '--offline']
    with (output / 'run.log').open('a') as log:
        result = subprocess.run(list(map(str, command)), cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify()
    inventory.verify()
    after_parents, after_bindings = composition_checkpoint.query_upstream(output / 'goal-inventory',
        upstream_record['path'], upstream_sha256)
    creusot.require(parents == after_parents and upstream_bindings == after_bindings,
                    'Qualified upstream/query context changed during local SMT')
    log = (output / 'run.log').read_text()
    goals = {name: inventory.goals[name] for name in EXPECTED}
    if control:
        designated = 'claim/vec_bounds_witness/owned_queries/proof.json'
        creusot.require_logical_rejection(log, result.returncode, EXPECTED[designated])
        summary = creusot_report.validate_negative_directory(root, goals, EXPECTED, designated)
        status = 'EXPECTED_REJECTION'
    else:
        creusot.require_no_fatal_diagnostics(log, ())
        creusot.require(result.returncode == 0, 'VecBounds proof failed: ' + str(output / 'run.log'))
        summary = creusot_report.validate_directory(root, goals, EXPECTED)
        digest = checkpoint_seal.capture(output, kind='ordinary-positive',
            qualification={'role': 'query', 'scope': 'query-local-15-with-checked-core', 'summary': summary,
                           'upstream': upstream_record},
            external={**inventory.hashes, **checkpoint_seal.bridge_artifacts(bridge), **upstream_bindings})
        print('CHECKPOINT_SEAL_SHA256 ' + digest, flush=True)
        status = 'PASS'
    print(json.dumps({'status': status, 'summary': summary, 'output': str(output)}), flush=True)
    return output


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('positive', 'origin', 'boundary', 'frame', 'erasure', 'derive', 'byte-frontend', 'native', 'validator', 'all'), nargs='?', default='positive')
    parser.add_argument('--translate-only', action='store_true')
    parser.add_argument('--frontend-only', action='store_true', help='type/erasure feasibility only; no producer or proof admission')
    parser.add_argument('--upstream', type=Path, help='owner-pinned exact core/claim proof map')
    parser.add_argument('--upstream-sha256')
    args = parser.parse_args()
    try:
        with creusot.cache_lease():
            creusot.require(not (args.translate_only or args.frontend_only) or args.action == 'positive', 'Translation requires positive')
            with (creusot.TEMP / '.vec-bounds.lock').open('w') as lease:
                fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
                if args.action == 'validator':
                    scope = 'vec-bounds-validator'
                    creusot.require(scope not in creusot.PROOF_SCOPES, 'Duplicate local validator scope')
                    creusot.PROOF_SCOPES[scope] = ('validation/impl_Pool_B/validate_proof/',)
                    creusot.run(False, scope=scope, extra_inputs=(Path(__file__),))
                    sys.exit(0)
                if args.action in ('byte-frontend', 'native'):
                    complement(args.action == 'byte-frontend')
                    sys.exit(0)
                for control in (None, 'origin', 'boundary', 'frame', 'erasure', 'derive') if args.action == 'all' else (None if args.action == 'positive' else args.action,):
                    run(control, args.translate_only, args.frontend_only, args.upstream, args.upstream_sha256)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('VecBounds refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
