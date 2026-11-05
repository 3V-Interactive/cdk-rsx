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
import buddy_acquire
import buddy_clear_bridge
import buddy_numeric
import buddy_steps_bridge
import creusot
import creusot_report
import global_bins
import native_witness
import run_receipt
from provider_resource import complete_item

ROOT = creusot.ROOT
PROOF = ROOT / 'verification/proofs/allocator/creusot/buddy_owner.rs'
FIXTURE = ROOT / 'verification/proofs/allocator/shared/buddy_owner_source.rs'
NATIVE = ROOT / 'verification/proofs/allocator/native/buddy_owner.rs'
NAMES = ('owning_transition', 'owning_split_witness', 'owning_exhaust_witness')
EXPECTED = {**buddy_acquire.EXPECTED,
    **{'acquire/owned/' + name + '/proof.json': 'vc_' + name for name in NAMES},
    **{'acquire/owned/impl_AllocatorHeap/' + name + '/proof.json': 'vc_' + name for name in
       ('unlink_page_proof', 'rebin_page_proof', 'existing_acquire_proof')}}
LINK_IMPORT_SHA = '5c1515bdbedabc9345966a900819cc3a4599bd880aca97ff50cbec52db11c472'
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
    creusot.require(re.findall(r'#\[trusted\]', proof) == ['#[trusted]', '#[trusted]', '#[trusted]'], 'Unreviewed owned-acquire trust leaf')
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
        '    (header, payload)\n}')
    creusot.require(native_parts[native_parts.index('{'):] == native_body, 'Native parent raw projection changed')
    layout_body = complete_item(proof, 'fn page_parts_proof(')
    expected = ('{\n    let parent = image as *mut super::super::super::PageImage;\n'
        '    let header = parent.cast::<PageHeader>();\n'
        '    let payload = unsafe { core::ptr::addr_of_mut!((*parent).payload).cast::<MaybeUninit<u8>>() };\n'
        '    let (_, header_permission) = Perm::from_mut(&mut image.header);\n'
        '    let (_, payload_permission) = Perm::from_mut(&mut image.payload[..]);\n'
        '    (header, payload, ghost! { PageParts {\n'
        '        header: header_permission.into_inner(), payload: payload_permission.into_inner(),\n'
        '    } })\n}')
    creusot.require(layout_body[layout_body.index('{'):] == expected, 'Same-object permission constructor changed')
    for name, body in (('page_add', '{\n    unsafe { base.add(count) }\n}'),):
        item = complete_item(proof, 'unsafe fn ' + name + '(')
        creusot.require(item[item.index('{'):] == body, 'Raw offset primitive body changed')
    link = complete_item(proof, '    unsafe fn link_page_import(')
    start = proof.rfind('    #[trusted]', 0, proof.index('    unsafe fn link_page_import('))
    full = proof[start:proof.index(link) + len(link)]
    creusot.require(hashlib.sha256(full.encode()).hexdigest() == LINK_IMPORT_SHA, 'Unreviewed link import contract')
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
        new = old + '\n    #[ensures(result == None)]'
    elif control == 'wrong-complement':
        old = 'proof_assert!(free_complement.inner.val_unsized()@.len() == if order == 6usize { 16384 } else { 0 });'
        new = old + '\n    proof_assert!(free_complement.inner.val_unsized()@.len() == 1);'
    else:
        creusot.require(control == 'erasure', 'Unknown owning acquire control')
        old, new = ').live_spans += 1;', ').live_spans += 2;'
    creusot.require(proof.count(old) == 1, 'Owned acquire control anchor changed')
    return proof.replace(old, new)


def stage(output, control=None):
    source, proof, fixture = allocator.PRODUCT.read_text(), PROOF.read_text(), FIXTURE.read_text()
    audit(proof, fixture)
    buddy_acquire.stage(output, None)
    constants = []
    for name in ('CLASSES', 'SLAB_RESERVED'):
        found = re.findall(r'(?m)^const ' + name + r':[^;]+;', source)
        creusot.require(len(found) == 1, 'Slab context constant changed')
        constants.append('#[trusted]\n#[constant(eval)]\n' + found[0])
    slab = complete_item(source, '#[repr(C, align(16))]\nstruct Slab')
    heap = complete_item(source, 'pub struct AllocatorHeap<')
    creusot.require(heap.count('    partial:') == 1 and 'partial_heads' not in heap, 'Heap field alpha anchor changed')
    renamed = heap.replace('    partial:', '    partial_heads:')
    creusot.require(renamed.replace('    partial_heads:', '    partial:') == heap, 'Heap representation changed')
    methods = [existing_arm(source)]
    for name in ('rebin_page', 'link_page', 'unlink_page'):
        methods.append('    #[trusted]\n' + complete_item(source, '    unsafe fn ' + name + '('))
    fixture = fixture.replace('fn page_parts(', '#[trusted]\nfn page_parts(')
    main = output / 'src/lib.rs'
    main.write_text(main.read_text() + '\nuse core::ptr;\n' + '\n'.join(constants) + '\n' + slab + '\n' + renamed
        + '\ntype Heap=AllocatorHeap<2,1>;\nimpl Heap {\n' + '\n'.join(methods) + '\n}\n' + fixture)
    acquire = output / 'src/acquire.rs'
    acquire.write_text(acquire.read_text() + '\n#[path="buddy_owner.rs"] mod owned;\n')
    (output / 'src/buddy_owner.rs').write_text(mutate(proof, control))
    return {str(path.relative_to(output)): creusot.sha(path) for path in output.rglob('*') if path.is_file()}


def run(control=None, translate_only=False):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    paths = list(dict.fromkeys([PROOF, FIXTURE, NATIVE, allocator.PRODUCT, Path(__file__),
        Path(buddy_acquire.__file__), Path(allocator.__file__), Path(run_receipt.__file__),
        *allocator.PROOF.parent.glob('*.rs'), *buddy_numeric.INPUTS, *buddy_clear_bridge.INPUTS,
        *buddy_steps_bridge.INPUTS, *global_bins.producer_inputs(), Path(global_bins.__file__), Path(creusot.__file__), Path(creusot.__file__).with_suffix('.toml'),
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
        numeric, numeric_paths = buddy_numeric.qualify(output, paths)
        bitmap, bitmap_paths = buddy_clear_bridge.qualify(output, paths)
        footprint, footprint_paths = buddy_steps_bridge.qualify(output, paths, bitmap, bitmap_paths)
        tool = global_bins.kani.kani_install.capture(creusot.TEMP)
        bin_sources = global_bins.producer_inputs()
        bin_before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in bin_sources}
        bins = {suite: global_bins.kani.run(suite, 90) for suite in global_bins.NATIVE_SUITES}
        bins['buddy-live-count'] = global_bins.bin_live_count.run(False)
        bins['buddy-live-count-negative'] = global_bins.bin_live_count.run(True)
        checkout = run_receipt.checkout(ROOT)
    def qualified():
        verify(); inventory.verify()
        buddy_numeric.verify(numeric, output, numeric_paths)
        buddy_clear_bridge.verify(bitmap, output, bitmap_paths)
        buddy_steps_bridge.verify(footprint, output, footprint_paths)
        global_bins.verify_producers(bins, bin_before, bin_sources, tool, checkout['sdk'], checkout['factory'])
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
