#!/usr/bin/env python3
"""Qualify full fixed-direct Heap entries; no general slab/provider theorem."""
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
import native_witness
import provider_resource
import run_receipt

ROOT = creusot.ROOT
PROOF = ROOT / 'verification/proofs/allocator/creusot/resize_entry.rs'
SDK = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs'
ALLOCATION = SDK.with_name('allocation.rs')
FIXTURE = ROOT / 'verification/proofs/allocator/shared/resize_entry_source.rs'
NATIVE = ROOT / 'verification/proofs/allocator/native/resize_entry.rs'
EXPECTED = {name + '/proof.json': 'vc_' + name for name in (
    'run_geometry_proof', 'small_class_proof', 'guard_selection_proof',
    'owning_images', 'ordinary_owning_images', 'hinted_owning_images', 'page_alignment')}
EXPECTED.update({
    **{'impl_ResizeSource/' + name + '_proof/proof.json': 'vc_' + name + '_proof'
       for name in ('allocate_pages', 'release_pages')},
    **{'impl_AllocatorHeap/' + name + '_proof/proof.json': 'vc_' + name + '_proof'
       for name in ('allocate', 'release', 'resize')},
})
RESIZE_REPORT = 'impl_AllocatorHeap/resize_proof/proof.json'
# These two original impl-generated trait invariants are classified, not proved.
# Checked clients call the checked inherent shadows, never these trait targets.
ORIGINAL_GOALS = {'impl_PageSource_for_ResizeSource/' + name + '__refines.coma': ('refines',)
                  for name in ('allocate_pages', 'release_pages')}
CONTROLS = ('wrong-prefix', 'wrong-retirement', 'erasure')
SCOPE = ('Native64 ordinary<2,1> and hinted<3,2> Heap; fixed Layout(37,65536) to Layout(65537,65536); '
         'checked full classifier/early-guard facts and selected-direct arms/resize suffix with explicit owned-run/provider premises; '
         'MaybeUninit byte-state capabilities; NOT full entry/dispatch/slab/provider/zero-growth theorem')


def audit(source, proof):
    creusot.require(re.findall(r'#\[trusted\]\s*fn (\w+)', proof) == ['layout_size', 'layout_align'],
                    'Unexpected trusted model')
    creusot.require(proof.count('#[trusted]') == 4 and 'Ghost::conjure' not in proof
                    and not re.search(r'\b(?:assume|admit)\s*!?\(', proof), 'Unexpected assumption')
    original = provider_resource.complete_item(source, 'fn run_geometry(')
    creusot.require(creusot.function_body(original, 'run_geometry')
                    == creusot.function_body(proof, 'run_geometry_proof'), 'Geometry source mismatch')
    for name, body in (
        ('copy_bytes', '{\n    unsafe { core::ptr::copy_nonoverlapping(source, destination, count) }\n}'),
        ('overwrite_returned', '{\n    unsafe { core::ptr::write_bytes(pointer, value, count) }\n}'),
    ):
        creusot.require(creusot.function_body(proof, name) == body, 'Raw primitive body changed: ' + name)
    # Pin source-level path selection. This audit is not a proof of full-method
    # correspondence: the checked entry explicitly starts at these direct arms.
    classify = provider_resource.complete_item(source, 'fn small_class(')
    creusot.require(classify.startswith('fn small_class(layout: Layout) -> Option<usize> {\n'
        '    let size = layout.size().max(1);\n'
        '    if size > SMALL_MAX || layout.align() > 32 {\n        return None;\n    }'),
        'Direct-path class guard changed')
    creusot.require('pub type Heap = AllocatorHeap<2, 1>;' in source, 'Ordinary Heap specialization changed')
    ordinary = re.sub(r'#\[erasure\([^\n]+\)\]', '', proof)
    creusot.require(not re.search(r'\b(?:run_geometry|allocate|release|resize|allocate_pages|release_pages)\s*\(', ordinary),
                    'Checked code called an unchecked target')
    return original


def mutate(proof, control):
    if control is None:
        return proof
    creusot.require(control in CONTROLS, 'Unknown resize control')
    start = proof.index('    #[erasure(super::AllocatorHeap::<BANDS, PAGE_BANDS>::resize_layout)]')
    before, main = proof[:start], proof[start:]
    anchors = {
        'wrong-prefix': ('if i < 37 { bytes((**caps).old_live)[i] }',
                         'if i < 36 { bytes((**caps).old_live)[i] }'),
        'wrong-retirement': ('#[ensures(key((^*caps).returned_old) == key((**caps).old_live))]',
                             '#[ensures(key((^*caps).returned_old) == None)]'),
        'erasure': ('copy_bytes(pointer, result, old.size().min(new.size()),',
                    'copy_bytes(pointer, result, old.size().min(new.size()) - 1,'),
    }
    old, new = anchors[control]
    creusot.require(main.count(old) == 1, 'Resize control anchor changed: ' + control)
    return before + main.replace(old, new)


def stage(output, control=None):
    source, proof = SDK.read_text(), PROOF.read_text()
    geometry = provider_resource.complete_item(source, 'fn run_geometry(')
    allocate = provider_resource.complete_item(source, 'pub unsafe fn allocate(')
    release = provider_resource.complete_item(source, 'pub unsafe fn release(')
    resize = provider_resource.complete_item(source, 'pub unsafe fn resize_layout(')
    start = allocate.index('            let Some((count, alignment)) = run_geometry(layout) else {')
    direct_allocate = allocate[start:allocate.rindex('        }\n    }')]
    start = release.index('            let (count, _) = run_geometry(layout).expect(')
    direct_release = release[start:release.rindex('        }\n    }')]
    start = resize.index('        let result = unsafe { self.allocate(source, new, priority) };')
    move = resize[start:resize.rindex('    }')]
    trait = provider_resource.complete_item(source, 'pub unsafe trait PageSource')
    fixture = FIXTURE.read_text()
    staged_fixture = re.sub(r'(?m)^(    )((?:unsafe )?fn )',
        lambda match: match[1] + '#[creusot_std::prelude::trusted]\n' + match[1] + match[2], fixture)
    creusot.require(re.sub(r'(?m)^    #\[creusot_std::prelude::trusted\]\n', '', staged_fixture) == fixture,
                    'Fixture source changed')
    creusot.require(staged_fixture.count('#[creusot_std::prelude::trusted]') == 2,
                    'Unexpected fixture trusted target inventory')
    (output / 'src').mkdir()
    (output / 'src/resize_entry.rs').write_text(mutate(proof, control))
    page = next(line for line in source.splitlines() if line.startswith('pub const PAGE:'))
    creusot.require(page == 'pub const PAGE: usize = 65_536;', 'Resize scope requires 64KiB pages')
    root = ('#![allow(dead_code,unexpected_cfgs)]\n#![recursion_limit="512"]\n#![feature(pointer_is_aligned_to)]\n#![deny(creusot::contractless_external_function)]\n'
            'use creusot_std::prelude::*;\nuse core::{alloc::Layout,ptr::{self,NonNull}};\n'
            '#[trusted]\n#[constant(eval)]\n' + page + '\n#[trusted]\n' + geometry + '\n' + trait + '\n' + staged_fixture)
    constants = []
    for name in ('MIN_BLOCK', 'SMALL_MAX', 'ORDERS', 'CLASSES', 'CELLS', 'TREE_BITS', 'TREE_WORDS', 'SLAB_RESERVED', 'SLAB_HEADER'):
        matches = re.findall(r'(?m)^const ' + name + r':[^;]+;', source)
        creusot.require(len(matches) == 1, 'Heap constant changed: ' + name)
        constants.append('#[trusted]\n#[constant(eval)]\n' + matches[0])
    types = [provider_resource.complete_item(source, signature) for signature in (
        '#[repr(C)]\nstruct PageHeader', '#[repr(C, align(16))]\nstruct Slab', 'pub struct AllocatorHeap<')]
    # Pinned frontend emits unescaped Why3 record label `partial`, a keyword.
    # Only this proof-context identifier is renamed; byte-for-byte reverse audit.
    heap = types[-1]
    creusot.require(heap.count('    partial:') == 1 and 'partial_heads' not in heap, 'Receiver alpha anchor changed')
    types[-1] = heap.replace('    partial:', '    partial_heads:')
    creusot.require(types[-1].replace('    partial_heads:', '    partial:') == heap,
                    'Receiver alpha-renaming changed representation')
    root += '\n' + '\n'.join(constants + types)
    priority = re.findall(r'#\[repr\(transparent\)\]\npub struct WritePriority\([^;]+;', ALLOCATION.read_text())
    creusot.require(priority == ['#[repr(transparent)]\npub struct WritePriority(pub u8);'], 'Priority representation changed')
    root += '\n' + priority[0] + '\nimpl<const BANDS: usize, const PAGE_BANDS: usize> AllocatorHeap<BANDS, PAGE_BANDS> {\n'
    root += '#[trusted]\nunsafe fn allocate(&mut self, source: &mut ResizeSource, layout: Layout, priority: WritePriority) -> *mut u8 {\n' + direct_allocate + '}\n'
    root += '#[trusted]\nunsafe fn release(&mut self, source: &mut ResizeSource, pointer: *mut u8, layout: Layout) {\n' + direct_release + '}\n'
    root += '#[trusted]\nunsafe fn resize(&mut self, source: &mut ResizeSource, pointer: *mut u8, old: Layout, new: Layout, priority: WritePriority) -> *mut u8 {\n' + move + '}\n}\n'
    classify = provider_resource.complete_item(source, 'fn small_class(')
    root += '\n#[trusted]\n' + classify + '\n'
    prefix = creusot.function_body(resize,'resize_layout')
    prefix = prefix[:prefix.index('        // The unbanded Global/control policy')]
    root += '#[trusted]\nunsafe fn guard_selection(pointer: *mut u8, old: Layout, new: Layout) -> *mut u8 ' + prefix + '    ptr::null_mut()\n}\n'
    root += '#[path="resize_entry.rs"] mod resize;\n'
    (output / 'src/lib.rs').write_text(root)
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF_DIR / name).read_bytes())
    return {str(path.relative_to(output)): creusot.sha(path) for path in output.rglob('*') if path.is_file()}


def run(translate=False, control=None):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    paths = list(dict.fromkeys([PROOF, SDK, ALLOCATION, FIXTURE, Path(__file__), Path(creusot.__file__),
        Path(creusot.__file__).with_suffix('.toml'), Path(creusot.__file__).with_suffix('.nix'),
        Path(creusot_report.__file__), Path(run_receipt.__file__), Path(provider_resource.__file__),
        *creusot.FRONTEND_PATCHES, *[creusot.PROOF_DIR / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]))
    before = {str(path.relative_to(ROOT)): creusot.sha(path) for path in paths}
    output = creusot.TEMP / ('resize-entry-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                            + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged = stage(output, control)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'binaries': binaries,
                                              'scope': SCOPE, 'control': control})

    def verify():
        receipt.verify()
        creusot.require(before == {str(path.relative_to(ROOT)): creusot.sha(path) for path in paths}, 'Source changed')
        creusot.require(binaries == creusot.validate_binaries(), 'Tool changed')

    env = creusot.environment(output)
    command = [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error',
               '--only=coma', '-j', '4', '--', '--locked', '--offline']
    print('Resize scope:', SCOPE, '\nResize checkpoint:', output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(command, cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify()
    log = (output / 'run.log').read_text()
    if control == 'erasure':
        creusot.require_erasure_rejection(log, result.returncode, 'resize::<impl AllocatorHeap<BANDS, PAGE_BANDS>>::resize_proof')
        print('EXPECTED_ERASURE_REJECTION', output, flush=True)
        return
    creusot.require_no_fatal_diagnostics(log, ())
    creusot.require(result.returncode == 0, 'Strict translation failed: ' + str(output / 'run.log'))
    root = output / 'verif/page_pool_creusot_rlib/resize'
    inventory = creusot_report.goal_inventory(root, EXPECTED, creusot.TOOL / 'bin/why3',
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output, env=env, output_dir=output / 'goal-inventory', translation_root=root.parent,
        original_source_goals=ORIGINAL_GOALS)
    verify()
    if translate:
        print('TRANSLATION_ONLY', {name: len(goals) for name, goals in inventory.goals.items()})
        return
    command = [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove', '-j', '8',
               'resize', '--', '--locked', '--offline']
    with (output / 'run.log').open('a') as log:
        result = subprocess.run(command, cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify()
    inventory.verify()
    log = (output / 'run.log').read_text()
    if control:
        creusot.require_logical_rejection(log, result.returncode, 'vc_resize_proof')
        creusot_report.validate_negative_directory(root, inventory, EXPECTED, RESIZE_REPORT)
        print('EXPECTED_' + control.upper().replace('-', '_') + '_REJECTION', output, flush=True)
    else:
        creusot.require_no_fatal_diagnostics(log, ())
        creusot.require(result.returncode == 0, 'Proof failed: ' + str(output / 'run.log'))
        print(json.dumps(creusot_report.validate_directory(root, inventory, expected=EXPECTED)), flush=True)


def native():
    checkout = run_receipt.checkout(ROOT)
    paths = tuple(dict.fromkeys([NATIVE, FIXTURE, SDK, SDK.with_name('allocation.rs'), Path(__file__),
        Path(creusot.__file__), Path(run_receipt.__file__), *native_witness.INPUTS]))
    before = native_witness.snapshot(paths)
    output = creusot.TEMP / ('resize-entry-native-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                            + '-' + uuid.uuid4().hex[:8])
    ticket = native_witness.qualify(output, ((NATIVE, 'RESIZE_SUCCESS_NATIVE_OK'),), paths, before)
    creusot.require(checkout == run_receipt.checkout(ROOT), 'Native checkout changed')
    native_witness.verify(ticket, ((NATIVE, 'RESIZE_SUCCESS_NATIVE_OK'),), paths, before)
    print('NATIVE_PASS', output)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('positive', *CONTROLS, 'native', 'all'), nargs='?', default='all')
    parser.add_argument('--translate-only', action='store_true')
    args = parser.parse_args()
    try:
        creusot.require(not args.translate_only or args.action == 'positive', 'Translation-only requires positive')
        with (creusot.TEMP / '.resize-entry.lock').open('w') as lease:
            fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
            if args.action == 'native':
                native()
            else:
                for control in (None, *CONTROLS) if args.action == 'all' else (None if args.action == 'positive' else args.action,):
                    run(args.translate_only, control)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Resize scope refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
