#!/usr/bin/env python3
"""Check small-order owning spans; slab initialization has its own frontend gate."""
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
import buddy_owner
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
PROOF = ROOT / 'verification/proofs/buddy-slab-span/owned.rs'
FIXTURE = ROOT / 'verification/proofs/allocator/shared/buddy_owner_source.rs'
NATIVE = ROOT / 'verification/proofs/buddy-slab-span/native.rs'
HEADER = PROOF.with_name('header_frontend.rs')
NAMES = ('owning_transition', 'owning_minimum_witness', 'owning_double_witness')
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
EXPECTED['acquire/owned/small_span_alignment/proof.json'] = 'vc_small_span_alignment'
CONTROLS = ('order0-origin', 'order1-origin', 'wrong-complement', 'erasure')
SCOPE = ('Native64 singleton existing-bin source-selected acquisition; ordinary Heap; orders0/1; '
         'one actual page object supplies header and MaybeUninit payload permissions; '
         'exact seven-level bitmap split and unchanged final order6 bin import; '
         'explicit native field-layout/raw-offset TCB; no fresh PageSource, typed slab or final return')


def audit(proof):
    # Same three complete native projection/offset/order6-link imports, including
    # their exact decorated contracts. No new allocator or slab assumption.
    buddy_owner.audit(proof, FIXTURE.read_text())
    creusot.require(not re.search(r'#\[[^\]]*\b(?:ignore|external_body|assume)\b|extern_spec!', proof),
                    'Unchecked small-span annotation or external specification')
    creusot.require('#[requires(order == 0usize || order == 1usize)]' in proof,
                    'Small-order owning caller scope changed')
    creusot.require('owning_minimum_witness' in proof and 'owning_double_witness' in proof,
                    'Both small-order constructed callers are required')


def mutate(proof, control):
    if control is None: return proof
    creusot.require(control in CONTROLS, 'Unknown small-span control')
    if control in ('order0-origin', 'order1-origin'):
        order = '0' if control == 'order0-origin' else '1'
        old = '    proof_assert!(image.header.live_spans == 7u16);'
        new = old + '\n    proof_assert!(order != ' + order + 'usize || result as *const u8 == (page as *const u8).offset_logic(32769));'
    elif control == 'wrong-complement':
        old = '    proof_assert!(free_complement.inner.val_unsized()@.len() == 32768 - span_bytes@);'
        new = old + '\n    proof_assert!(free_complement.inner.val_unsized()@.len() == 1);'
    else:
        old, new = ').live_spans += 1;', ').live_spans += 2;'
    creusot.require(proof.count(old) == 1, 'Small-span control anchor changed')
    return proof.replace(old, new)


def stage(output, control=None):
    # The existing canonical staging supplies only the actual source targets,
    # already-audited numeric helpers, unchanged primitive imports and PageImage.
    # Replace its complete checked owning module with this lane's checked code.
    buddy_owner.stage(output)
    proof = PROOF.read_text()
    audit(proof)
    (output / 'src/buddy_owner.rs').write_text(mutate(proof, control))
    return {str(path.relative_to(output)): creusot.sha(path)
            for path in output.rglob('*') if path.is_file()}


def run(control=None, translate_only=False):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    paths = list(dict.fromkeys([PROOF, FIXTURE, NATIVE, HEADER, buddy_owner.PROOF, Path(buddy_owner.__file__), allocator.PRODUCT, Path(__file__),
        Path(allocator.__file__), allocator.PROOF, Path(run_receipt.__file__), Path(trusted_items.__file__),
        *buddy_numeric.INPUTS, *buddy_clear_bridge.INPUTS, *global_bins.producer_inputs(), Path(global_bins.__file__), Path(creusot.__file__), Path(creusot.__file__).with_suffix('.toml'),
        Path(creusot_report.__file__), ROOT / 'verification/tools/provider_resource.py',
        ROOT / 'verification/tools/buddy_fragments.py', ROOT / 'verification/tools/bin_live_count.py',
        ROOT / 'verification/tools/kani_obligations.py', ROOT / 'verification/tools/creusot_frontend.py',
        *creusot.FRONTEND_PATCHES,
        *[creusot.PROOF_DIR / n for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]))
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}
    output = creusot.TEMP / ('buddy-slab-span-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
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
    print('Small-order span:', output, flush=True)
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
    bin_path = output / 'bin-imports.json'
    bin_bytes = json.dumps({'records':bins,'sources':bin_before,'tools':tool,'checkout':checkout}, indent=2) + '\n'
    with bin_path.open('x') as handle:
        handle.write(bin_bytes)
    def qualified():
        verify(); inventory.verify()
        creusot.require(run_receipt.regular(bin_path) and bin_path.read_text() == bin_bytes,
                        'Serialized bin producer ticket changed')
        buddy_numeric.verify(numeric, output, numeric_paths, suites=NUMERIC_SUITES)
        buddy_clear_bridge.verify(bitmap, output, bitmap_paths)
        global_bins.verify_bins(bins, bin_before, bin_sources, tool, checkout['sdk'], checkout['factory'])
    qualified()
    with (output / 'run.log').open('a') as log:
        result = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove', '-j', '4',
            'proof', '--', '--locked', '--offline'], cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    qualified(); log = (output / 'run.log').read_text()
    if control:
        main = 'owning_transition'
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
    output = creusot.TEMP / ('buddy-slab-span-native-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    transient = output / 'transient.rs'
    transient.write_bytes(allocator.PRODUCT.read_bytes() + ('\npub mod owner_native { include!(' + json.dumps(str(NATIVE)) + '); }\n').encode())
    main = output / 'native_main.rs'
    main.write_text('extern crate core;\n#[path=' + json.dumps(str(allocator.PRODUCT.with_name('allocation.rs'))) + '] mod allocation;\n#[path=' + json.dumps(str(transient)) + '] mod transient;\nfn main(){transient::owner_native::native_all();}\n')
    paths = tuple(dict.fromkeys([NATIVE, FIXTURE, allocator.PRODUCT, allocator.PRODUCT.with_name('allocation.rs'), Path(__file__), *native_witness.INPUTS, main, transient]))
    before = native_witness.snapshot(paths)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': {p.name: creusot.sha(p) for p in (main, transient)}, 'scope': SCOPE})
    witnesses = ((main, 'BUDDY_SLAB_SPAN_NATIVE_OK'),)
    ticket = native_witness.qualify(output / 'native', witnesses, paths, before)
    receipt.verify()
    native_witness.verify(ticket, witnesses, paths, before)
    creusot.require(checkout == run_receipt.checkout(ROOT), 'Owning native checkout changed')
    print('NATIVE_PASS', output, flush=True)


def header_source():
    """Select the complete unchanged write expression from actual allocate."""
    source = allocator.PRODUCT.read_text()
    allocate = complete_item(source, '    pub unsafe fn allocate(')
    start = allocate.index('                    slab.write(Slab {')
    end = allocate.index('                    });', start) + len('                    });')
    write = allocate[start:end]
    return '\n'.join(line[12:] for line in write.splitlines())


def header_frontend():
    """Attempt original initializer translation; no owning typed bridge is assumed."""
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    output = creusot.TEMP / ('buddy-slab-header-frontend-'
        + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    stage(output)
    original = header_source()
    proof = HEADER.read_text()
    target = complete_item(proof, 'unsafe fn header_initializer_probe(')
    body = target[target.index('{'):]
    raw = '{\n    unsafe {\n' + original + '\n    }\n}'
    creusot.require(body == raw, 'Header initializer selected expression differs from SDK')
    lib = output / 'src/lib.rs'
    lib.write_text(lib.read_text() + '\n#[trusted] #[constant(eval)] const NO_SLOT: u16 = u16::MAX;\n'
        + '#[trusted] unsafe fn header_initializer(slab:*mut Slab,domain:usize) ' + raw
        + '\n#[path="header_frontend.rs"] mod header_frontend;\n')
    (output / 'src/header_frontend.rs').write_text(proof)
    paths = (allocator.PRODUCT, PROOF, HEADER, FIXTURE, Path(__file__), Path(buddy_owner.__file__),
             buddy_owner.PROOF, *creusot.PROOF_FILES, *creusot.FRONTEND_PATCHES,
             Path(creusot.__file__), Path(creusot.__file__).with_suffix('.toml'), Path(run_receipt.__file__))
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in paths}
    staged = {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}
    receipt = run_receipt.write(ROOT, output, {'sources':before, 'staged':staged, 'binaries':binaries,
        'scope':'Frontend attempt only; exact selected SDK slab.write expression, not a typed ownership theorem'})
    with (output / 'run.log').open('w') as log:
        proc = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot','--erasure-check=error',
            'proof','--only=coma','-j','4','--','--locked','--offline'],cwd=output,
            env=creusot.environment(output),stdout=log,stderr=subprocess.STDOUT)
    receipt.verify()
    creusot.require(before == {str(p.relative_to(ROOT)):creusot.sha(p) for p in paths}
                    and binaries == creusot.validate_binaries(), 'Header frontend input changed')
    # A successful frontend does not prove the raw write's ownership contract.
    print('HEADER_FRONTEND_EXIT', proc.returncode, output, flush=True)
    return proc.returncode


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('positive', *CONTROLS, 'native', 'header-frontend', 'all'), nargs='?', default='positive')
    parser.add_argument('--translate-only', action='store_true')
    args = parser.parse_args()
    try:
        with creusot.cache_lease():
            creusot.require(not args.translate_only or args.action == 'positive', 'Translation-only requires positive')
            with (creusot.TEMP / '.buddy-slab-span.lock').open('w') as lock:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                if args.action == 'native':
                    native()
                elif args.action == 'header-frontend':
                    sys.exit(header_frontend())
                else:
                    for control in (None, *CONTROLS) if args.action == 'all' else (None if args.action == 'positive' else args.action,):
                        run(control, args.translate_only)
                    if args.action == 'all':
                        native()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Small-order span refused:', error, file=sys.stderr); sys.exit(1)
