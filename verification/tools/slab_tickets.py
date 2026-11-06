#!/usr/bin/env python3
"""Check transfer of exclusive class0 cell capabilities and actual slab steps."""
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
import trusted_items as trusted_leaf
import slab_embedding
import slab_allocation_fragment
import slab_release_fragment
import slab_embedding_native
import native_witness
from provider_resource import complete_item

ROOT = creusot.ROOT
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs'
PROOF = ROOT / 'verification/proofs/slab-tickets/owned.rs'
FIXTURE = ROOT / 'verification/proofs/slab-tickets/source.rs'
NATIVE = ROOT / 'verification/proofs/slab-tickets/native.rs'
CONTROLS = ()
TRUST_PINS = {'ticket_parts_proof': '678b5f3be7ee7d5b6d6ef784523a6ee1b646b82bcbe907867b3a0979ef3e01af', 'cell_add': 'c3ffcb9bc4a5b82bd8d878f21b87e33e3fd828ece3cbffc7c723dab0fecffddc', 'read_link': '919152e28096c7344a1392959c35802c75114c69dddd6ddacae04cb666271e19', 'write_link': '0e9af67b920e3a07db9182f2f8d07102543bb17688fad98749e46684d83da22f', 'link_import': '0e61a55b1729306904544ddd00ca342656f5ec7ad8e09d1973934ee835b54a64'}
FIXTURE_PIN = 'f64a47543b1a755ff40089bbecae9ec311460814bde6ed5106358d53d6cce292'
EXPECTED = {name + '/proof.json':'vc_' + name for name in
            ('word_alignment','take_cell','return_cell','bytes_view','owning_tickets_witness')}
EXPECTED.update({'impl_AllocatorHeap/'+name+'/proof.json':'vc_'+name for name in
    ('unlink_checked','pop_checked','bump_checked','release_step_checked','release_checked')})
SCOPE = ('native64 little-endian class0 supplied typed256-byte image; unique guarded exclusive subloan capabilities '
         'moved between fixed SlabOwner slots and tickets; not literal independently allocated owned Perm objects; '
         'parent lifetime retained; no buddy-origin, escaping allocator history or final span return')


def audit(proof, fixture):
    names = ('ticket_parts_proof','cell_add','read_link','write_link','link_import')
    creusot.require(trusted_leaf.trusted_functions(proof) == list(names), 'Unexpected ticket trust leaf')
    creusot.require('Ghost::conjure' not in proof and not re.search(r'\b(?:assume|admit)\s*!?\(|extern_spec!|#\[[^\]]*\b(?:ignore|external_body)\b',proof),
                    'Unchecked ticket premise')
    creusot.require(hashlib.sha256(fixture.encode()).hexdigest() == FIXTURE_PIN, "Ticket native projection fixture changed")
    link=complete_item(proof,'    unsafe fn link_import(')
    actual=complete_item(PRODUCT.read_text(),'    unsafe fn link_slab(').replace('self.partial[','self.partial_heads[')
    creusot.require(link[link.index('{'):] == actual[actual.index('{'):],'Ticket link import source body changed')
    if TRUST_PINS:
        creusot.require({name:hashlib.sha256(trusted_leaf.decorated_function(proof,name).encode()).hexdigest()
                         for name in names} == TRUST_PINS, 'Ticket primitive complete contract/body changed')
    creusot.require('#[repr(C, align(256))]' in fixture and '== 256);' in fixture
                    and 'payload: [core::mem::MaybeUninit<u8>; 224]' in fixture,
                    'Ticket image extent/origin changed')


def mutate(proof, control):
    creusot.require(control is None, 'Unknown ticket control')
    return proof


def control_target(control):
    return 'owning_tickets_witness'


def stage(output, control=None):
    slab_embedding.stage(output)
    proof,fixture=PROOF.read_text(),FIXTURE.read_text()
    audit(proof,fixture)
    old_fixture=slab_embedding.FIXTURE.read_text()
    old_fixture=old_fixture.replace(complete_item(old_fixture,'fn slab_image_parts('),'')
    new_fixture=fixture.replace(complete_item(fixture,'fn ticket_image_parts('),'')
    lib=output/'src/lib.rs'
    text=lib.read_text()
    creusot.require(text.count(old_fixture)==1,'Canonical supplied span fixture changed')
    text=text.replace(old_fixture,new_fixture)
    source=PRODUCT.read_text()
    fragment,_=slab_allocation_fragment.stage(source.encode())
    partial=complete_item(fragment.decode(),'    unsafe fn proof_partial_allocate(').encode()
    bump=slab_allocation_fragment.between(partial,b'                    index = (*slab).bump;',b'                (*slab).live += 1;')
    # Remove only the selected else-closing brace, exactly as the existing pop specialization.
    creusot.require(bump.endswith(b'                }\n'),'Bump arm boundary changed')
    bump=bump[:-len(b'                }\n')]
    suffix=slab_allocation_fragment.between(partial,b'                (*slab).live += 1;',b'            }\n    }')
    target='\nimpl Heap { #[trusted] unsafe fn bump_allocate(&mut self,slab:*mut Slab,class:usize,mut index:u16)->*mut u8 {\n            let stride = stride(class);\n        unsafe {\n'+bump.decode()+suffix.decode()+'        }\n    }\n}\n'
    lib.write_text(text+target)
    (output/'src/slab_embedding.rs').write_text(mutate(proof,control))
    return {str(p.relative_to(output)):creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def run(control=None, translate_only=False, imports=None):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    paths = list(dict.fromkeys([PROOF, FIXTURE, NATIVE, slab_embedding.PROOF, slab_embedding.FIXTURE, Path(slab_embedding.__file__), PRODUCT, Path(__file__), *slab_embedding_native.inputs(), *native_witness.INPUTS, Path(creusot.__file__),
        Path(slab_allocation_fragment.__file__), Path(slab_release_fragment.__file__),
        Path(creusot.__file__).with_suffix('.toml'), Path(creusot_report.__file__),
        Path(run_receipt.__file__), Path(trusted_leaf.__file__), ROOT / 'verification/tools/provider_resource.py',
        ROOT / 'verification/tools/creusot_frontend.py', *creusot.FRONTEND_PATCHES,
        *[creusot.PROOF_DIR / n for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]))
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}
    output = creusot.TEMP / ('slab-tickets-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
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
    print('Slab tickets:', output, flush=True)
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
    output=creusot.TEMP/('slab-tickets-native-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+uuid.uuid4().hex[:8])
    output.mkdir()
    transient=output/'transient.rs'
    transient.write_bytes(PRODUCT.read_bytes()+('\npub mod embedding_native { include!('+json.dumps(str(NATIVE))+'); }\n').encode())
    main=output/'native_main.rs'
    main.write_text('extern crate core;\n#[path='+json.dumps(str(PRODUCT.with_name('allocation.rs')))+'] mod allocation;\n#[path='+json.dumps(str(transient))+'] mod transient;\nfn main(){transient::embedding_native::native_all();}\n')
    paths=tuple(dict.fromkeys([NATIVE,FIXTURE,PRODUCT,PRODUCT.with_name('allocation.rs'),Path(__file__),*native_witness.INPUTS,main,transient]))
    before=native_witness.snapshot(paths)
    receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':{p.name:creusot.sha(p) for p in (main,transient)},'scope':SCOPE})
    witnesses=((main,'SLAB_TICKETS_NATIVE_OK'),)
    ticket=native_witness.qualify(output/'native',witnesses,paths,before)
    receipt.verify();native_witness.verify(ticket,witnesses,paths,before)
    creusot.require(checkout==run_receipt.checkout(ROOT),'Slab native checkout changed')
    print('NATIVE_PASS',output,flush=True)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action',choices=('positive',*CONTROLS,'native','all'),nargs='?',default='positive')
    parser.add_argument('--translate-only', action='store_true')
    args = parser.parse_args(argv)
    with (creusot.TEMP / '.slab-tickets.lock').open('w') as lock:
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
        print('Slab tickets refused:', error, file=sys.stderr); sys.exit(1)
