#!/usr/bin/env python3
"""Check direct classifier/guard facts and selected ordinary/hinted resize bodies."""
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

import creusot
import creusot_report
import native_witness
import provider_resource
import run_receipt
import trusted_items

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
TRUST_PINS = {
    'layout_size': 'bed7f1229d35357ba0bf09eded7ae2d5fe7774300269276f5915d880bc5a0201',
    'layout_align': 'ee189d43f7db76b5434962b365eee82af3d4364d769c2b8f65c003a2ce47ff81',
    'copy_bytes': 'd9f003b57603f65367bf5f1e52c893e969fb9325eb6aa13005daa744738d873a',
    'overwrite_returned': '0a0685070e55338bbba7cacd554f9f98940aff0ad2e9ab9380302bd04bf4c504',
}
RESIZE_REPORT = 'impl_AllocatorHeap/resize_proof/proof.json'
# These two original impl-generated trait invariants are classified, not proved.
# Checked clients call the checked inherent shadows, never these trait targets.
ORIGINAL_GOALS = {'impl_PageSource_for_ResizeSource/' + name + '__refines.coma': ('refines',)
                  for name in ('allocate_pages', 'release_pages')}
OWNER_CONTROLS = ('owner-refusal', 'owner-move')
CONTROLS = ('wrong-guard', 'wrong-prefix', 'wrong-retirement', *OWNER_CONTROLS, 'erasure')
NEGATIVE_REPORTS = {'wrong-guard': 'guard_selection_proof/proof.json',
    'wrong-prefix': RESIZE_REPORT, 'wrong-retirement': RESIZE_REPORT,
    **{control: 'owning_images/proof.json' for control in OWNER_CONTROLS}}
SCOPE = ('Native64 ordinary<2,1> and hinted<3,2> Heap; fixed Layout(37,65536) to Layout(65537,65536); '
         'checked full classifier/early-guard facts and selected-direct arms/resize suffix specialized to &mut ResizeSource; '
         'resize takes priority as a parameter, owning caller supplies WritePriority(128)=MIXED; explicit owned-run/provider premises; '
         'MaybeUninit byte-state capabilities; NOT full entry/dispatch/slab/provider/Nyxus grow_zeroed theorem')


STD_CONTRACTS = """extern_spec! {
    // The fixed-direct classifier returns before this std operation. This weak
    // contract admits its ordinary valid domain and assumes no result law.
    impl usize {
        #[requires(rhs != 0usize && self@ + rhs@ - 1 <= usize::MAX@)]
        const fn next_multiple_of(self, rhs: usize) -> usize;
        #[requires(rhs != 0usize)]
        const fn div_ceil(self, rhs: usize) -> usize;
    }
    impl Layout {
        #[ensures(result == layout_size(*self))]
        const fn size(&self) -> usize;
        #[ensures(result == layout_align(*self))]
        const fn align(&self) -> usize;
        #[ensures(match result {
            Ok(layout) => layout_size(layout) == size && layout_align(layout) == align,
            Err(_) => align == 0usize || align & (align - 1usize) != 0usize
                || isize::MAX@ < size@ + align@ - 1,
        })]
        const fn from_size_align(size: usize, align: usize) -> Result<Layout, core::alloc::LayoutError>;
    }
}"""


def audit(source, proof):
    code = re.sub(r'//[^\n]*', '', proof)
    attribute = r'#\[\s*(?:[A-Za-z_]\w*\s*::\s*)*'
    creusot.require(trusted_items.trusted_functions(proof) == list(TRUST_PINS),
                    'Unexpected trusted function inventory')
    creusot.require(not re.search(r'\b(?:assume|admit|conjure)\s*!?\s*\(', code)
                    and not re.search(attribute + r'requires\(\s*false\s*\)\s*\]', code),
                    'Unexpected unchecked assumption or empty proof domain')
    geometry = provider_resource.complete_item(source, 'fn run_geometry(')
    classify = provider_resource.complete_item(source, 'fn small_class(')
    for original, checked in ((geometry, 'run_geometry_proof'), (classify, 'small_class_proof')):
        name = checked.removesuffix('_proof')
        creusot.require(creusot.function_body(original, name) == creusot.function_body(proof, checked),
                        'Actual classifier/geometry body changed: ' + name)
    for name in ('copy_bytes', 'overwrite_returned'):
        body = ('{\n    unsafe { core::ptr::copy_nonoverlapping(source, destination, count) }\n}'
                if name == 'copy_bytes' else '{\n    unsafe { core::ptr::write_bytes(pointer, value, count) }\n}')
        creusot.require(creusot.function_body(proof, name) == body, 'Raw primitive body changed: ' + name)
    for name, digest in TRUST_PINS.items():
        full = trusted_items.decorated_function(proof, name)
        creusot.require(hashlib.sha256(full.encode()).hexdigest() == digest,
                        'Unreviewed resize complete contract/body: ' + name)
    # This adapter is exactly the actual two early-return guards plus a null
    # fallthrough sentinel. It is explicitly not the complete production entry.
    prefix = creusot.function_body(provider_resource.complete_item(source, 'pub unsafe fn resize_layout('), 'resize_layout')
    prefix = prefix[:prefix.index('        // The unbanded Global/control policy')]
    checked = creusot.function_body(proof, 'guard_selection_proof')
    checked = checked.replace('small_class_proof(', 'small_class(').replace('run_geometry_proof(', 'run_geometry(')
    checked = checked.replace('        proof_assert!(previous == None && next == None);\n', '')
    creusot.require(checked == prefix + '    ptr::null_mut()\n}', 'Actual early-guard prefix changed')
    creusot.require('pub type Heap = AllocatorHeap<2, 1>;' in source
                    and 'pub type HintedHeap = AllocatorHeap<BANDS, PAGE_BANDS>;' in source
                    and 'const BANDS: usize = 3;' in source and 'const PAGE_BANDS: usize = 2;' in source,
                    'Ordinary/Nyxus receiver dimensions changed')
    ordinary = re.sub(r'#\[erasure\([^\n]+\)\]', '', proof)
    creusot.require(not re.search(r'\b(?:run_geometry|small_class|guard_selection|allocate|release|resize|allocate_pages|release_pages)\s*\(', ordinary),
                    'Checked code called an unchecked target')
    creusot.require(proof.count('extern_spec!') == 1, 'Unexpected external contract declaration')
    block = provider_resource.complete_item(proof, 'extern_spec! {')
    # Only Layout interpretation and two no-result std primitive declarations.
    # Their nonempty valid preconditions are never used on the fixed-direct path.
    expected = STD_CONTRACTS
    strip = lambda text: re.sub(r'\s+', '', re.sub(r'//[^\n]*', '', text))
    creusot.require(strip(block) == strip(expected), 'Unreviewed standard-library contract')
    return geometry


def mutate(proof, control):
    if control is None:
        return proof
    creusot.require(control in CONTROLS, 'Unknown resize control')
    if control in OWNER_CONTROLS:
        # Keep the actual aligned owner context, every original success/refusal
        # frame and the real loan rejoin. Each outcome needs its own control.
        old = ('    proof_assert!(image_outcome(refuse, *old_before, *new_before,\n'
               '        states(old_image@), states(new_image@)));\n'
               '    Some(!result.is_null())')
        guard = 'refuse' if control == 'owner-refusal' else '!refuse'
        assertion = '    proof_assert!(' + guard + ' ==> states(old_image@).len() != PAGE@);\n'
        new = old.replace('    Some(!result.is_null())', assertion + '    Some(!result.is_null())')
        body = creusot.function_body(proof, 'owning_images')
        creusot.require(body.count(old) == 1 and proof.count(old) == 1,
                        'Resize owner control anchor changed: ' + control)
        return proof.replace(old, new)
    anchors = {
        'wrong-guard': ('proof_assert!(previous == None && next == None);',
                        'proof_assert!(previous != None || next != None);'),
        'wrong-prefix': ('proof_assert!(bytes((**caps).new_live)[36] == old_prefix[36]);',
                         'proof_assert!(bytes((**caps).new_live)[36] == replacement_before[36]);'),
        'wrong-retirement': ('proof_assert!(key((**caps).old_live) == None);',
                             'proof_assert!(key((**caps).old_live) != None);'),
        'erasure': ('copy_bytes(pointer, result, old.size().min(new.size()),',
                    'copy_bytes(pointer, result, old.size().min(new.size()) - 1,'),
    }
    old, new = anchors[control]
    creusot.require(proof.count(old) == 1, 'Resize control anchor changed: ' + control)
    return proof.replace(old, new)


def stage(output, control=None):
    source, proof = SDK.read_text(), PROOF.read_text()
    geometry = audit(source, proof)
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
        Path(trusted_items.__file__), Path(trusted_items.kani_obligations.__file__),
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
        designated = NEGATIVE_REPORTS[control]
        creusot.require_logical_rejection(log, result.returncode, EXPECTED[designated])
        creusot_report.validate_negative_directory(root, inventory, EXPECTED, designated)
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
    ticket = native_witness.qualify(output, ((NATIVE, 'RESIZE_ENTRY_NATIVE_OK'),), paths, before)
    creusot.require(checkout == run_receipt.checkout(ROOT), 'Native checkout changed')
    native_witness.verify(ticket, ((NATIVE, 'RESIZE_ENTRY_NATIVE_OK'),), paths, before)
    print('NATIVE_PASS', output)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('positive', *CONTROLS, 'native', 'all'), nargs='?', default='all')
    parser.add_argument('--translate-only', action='store_true')
    args = parser.parse_args()
    try:
        with creusot.cache_lease():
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
