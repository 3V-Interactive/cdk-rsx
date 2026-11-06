#!/usr/bin/env python3
"""Check source-erased slab cell and populated-list ownership transitions."""
from pathlib import Path
import argparse
import datetime
import fcntl
import re
import subprocess
import sys
import uuid

import creusot
import creusot_report
import run_receipt
import slab_allocation_fragment
import slab_release_fragment
from provider_resource import complete_item

ROOT = creusot.ROOT
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs'
PROOF = ROOT / 'verification/proofs/allocator/creusot/slab_embedding.rs'
FIXTURE = ROOT / 'verification/proofs/allocator/shared/slab_embedding_source.rs'
EXPECTED = {'impl_AllocatorHeap/' + name + '/proof.json': 'vc_' + name
            for name in ('unlink_slab_proof', 'pop_allocate_proof', 'nonfinal_release_proof')}
EXPECTED.update({name + '/proof.json':'vc_' + name for name in ('populated_list_witness','embedded_cells_witness','bytes_view','word_alignment','word_extremes')})
SCOPE = ('Native64 ordinary Heap, classes0/15, supplied live slab headers; '
         'exact actual local list bodies; no fresh span or final return')


def stage(output, control=None):
    creusot.require(control is None, 'Unknown slab embedding control')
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
    fixture = FIXTURE.read_text().replace(complete_item(FIXTURE.read_text(), 'fn slab_image_parts('), '')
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
    (output / 'src/slab_embedding.rs').write_bytes(PROOF.read_bytes())
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF_DIR / name).read_bytes())
    return {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def run(control=None, translate_only=False):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    paths = [PROOF, FIXTURE, PRODUCT, Path(__file__), Path(creusot.__file__),
        Path(slab_allocation_fragment.__file__), Path(slab_release_fragment.__file__),
        Path(creusot.__file__).with_suffix('.toml'), Path(creusot_report.__file__),
        Path(run_receipt.__file__), ROOT / 'verification/tools/provider_resource.py',
        ROOT / 'verification/tools/creusot_frontend.py', *creusot.FRONTEND_PATCHES,
        *[creusot.PROOF_DIR / n for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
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
    creusot.require_no_fatal_diagnostics(log, ())
    creusot.require(translated.returncode == 0, 'Slab embedding translation failed: ' + str(output / 'run.log'))
    reports = output / 'verif/page_pool_creusot_rlib/proof'
    inventory = creusot_report.goal_inventory(reports, EXPECTED, creusot.TOOL / 'bin/why3',
        translation_root=reports.parent, load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
        config=creusot.TOOL / 'creusot_why3.conf', cwd=output, env=env, output_dir=output / 'goal-inventory')
    verify()
    if translate_only:
        print('TRANSLATION_ONLY', output, flush=True); return
    creusot.require(False, 'Native link import admission is not implemented; translation only')
    with (output / 'run.log').open('a') as log:
        result = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove', '-j', '4',
            'proof', '--', '--locked', '--offline'], cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify(); inventory.verify()
    creusot.require(result.returncode == 0, 'Slab embedding proof failed: ' + str(output / 'run.log'))
    print('PASS', creusot_report.validate_directory(reports, inventory, expected=EXPECTED), output, flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--translate-only', action='store_true')
    args = parser.parse_args()
    try:
        with (creusot.TEMP / '.slab-embedding.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            run(translate_only=args.translate_only)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Slab embedding refused:', error, file=sys.stderr); sys.exit(1)
