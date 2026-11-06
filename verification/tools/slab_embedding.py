#!/usr/bin/env python3
"""Check source-erased slab cell and populated-list ownership transitions."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import re
import subprocess
import sys
import uuid

import creusot
import creusot_report
import run_receipt
import slab_allocation_fragment
import slab_release_fragment
import slab_embedding_native
import native_witness
from provider_resource import complete_item

ROOT = creusot.ROOT
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs'
PROOF = ROOT / 'verification/proofs/allocator/creusot/slab_embedding.rs'
FIXTURE = ROOT / 'verification/proofs/allocator/shared/slab_embedding_source.rs'
NATIVE = ROOT / 'verification/proofs/allocator/native/slab_embedding.rs'
CELL_CASES = {
    'neighbor-class0-partial': 'class == 0usize && bump@ < 28',
    'neighbor-class0-full': 'class == 0usize && bump@ == 28',
    'neighbor-class15-full': 'class == 15usize && bump@ == 3',
}
LIST_CASES = {'list-class0': 'class == 0usize', 'list-class15': 'class == 15usize'}
CONTROLS = ('wrong-cell', 'chain-loss', 'neighbor', *CELL_CASES, *LIST_CASES, 'erasure')
TRUST_PINS = {'slab_parts_proof': 'd87be9741d374cd9c930356cce453171bb8516d62ade20132291e0191884898d', 'slab_add': 'b08e067c3e75f66791c2875fe9f1d7e897bdfe2d3145cd748c969b3fd1b4a9f1', 'read_link': '919152e28096c7344a1392959c35802c75114c69dddd6ddacae04cb666271e19', 'write_link': '0e9af67b920e3a07db9182f2f8d07102543bb17688fad98749e46684d83da22f', 'link_slab_import': 'e36175499f6e742475105a32fb065cb10f984c701b44f2864f6123055f647743'}
FIXTURE_PIN = '32068de144e27332d4693858cb027832aae2a3f0555cc27914cc895f19be57f8'
EXPECTED = {'impl_AllocatorHeap/' + name + '/proof.json': 'vc_' + name
            for name in ('unlink_slab_proof', 'pop_allocate_proof', 'nonfinal_release_proof')}
EXPECTED.update({name + '/proof.json':'vc_' + name for name in ('populated_list_witness','embedded_cells_witness','bytes_view','word_alignment','word_extremes')})
SCOPE = ('Native64 little-endian ordinary Heap, classes0/15, supplied owned512-byte span; '
         'extent256/512, requested1/121 distinct from stride8/128, arbitrary bump3..capacity; '
         'source-selected free-head pop and nonfinal release, nonmonotone2->0 chain and three-header local list frames; '
         'explicit projection/raw std/link import leaves; no fresh span, final return or arbitrary capability history')


def trusted_items(proof):
    result = {}
    for name in ('slab_parts_proof', 'slab_add', 'read_link', 'write_link', 'link_slab_import'):
        marker = ('fn ' if name == 'slab_parts_proof' else 'unsafe fn ') + name + '('
        item = complete_item(proof, marker)
        pos = proof.index(item)
        start = proof.rfind('#[trusted]', 0, pos)
        creusot.require(start >= 0, 'Missing explicit slab trust leaf')
        result[name] = proof[start:pos + len(item)]
    return result


def audit(proof, fixture):
    creusot.require(len(re.findall(r'#\[\s*trusted\s*\]',proof)) == 5 and 'Ghost::conjure' not in proof
        and not re.search(r'\b(?:assume|admit)\s*!?\(|extern_spec!', proof), 'Unchecked slab proof premise')
    creusot.require({n:hashlib.sha256(s.encode()).hexdigest() for n,s in trusted_items(proof).items()}
        == TRUST_PINS, 'Slab primitive/import contract or complete body changed')
    creusot.require(hashlib.sha256(fixture.encode()).hexdigest() == FIXTURE_PIN,
        'Slab parent projection/layout fixture changed')
    creusot.require(re.findall(r'#\[erasure\(([^\n]+)\)\]',proof) == [
        '<*mut u8>::add','<*mut u16>::read','<*mut u16>::write','super::Heap::unlink_slab',
        'super::Heap::link_slab','super::Heap::pop_allocate','super::Heap::nonfinal_release'],
        'Slab source correspondence set changed')
    link = complete_item(proof,'    unsafe fn link_slab_import(')
    product = complete_item(PRODUCT.read_text(),'    unsafe fn link_slab(').replace('self.partial[','self.partial_heads[')
    creusot.require(link[link.index('{'):] == product[product.index('{'):], 'Imported slab link body changed')
    ordinary = re.sub(r'#\[erasure\([^\n]+\)\]','',proof)
    # The link import alone contains actual untracked raw dereferences. All
    # callers use checked unlink/pop/release or this named reviewed import.
    creusot.require(not re.search(r'\b(?:pop_allocate|nonfinal_release|unlink_slab|link_slab)\s*\(',ordinary),
        'Slab proof calls an unchecked source target')


def mutate(proof, control):
    if control is None: return proof
    creusot.require(control in CONTROLS,'Unknown slab embedding control')
    if control == 'wrong-cell':
        old = '    unsafe fn pop_allocate_proof('
        new = ('    #[ensures((result as *const u8).addr_logic()@ == (slab as *const u8).addr_logic()@ + 33 + selected@ * cell_width(class)@)]\n' + old)
    elif control == 'chain-loss':
        old = '    ghost_let!(mut ticket2 = LiveTicket'
        new = '    proof_assert!((**a_header).val().free == NO_SLOT);\n' + old
    elif control == 'neighbor':
        old = '    proof_assert!(user0[0]@ == Some(0xc0u8) && neighbor_view[0]@ == Some(0xa5u8));'
        new = old + '\n    proof_assert!(neighbor_view[0]@ == Some(0u8));'
    elif control in CELL_CASES:
        old = '    proof_assert!(heap_frame(*before_heap, heap, class, if bump@ == capacity(class)@ { b } else { a }));'
        new = old + '\n    proof_assert!(!(' + CELL_CASES[control] + ') || neighbor_view[0]@ == Some(0u8));'
    elif control in LIST_CASES:
        old = '    unsafe { Perm::to_box(a, a_own); Perm::to_box(b, b_own); Perm::to_box(c, c_own); }'
        # Only compare retained raw pointer values after returning ownership;
        # this assertion never dereferences a deallocated header.
        new = old + '\n    proof_assert!(!(' + LIST_CASES[control] + ') || heap.partial_heads[0][class] == b);'
    else:
        old,new = ').live += 1;', ').live += 2;'
    creusot.require(proof.count(old) == 1,'Slab control anchor changed')
    return proof.replace(old,new)


def control_target(control):
    creusot.require(control in CONTROLS and control != 'erasure', 'Unknown slab logical control')
    return ('pop_allocate_proof' if control == 'wrong-cell' else
            'populated_list_witness' if control in LIST_CASES else 'embedded_cells_witness')


def stage(output, control=None):
    proof,fixture = PROOF.read_text(),FIXTURE.read_text()
    audit(proof,fixture)
    source = PRODUCT.read_text()
    constants = []
    for name in ('PAGE', 'MIN_BLOCK', 'ORDERS', 'CLASSES', 'CELLS', 'TREE_BITS', 'TREE_WORDS',
                 'SLAB_RESERVED', 'SLAB_HEADER', 'NO_SLOT'):
        found = re.findall(r'(?m)^(?:pub )?const ' + name + r':[^;]+;', source)
        creusot.require(len(found) == 1, 'Slab source constant drift: ' + name)
        constants.append('#[trusted]\n#[constant(eval)]\n' + found[0])
    heap = complete_item(source, 'pub struct AllocatorHeap<')
    creusot.require(heap.count('    partial:') == 1 and 'partial_heads' not in heap,
                    'Slab heap alpha anchor drift')
    renamed = heap.replace('    partial:', '    partial_heads:')
    creusot.require(renamed.replace('    partial_heads:', '    partial:') == heap,
                    'Slab heap physical representation drift')
    methods = [complete_item(source, '    unsafe fn ' + name + '(')
               for name in ('link_slab', 'unlink_slab')]
    methods = [item.replace('self.partial[', 'self.partial_heads[') for item in methods]
    allocation, _ = slab_allocation_fragment.stage(source.encode())
    partial = complete_item(allocation.decode(), '    unsafe fn proof_partial_allocate(').encode()
    stride_line = b'            let stride = stride(class);\n'
    creusot.require(partial.count(stride_line) == 1, 'Pop stride context drift')
    pop = slab_allocation_fragment.between(partial, b'                    index = (*slab).free;',
        b'                } else {')
    suffix = slab_allocation_fragment.between(partial, b'                (*slab).live += 1;',
        b'            }\n    }')
    # The selected first assignment dominates every index read. A prebound
    # mutable u16 supplies the omitted lexical declaration without changing any
    # selected statement; bump selection is explicitly outside this path.
    creusot.require(pop.startswith(b'                    index = (*slab).free;\n'),
        'Prebound pop index is read before its actual overwrite')
    methods.append('    unsafe fn pop_allocate(&mut self, slab: *mut Slab, class: usize, '
        'mut index: u16) -> *mut u8 {\n' + stride_line.decode() + '        unsafe {\n'
        + pop.decode() + suffix.decode() + '            }\n    }')
    released, _ = slab_release_fragment.nonfinal(source.encode())
    prefix = slab_release_fragment.between(released,
        b'                let was_full =', b'            was_full\n').decode()
    tail = slab_release_fragment.between(released,
        b'                    let index =', b'        }\n    }\n}\n').decode()
    methods.append('    unsafe fn nonfinal_release(&mut self, pointer: *mut u8, slab: *mut Slab, '
        'class: usize) {\n        unsafe {\n' + prefix + tail + '        }\n    }')
    geometry = []
    for name, value in (('stride', 'if class == 0usize { 8usize } else { 128usize }'),
                        ('slots', 'if class == 0usize { 28usize } else { 3usize }')):
        geometry.append('#[trusted]\n#[requires(class == 0usize || class == 15usize)]\n'
            + '#[ensures(result == ' + value + ')]\n' + complete_item(source, 'fn ' + name + '('))
    geometry.append('#[trusted]\n' + complete_item(source, 'fn span_bytes('))
    fixture = fixture.replace(complete_item(fixture, 'fn slab_image_parts('), '')
    (output / 'src').mkdir()
    (output / 'src/lib.rs').write_text('#![allow(dead_code)]\n#![recursion_limit="256"]\n'
        '#[cfg(not(all(target_pointer_width="64", target_endian="little")))]\n'
        'compile_error!("slab embedding is native64 little-endian");\n'
        'use creusot_std::prelude::*;\nuse core::ptr;\n' + '\n'.join(constants)
        + '\n#[repr(C)]\n' + complete_item(source, 'struct PageHeader {')
        + '\n' + complete_item(source, '#[repr(C, align(16))]\nstruct Slab')
        + '\n' + renamed + '\ntype Heap=AllocatorHeap<2,1>;\n' + '\n'.join(geometry) + '\n' + fixture + '\nimpl Heap {\n'
        + '\n'.join('    #[trusted]\n' + item for item in methods) + '\n}\n'
        + '#[path="slab_embedding.rs"] mod proof;\n')
    (output / 'src/slab_embedding.rs').write_text(mutate(proof,control))
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF_DIR / name).read_bytes())
    return {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def run(control=None, translate_only=False, imports=None):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    paths = list(dict.fromkeys([PROOF, FIXTURE, NATIVE, PRODUCT, Path(__file__), *slab_embedding_native.inputs(), *native_witness.INPUTS, Path(creusot.__file__),
        Path(slab_allocation_fragment.__file__), Path(slab_release_fragment.__file__),
        Path(creusot.__file__).with_suffix('.toml'), Path(creusot_report.__file__),
        Path(run_receipt.__file__), ROOT / 'verification/tools/provider_resource.py',
        ROOT / 'verification/tools/creusot_frontend.py', *creusot.FRONTEND_PATCHES,
        *[creusot.PROOF_DIR / n for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]))
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}
    output = creusot.TEMP / ('slab-embedding-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                             + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged = stage(output, control)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged,
        'binaries': binaries, 'control': control, 'scope': SCOPE})
    def verify():
        receipt.verify(); creusot.validate_source()
        creusot.require(before == {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths},
                        'Slab embedding source drift')
        creusot.require(binaries == creusot.validate_binaries(), 'Slab embedding tool drift')
    env = creusot.environment(output)
    print('Slab embedding:', output, flush=True)
    with (output / 'run.log').open('w') as log:
        translated = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error',
            'proof', '--only=coma', '-j', '4', '--', '--locked', '--offline'], cwd=output, env=env,
            stdout=log, stderr=subprocess.STDOUT)
    verify(); log = (output / 'run.log').read_text()
    if control == 'erasure':
        creusot.require_erasure_rejection(log,translated.returncode,'proof::<impl AllocatorHeap<2, 1>>::pop_allocate_proof')
        print('EXPECTED_ERASURE_REJECTION',output,flush=True);return imports
    creusot.require_no_fatal_diagnostics(log, ())
    creusot.require(translated.returncode == 0, 'Slab embedding translation failed: ' + str(output / 'run.log'))
    reports = output / 'verif/page_pool_creusot_rlib/proof'
    inventory = creusot_report.goal_inventory(reports, EXPECTED, creusot.TOOL / 'bin/why3',
        translation_root=reports.parent, load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
        config=creusot.TOOL / 'creusot_why3.conf', cwd=output, env=env, output_dir=output / 'goal-inventory')
    verify()
    if translate_only:
        print('TRANSLATION_ONLY', output, flush=True); return
    if imports is None:imports = slab_embedding_native.qualify(output)
    else:
        slab_embedding_native.reconsume(imports)
        (output/'native-imports.json').write_text(json.dumps(imports[0],indent=2)+'\n')
    def qualified():
        verify();inventory.verify();slab_embedding_native.reconsume(imports)
    qualified()
    with (output / 'run.log').open('a') as log:
        result = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove', '-j', '4',
            'proof', '--', '--locked', '--offline'], cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    qualified();log=(output/'run.log').read_text()
    if control:
        name = control_target(control)
        designated = ('impl_AllocatorHeap/' if name == 'pop_allocate_proof' else '') + name + '/proof.json'
        creusot.require_logical_rejection(log,result.returncode,'vc_'+name)
        summary=creusot_report.validate_negative_directory(reports,inventory,EXPECTED,designated)
        print('EXPECTED_'+control.upper().replace('-','_')+'_REJECTION',summary,output,flush=True)
    else:
        creusot.require_no_fatal_diagnostics(log,())
        creusot.require(result.returncode == 0, 'Slab embedding proof failed: ' + str(output / 'run.log'))
        print('PASS', creusot_report.validate_directory(reports, inventory, expected=EXPECTED), output, flush=True)
    return imports


def native():
    checkout=run_receipt.checkout(ROOT)
    output=creusot.TEMP/('slab-embedding-native-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+uuid.uuid4().hex[:8])
    output.mkdir()
    transient=output/'transient.rs'
    transient.write_bytes(PRODUCT.read_bytes()+('\npub mod embedding_native { include!('+json.dumps(str(NATIVE))+'); }\n').encode())
    main=output/'native_main.rs'
    main.write_text('extern crate core;\n#[path='+json.dumps(str(PRODUCT.with_name('allocation.rs')))+'] mod allocation;\n#[path='+json.dumps(str(transient))+'] mod transient;\nfn main(){transient::embedding_native::native_all();}\n')
    paths=tuple(dict.fromkeys([NATIVE,FIXTURE,PRODUCT,PRODUCT.with_name('allocation.rs'),Path(__file__),*native_witness.INPUTS,main,transient]))
    before=native_witness.snapshot(paths)
    receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':{p.name:creusot.sha(p) for p in (main,transient)},'scope':SCOPE})
    witnesses=((main,'SLAB_EMBEDDING_NATIVE_OK'),)
    ticket=native_witness.qualify(output/'native',witnesses,paths,before)
    receipt.verify();native_witness.verify(ticket,witnesses,paths,before)
    creusot.require(checkout==run_receipt.checkout(ROOT),'Slab native checkout changed')
    print('NATIVE_PASS',output,flush=True)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action',choices=('positive',*CONTROLS,'native','all'),nargs='?',default='positive')
    parser.add_argument('--translate-only', action='store_true')
    args = parser.parse_args(argv)
    with (creusot.TEMP / '.slab-embedding.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        creusot.require(not args.translate_only or args.action == 'positive','Translation-only requires positive')
        if args.action == 'native':native()
        else:
            imports=None
            for control in (None,*CONTROLS) if args.action == 'all' else (None if args.action == 'positive' else args.action,):
                imports=run(control,translate_only=args.translate_only,imports=imports)
            if args.action == 'all':native()


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Slab embedding refused:', error, file=sys.stderr); sys.exit(1)
