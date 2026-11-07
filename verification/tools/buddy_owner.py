#!/usr/bin/env python3
"""Check one owning existing-bin acquisition under explicit native layout leaves."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import hashlib
import re
import subprocess
import sys
import uuid

import allocator_refinement as allocator
import buddy_clear_bridge
import buddy_numeric
import creusot
import creusot_report
import global_bins
import native_witness
import run_receipt
import trusted_items
from provider_resource import complete_item

ROOT = creusot.ROOT
PROOF = ROOT / 'verification/proofs/allocator/creusot/buddy_owner.rs'
FIXTURE = ROOT / 'verification/proofs/allocator/shared/buddy_owner_source.rs'
NATIVE = ROOT / 'verification/proofs/allocator/native/buddy_owner.rs'
NAMES = ('owning_transition', 'owning_split_witness', 'owning_exhaust_witness')
BASE_HELPERS = ('tree_start', 'block_bytes', 'tree_index', 'order_word_mask',
                'order_bit_mask', 'set_free', 'largest_order')
BASE_CLIENTS = ('set_free_resource_client', 'clear_free_resource_client')
NUMERIC_SUITES = ('buddy-ceil64', 'buddy-ceil64-negative')
EXPECTED = {name + '_proof/proof.json': 'vc_' + name + '_proof' for name in BASE_HELPERS}
EXPECTED.update({name + '/proof.json': 'vc_' + name for name in BASE_CLIENTS})
EXPECTED.update({
    **{'acquire/owned/' + name + '/proof.json': 'vc_' + name for name in NAMES},
    **{'acquire/owned/impl_AllocatorHeap/' + name + '/proof.json': 'vc_' + name for name in
       ('unlink_page_proof', 'rebin_page_proof', 'existing_acquire_proof')}})
TRUST_PINS = {
    'page_parts_proof': '5c6fc843d19aca6ada6d482292473555cde0a7ead3b1b6a880d21921bce536b7',
    'page_add': '3cca26b01ff5a96e36940afc4f0a67a2a8b5c46a110eede36c9b09c076d4589f',
    'link_page_import': '5af84e2c0cc73468999b6710f6019d9086a39185fd3f02dbb335ceb78b618c82',
}
CONTROLS = ('wrong-origin', 'wrong-complement', 'erasure')
SCOPE = ('Native64 singleton existing-bin source-selected acquisition; ordinary Heap; orders6/7; '
         'one actual page object supplies header and MaybeUninit payload permissions; '
         'explicit native field-layout and raw-offset TCB; no fresh PageSource, general bins or final return')


def existing_arm(source):
    item = complete_item(source, '    unsafe fn acquire_span(')
    prefix = item[item.index('        let mut previous_bin = order;'):item.index('        let page = if previous_bin == ORDERS {')]
    existing = '        } else {\n            self.pages[band][previous_bin]\n        };\n'
    creusot.require(item.count(existing) == 1, 'Existing-bin arm changed')
    rest = item[item.index(existing) + len(existing):item.rindex('    }')]
    creusot.require(rest.startswith('        unsafe {\n') and rest.endswith('        }\n'), 'Acquire suffix boundary changed')
    # One explicit path-specialization cut: the checked loop proves bin<8.
    # The selected else expression is retained; no fresh-provider theorem.
    return ('    #[trusted]\n    unsafe fn existing_acquire(&mut self, order: usize, band: usize, '
            'page_key: *mut PageHeader) -> Option<*mut u8> {\n' + prefix
            + '        let page = self.pages[band][previous_bin];\n' + rest + '    }\n')


def audit(proof, fixture):
    creusot.require(trusted_items.trusted_functions(proof) == list(TRUST_PINS), 'Unreviewed owned-acquire trust leaf')
    creusot.require('Ghost::conjure' not in proof and not re.search(r'\b(?:assume|admit)\s*!?\(', proof), 'Owned acquire manufactured a premise')
    creusot.require(re.findall(r'#\[erasure\(([^\n]+)\)\]', proof) == [
        '<*mut u8>::add',
        'super::super::super::Heap::unlink_page', 'super::super::super::Heap::link_page',
        'super::super::super::Heap::rebin_page', 'super::super::super::Heap::existing_acquire'],
        'Owned acquire erasure set changed')
    for text in ('#[repr(C, align(65536))]', 'assert!(core::mem::size_of::<PageHeader>() == 88);',
                 'assert!(core::mem::offset_of!(PageImage, header) == 0);',
                 'assert!(core::mem::offset_of!(PageImage, payload) == 512);',
                 'assert!(core::mem::size_of::<PageImage>() == PAGE);',
                 'assert!(core::mem::align_of::<PageImage>() == PAGE);'):
        creusot.require(fixture.count(text) == 1, 'Owned page native representation guard changed')
    native_parts = complete_item(fixture, 'fn page_parts(')
    native_body = ('{\n    let parent = image as *mut PageImage;\n'
        '    let header = parent.cast::<PageHeader>();\n'
        '    let payload = unsafe { core::ptr::addr_of_mut!((*parent).payload).cast::<MaybeUninit<u8>>() };\n'
        '    // Runtime erasures of the two permission-field loans in page_parts_proof.\n'
        '    // They originate from parent raw, never by reborrowing image afterward.\n'
        '    let _header_loan = unsafe { &mut *header } as *mut PageHeader;\n'
        '    let _payload_loan = unsafe { &mut (&mut (*parent).payload)[..] } as *mut [MaybeUninit<u8>];\n'
        '    (header, payload)\n}')
    creusot.require(native_parts[native_parts.index('{'):] == native_body, 'Native parent raw projection changed')
    layout_body = complete_item(proof, 'fn page_parts_proof(')
    expected = ('{\n    let parent = image as *mut super::super::super::PageImage;\n'
        '    let header = parent.cast::<PageHeader>();\n'
        '    let payload = unsafe { core::ptr::addr_of_mut!((*parent).payload).cast::<MaybeUninit<u8>>() };\n'
        '    let (_, header_permission) = Perm::from_mut(unsafe { &mut *header });\n'
        '    let (_, payload_permission) = Perm::from_mut(unsafe { &mut (&mut (*parent).payload)[..] });\n'
        '    (header, payload, ghost! { PageParts {\n'
        '        header: header_permission.into_inner(), payload: payload_permission.into_inner(),\n'
        '    } })\n}')
    creusot.require(layout_body[layout_body.index('{'):] == expected, 'Same-object permission constructor changed')
    for name, body in (('page_add', '{\n    unsafe { base.add(count) }\n}'),):
        item = complete_item(proof, 'unsafe fn ' + name + '(')
        creusot.require(item[item.index('{'):] == body, 'Raw offset primitive body changed')
    link = complete_item(proof, '    unsafe fn link_page_import(')
    for name, digest in TRUST_PINS.items():
        full = trusted_items.decorated_function(proof, name)
        creusot.require(hashlib.sha256(full.encode()).hexdigest() == digest,
            'Unreviewed link import contract' if name == 'link_page_import'
            else 'Unreviewed owned-acquire complete contract/body: ' + name)
    product = complete_item(allocator.PRODUCT.read_text(), '    unsafe fn link_page(')
    creusot.require(link[link.index('{'):] == product[product.index('{'):], 'Link import source body changed')
    global_bins.audit(global_bins.PROOF.read_text())
    ordinary = re.sub(r'#\[erasure\([^\n]+\)\]', '', proof)
    creusot.require(not re.search(r'\b(?:existing_acquire|rebin_page|link_page|unlink_page|set_free|clear_free|tree_start|block_bytes|order_word_mask|order_bit_mask)\s*\(', ordinary),
                    'Checked owning code calls an unchecked source target')


def mutate(proof, control):
    if control is None: return proof
    if control == 'wrong-origin':
        old = '#[ensures(match result { Some(pointer) => pointer as *const u8 == (page_key as *const u8).offset_logic(32768), None => false })]'
        new = old + '\n    #[ensures(match result { Some(pointer) => pointer as *const u8 == (page_key as *const u8).offset_logic(32769), None => false })]'
    elif control == 'wrong-complement':
        old = 'proof_assert!(free_complement.inner.val_unsized()@.len() == if order == 6usize { 16384 } else { 0 });'
        new = old + '\n    proof_assert!(free_complement.inner.val_unsized()@.len() == 1);'
    else:
        creusot.require(control == 'erasure', 'Unknown owning acquire control')
        old, new = ').live_spans += 1;', ').live_spans += 2;'
    creusot.require(proof.count(old) == 1, 'Owned acquire control anchor changed')
    return proof.replace(old, new)


def decorated_item(source, name):
    """Retain one complete authored item and every contiguous source attribute."""
    marker = ('unsafe fn ' if name == 'set_free_proof' else 'fn ') + name + '('
    item = complete_item(source, marker)
    index = source.index(item)
    tokens = allocator.kani_obligations.tokens(source)
    ends, cursor = {}, 0
    while cursor < len(tokens) and tokens[cursor].offset < index:
        if tokens[cursor].text == '#' and tokens[cursor + 1].text == '[':
            end = allocator.kani_obligations.closing(tokens, cursor + 1) + 1
            ends[end] = cursor
            cursor = end
        else:
            cursor += 1
    first = cursor
    while first in ends:
        first = ends[first]
    creusot.require(first < cursor, 'Checked helper attributes changed: ' + name)
    return source[tokens[first].offset:index] + item


def stage(output, control=None):
    source, proof, fixture = allocator.PRODUCT.read_text(), PROOF.read_text(), FIXTURE.read_text()
    audit(proof, fixture)
    base = allocator.PROOF.read_text()
    allocator.audit_checked_source(base)
    checked = ('use super::*;\nuse creusot_std::ghost::Perm;\n'
        '#[path="numeric.rs"] mod numeric;\n#[path="clear.rs"] mod clear;\n'
        + '\n\n'.join(decorated_item(base, name) for name in
            ('start', 'width', 'packed_bit', *(n + '_proof' for n in BASE_HELPERS), *BASE_CLIENTS))
        + '\n#[path="acquire.rs"] mod acquire;\n')
    constants = []
    for name in ('PAGE', 'MIN_BLOCK', 'ORDERS', 'CELLS', 'TREE_BITS', 'TREE_WORDS', 'CLASSES', 'SLAB_RESERVED'):
        found = re.findall(r'(?m)^(?:pub )?const ' + name + r':[^;]+;', source)
        creusot.require(len(found) == 1, 'Allocator context constant changed: ' + name)
        constants.append('#[trusted]\n#[constant(eval)]\n' + found[0])
    targets = []
    for name in BASE_HELPERS:
        marker = ('unsafe fn ' if name == 'set_free' else 'fn ' if name == 'largest_order' else 'const fn ') + name + '('
        targets.append('#[trusted]\n' + complete_item(source, marker))
    targets.append('#[trusted]\n' + complete_item(source, 'unsafe fn clear_free('))
    slab = complete_item(source, '#[repr(C, align(16))]\nstruct Slab')
    heap = complete_item(source, 'pub struct AllocatorHeap<')
    creusot.require(heap.count('    partial:') == 1 and 'partial_heads' not in heap, 'Heap field alpha anchor changed')
    renamed = heap.replace('    partial:', '    partial_heads:')
    creusot.require(renamed.replace('    partial_heads:', '    partial:') == heap, 'Heap representation changed')
    methods = [existing_arm(source)]
    for name in ('rebin_page', 'link_page', 'unlink_page'):
        methods.append('    #[trusted]\n' + complete_item(source, '    unsafe fn ' + name + '('))
    # The native projection helper has no checked caller in this crate. Its
    # original complete body stays source-audited and is compiled by native().
    fixture = fixture.replace(complete_item(fixture, 'fn page_parts('), '')
    (output / 'src').mkdir()
    (output / 'src/lib.rs').write_text('#![allow(dead_code)]\n#![recursion_limit="256"]\n'
        '#[cfg(not(all(target_pointer_width="64", target_endian="little")))]\n'
        'compile_error!("allocator ownership is native64 little-endian");\n'
        'use creusot_std::prelude::*;\nuse core::ptr;\n' + '\n'.join(constants)
        + '\n#[repr(C)]\n' + complete_item(source, 'struct PageHeader {')
        + '\n' + '\n'.join(targets) + '\n' + slab + '\n' + renamed
        + '\ntype Heap=AllocatorHeap<2,1>;\nimpl Heap {\n' + '\n'.join(methods) + '\n}\n'
        + fixture + '\n#[path="buddy.rs"] mod proof;\n')
    (output / 'src/buddy.rs').write_text(checked)
    numeric = buddy_numeric.SPEC.read_text()
    # Only denominator64 is called here; minimum and footprint/iteration
    # declarations and clients remain in their independent workstreams.
    (output / 'src/numeric.rs').write_text('use creusot_std::prelude::*;\n'
        + complete_item(numeric, 'extern_spec! {') + '\n')
    (output / 'src/clear.rs').write_bytes(buddy_clear_bridge.IMPORT.read_bytes())
    (output / 'src/acquire.rs').write_text('use super::*;\n#[path="buddy_owner.rs"] mod owned;\n')
    (output / 'src/buddy_owner.rs').write_text(mutate(proof, control))
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF_DIR / name).read_bytes())
    return {str(path.relative_to(output)): creusot.sha(path) for path in output.rglob('*') if path.is_file()}


def run(control=None, translate_only=False):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    paths = list(dict.fromkeys([PROOF, FIXTURE, NATIVE, allocator.PRODUCT, Path(__file__),
        Path(allocator.__file__), allocator.PROOF, Path(run_receipt.__file__), Path(trusted_items.__file__),
        *buddy_numeric.INPUTS, *buddy_clear_bridge.INPUTS, *global_bins.producer_inputs(), Path(global_bins.__file__), Path(creusot.__file__), Path(creusot.__file__).with_suffix('.toml'),
        Path(creusot_report.__file__), ROOT / 'verification/tools/provider_resource.py',
        ROOT / 'verification/tools/buddy_fragments.py', ROOT / 'verification/tools/bin_live_count.py',
        ROOT / 'verification/tools/kani_obligations.py', ROOT / 'verification/tools/creusot_frontend.py',
        *creusot.FRONTEND_PATCHES,
        *[creusot.PROOF_DIR / n for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]))
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}
    output = creusot.TEMP / ('buddy-owner-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                             + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged = stage(output, control)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged,
        'binaries': binaries, 'control': control, 'scope': SCOPE})
    def verify():
        receipt.verify(); creusot.validate_source()
        creusot.require(before == {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}, 'Owning acquire source changed')
        creusot.require(binaries == creusot.validate_binaries(), 'Owning acquire tool changed')
    env = creusot.environment(output)
    print('Owned acquisition:', output, flush=True)
    with (output / 'run.log').open('w') as log:
        translated = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error',
            'proof', '--only=coma', '-j', '4', '--', '--locked', '--offline'], cwd=output, env=env,
            stdout=log, stderr=subprocess.STDOUT)
    verify()
    log = (output / 'run.log').read_text()
    if control == 'erasure':
        creusot.require_erasure_rejection(log, translated.returncode, 'proof::acquire::owned::<impl AllocatorHeap<2, 1>>::existing_acquire_proof')
        print('EXPECTED_ERASURE_REJECTION', output, flush=True); return
    creusot.require_no_fatal_diagnostics(log, ())
    creusot.require(translated.returncode == 0, 'Owning acquisition translation failed: ' + str(output / 'run.log'))
    reports = output / 'verif/page_pool_creusot_rlib/proof'
    inventory = creusot_report.goal_inventory(reports, EXPECTED, creusot.TOOL / 'bin/why3',
        translation_root=reports.parent, load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
        config=creusot.TOOL / 'creusot_why3.conf', cwd=output, env=env, output_dir=output / 'goal-inventory')
    verify()
    if translate_only:
        print('TRANSLATION_ONLY', output, flush=True); return
    with (creusot.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        numeric, numeric_paths = buddy_numeric.qualify(output, paths, suites=NUMERIC_SUITES)
        bitmap, bitmap_paths = buddy_clear_bridge.qualify(output, paths)
        tool = global_bins.kani.kani_install.capture(creusot.TEMP)
        bin_sources = global_bins.producer_inputs()
        bin_before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in bin_sources}
        bins = {suite: global_bins.kani.run(suite, 90) for suite in global_bins.NATIVE_SUITES}
        checkout = run_receipt.checkout(ROOT)
    def qualified():
        verify(); inventory.verify()
        buddy_numeric.verify(numeric, output, numeric_paths, suites=NUMERIC_SUITES)
        buddy_clear_bridge.verify(bitmap, output, bitmap_paths)
        global_bins.verify_bins(bins, bin_before, bin_sources, tool, checkout['sdk'], checkout['factory'])
    qualified()
    with (output / 'run.log').open('a') as log:
        result = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove', '-j', '4',
            'proof', '--', '--locked', '--offline'], cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    qualified(); log = (output / 'run.log').read_text()
    if control:
        main = 'owning_transition' if control == 'wrong-complement' else 'existing_acquire_proof'
        designated = 'acquire/owned/' + ('impl_AllocatorHeap/' if main == 'existing_acquire_proof' else '') + main + '/proof.json'
        creusot.require_logical_rejection(log, result.returncode, 'vc_' + main)
        summary = creusot_report.validate_negative_directory(reports, inventory, EXPECTED, designated)
        print('EXPECTED_' + control.upper().replace('-', '_') + '_REJECTION', summary, output, flush=True)
    else:
        creusot.require_no_fatal_diagnostics(log, ())
        creusot.require(result.returncode == 0, 'Owning acquisition proof failed: ' + str(output / 'run.log'))
        print('PASS', creusot_report.validate_directory(reports, inventory, expected=EXPECTED), output, flush=True)


def native():
    checkout = run_receipt.checkout(ROOT)
    output = creusot.TEMP / ('buddy-owner-native-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    transient = output / 'transient.rs'
    transient.write_bytes(allocator.PRODUCT.read_bytes() + ('\npub mod owner_native { include!(' + json.dumps(str(NATIVE)) + '); }\n').encode())
    main = output / 'native_main.rs'
    main.write_text('extern crate core;\n#[path=' + json.dumps(str(allocator.PRODUCT.with_name('allocation.rs'))) + '] mod allocation;\n#[path=' + json.dumps(str(transient)) + '] mod transient;\nfn main(){transient::owner_native::native_all();}\n')
    paths = tuple(dict.fromkeys([NATIVE, FIXTURE, allocator.PRODUCT, allocator.PRODUCT.with_name('allocation.rs'), Path(__file__), *native_witness.INPUTS, main, transient]))
    before = native_witness.snapshot(paths)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': {p.name: creusot.sha(p) for p in (main, transient)}, 'scope': SCOPE})
    witnesses = ((main, 'BUDDY_OWNER_NATIVE_OK'),)
    ticket = native_witness.qualify(output / 'native', witnesses, paths, before)
    receipt.verify()
    native_witness.verify(ticket, witnesses, paths, before)
    creusot.require(checkout == run_receipt.checkout(ROOT), 'Owning native checkout changed')
    print('NATIVE_PASS', output, flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('positive', *CONTROLS, 'native', 'all'), nargs='?', default='positive')
    parser.add_argument('--translate-only', action='store_true')
    args = parser.parse_args()
    try:
        with creusot.cache_lease():
            creusot.require(not args.translate_only or args.action == 'positive', 'Translation-only requires positive')
            with (creusot.TEMP / '.buddy-owner.lock').open('w') as lock:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                if args.action == 'native':
                    native()
                else:
                    for control in (None, *CONTROLS) if args.action == 'all' else (None if args.action == 'positive' else args.action,):
                        run(control, args.translate_only)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Owned acquisition refused:', error, file=sys.stderr); sys.exit(1)
