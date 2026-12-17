#!/usr/bin/env python3
"""Check generation fencing after physical Nyxus slab and Store slot reuse."""
import argparse
import json
from pathlib import Path
import tomllib

import kani
import source_kani
import store_loans
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/nyxus-lifecycle'
MANIFEST = Path(__file__).with_suffix('.toml')
STORE = store_loans.metadata
ALLOCATOR = store_loans.DATA.with_name('allocator.rs')
TRANSIENT = kani.PLATFORM / 'transient.rs'
ALLOCATION = kani.PLATFORM / 'allocation.rs'
PRODUCTS = (STORE.BACKEND, STORE.LIB, STORE.SCOPE, store_loans.CHILDREN,
            store_loans.DATA, ALLOCATOR, TRANSIENT, ALLOCATION)
SUITES = {'retire': 'released_slot', 'reuse': 'same_address', 'joined': 'joined',
          'generation-negative': 'same_address', 'slot-negative': 'released_slot',
          'reissue-negative': 'joined'}
NEGATIVES = {'generation-negative': 'old generation is stale before touching the busy replacement',
             'slot-negative': 'free-list head names the retired physical slot',
             'reissue-negative': 'reissue advances generation and rejects stale access while the replacement is busy'}
PREFIX = 'nyxus-lifecycle-'
SCOPE = ('Native64 class 1 mixed-band Nyxus slab, one supplied 256-byte span with a live sentinel, '
         'Store u64 retirement and reissue on one span plus separate checks of the vacant state. Private heap entry, '
         'healthy Store with Global directory and no destructor registry. Excludes real provider, '
         'full frame drain, trees, alias-model, retained ABI, Wasm, KEEP and IC guarantees.')


def inputs():
    return (Path(__file__), MANIFEST, *PRODUCTS, *sorted(PROOFS.glob('*.rs')),
            Path(store_loans.__file__), Path(STORE.__file__), *source_kani.INPUTS)


def once(code, old, new):
    kani.require(code.count(old) == 1, 'Nyxus lifecycle selection changed: ' + old[:60])
    return code.replace(old, new)


def include(path):
    return 'include!(' + json.dumps(str(path)) + ');'


def store(suite):
    code, _ = store_loans.context()
    source = STORE.SCOPE.read_text()
    backend = STORE.BACKEND.read_text()
    # Keep Global for directory slots. Cell allocation and destruction now
    # both refer to the selected Nyxus allocator instead.
    code = once(code, 'use std::alloc::Global as Nyxus;', 'use nyxus::Nyxus;')
    code = once(code, 'Vec<Slot, Nyxus>', 'Vec<Slot, std::alloc::Global>')
    code = once(code, 'Vec::new_in(Nyxus)', 'Vec::new_in(std::alloc::Global)')
    # Neither a native Store drop nor a destructor registry lookup occurs.
    # Retain exact directory accesses, identities and typed release dispatch.
    insert = once(complete_item(backend, 'pub(crate) fn insert<M: ModuleMemory>'),
                  'self.register_destructor::<M>(id);', '')
    if suite == 'reissue-negative':
        # A fresh slot still gets generation one. Reusing the freed slot
        # now gives it that same generation, despite an intact resolver.
        insert = once(insert, '.checked_add(1)', '.checked_add(u64::from(d.free_head == 0))')
    remove = once(complete_item(backend, 'pub(crate) fn remove('),
                  '#[cfg(not(target_family = "wasm"))]\n        self.core.destructors.borrow_mut().remove(&id.slot);', '')
    code += '\nimpl Store {\n' + insert + '\n' + remove + '\n}\n'
    code = once(code, 'mod backend { pub(crate) use super::CONVERTING; }',
                'mod backend { use super::*; use std::boxed::Box as NativeBox;\n'
                'pub(crate) use super::{CONVERTING, DETACHED};\n'
                + complete_item(backend, 'pub(crate) unsafe fn destroy<M: ModuleMemory>') + '\n}')
    code += complete_item(STORE.LIB.read_text(), 'pub(crate) fn fatal(')
    scope = '\n'.join(complete_item(source, signature) for signature in (
        'pub struct Detached<', "impl<M: ModuleMemory> Detached<'_, M>", 'fn release<M: ModuleMemory>'))
    scope += "\nimpl<'s> Scope<'s> {\n" + complete_item(source, 'pub fn create<M: ModuleMemory>') + '\n}'
    code = once(code, include(store_loans.PROOFS / 'kani/carrier.rs'),
                scope + '\n' + include(PROOFS / 'frame.rs'))
    if suite == 'generation-negative':
        resolve = complete_item(backend, 'pub(crate) fn resolve_bound(')
        code = once(code, resolve, once(resolve, 'slot.generation != id.generation || ', ''))
    return code


def nyxus():
    source = ALLOCATOR.read_text()
    decl = store_loans.line(source, 'pub struct Nyxus;')
    methods = complete_item(source, 'unsafe impl Allocator for Nyxus')
    return ('mod nyxus { use std::{alloc::{AllocError, Allocator, Layout},ptr::NonNull};\n'
            'use crate::transient as backend;\n' + decl + '\n' + complete_item(source, 'fn slice(')
            + '\nunsafe impl Allocator for Nyxus {\n'
            + complete_item(methods, 'fn allocate(') + '\n'
            + complete_item(methods, 'unsafe fn deallocate(') + '\n}\n}\n')


def sources(suite):
    kani.require(suite in SUITES, 'Unknown Nyxus lifecycle suite')
    transient = TRANSIENT.read_text()
    # This trace starts with a nonempty partial slab. Reaching either
    # page transition would contradict the claim and must fail the proof.
    for method in ('acquire_span', 'release_span'):
        body = complete_item(transient, 'unsafe fn ' + method + '(')
        transient = once(transient, body, body.partition('{')[0] + '{ panic!("unexpected span transfer"); }')
    if suite == 'slot-negative':
        transient = once(transient, '(*slab).free = index as u16;',
                         '(*slab).free = (index - 1) as u16;')
    main = (store(suite) + '\nmod allocation; mod transient;\n' + nyxus()
            + include(PROOFS / 'cases.rs') + '\nfn main() {}\n')
    return {'main.rs': main.encode(), 'allocation.rs': ALLOCATION.read_bytes(),
            'transient.rs': (transient + '\n' + include(PROOFS / 'slab.rs')).encode()}


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    kani.require(manifest['products'] == {str(p.relative_to(ROOT)): kani.sha(p) for p in PRODUCTS},
                 'Nyxus lifecycle production source changed')
    kani.require(manifest['files'] == {str(p.relative_to(PROOFS.parent)): kani.sha(p)
                                      for p in PROOFS.glob('*.rs')}, 'Nyxus lifecycle fixture changed')
    kani.require(set(manifest['suites']) == {PREFIX + suite for suite in SUITES},
                 'Nyxus lifecycle suite inventory changed')
    for suite, harness in SUITES.items():
        sources(suite)
        obligations = kani.kani_obligations.required(PREFIX + suite, {harness}, manifest=manifest)[harness]
        if suite in NEGATIVES:
            marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
            kani.require(sum(o.description == marker and o.category == 'assertion' for o in obligations) == 1,
                         'Missing designated lifecycle assertion')
        else:
            kani.require(any(o.category == 'cover' for o in obligations), 'Missing reuse cover')
    return manifest


def run(suite):
    source_kani.run('nyxus-lifecycle', suite, {SUITES[suite]}, scope=SCOPE,
                    inputs=inputs, audit=audit_source, stage=sources,
                    negative=NEGATIVES.get(suite), cbmc_args=('--unwindset', 'memcmp.0:36'),
                    seconds=300 if SUITES[suite] == 'joined' else 200)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*SUITES, 'all'))
    action = parser.parse_args().suite
    for suite in SUITES if action == 'all' else [action]:
        run(suite)
