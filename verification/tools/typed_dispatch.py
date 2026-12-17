#!/usr/bin/env python3
"""Run the Store dispatcher through real typed guards in two distinct scopes."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tomllib

import kani
import rechain_pure
import source_kani
import store_loans as loans
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/typed-dispatch'
STORE = loans.metadata.LIB.parent
MANIFEST = Path(__file__).with_suffix('.toml')
PREFIX = 'typed-dispatch-'
SUITES = {
    'proof': {'balances', 'conflicting_destination'},
    'reverse-negative': {'wrong_commit'},
    'omit-negative': {'wrong_commit'},
    'early-negative': {'premature_debit'},
    'loan-negative': {'leaked_counter'},
}
NEGATIVES = {
    'reverse-negative': 'NEGATIVE_CONTROL_TYPED_DISPATCH_AMOUNT',
    'omit-negative': 'NEGATIVE_CONTROL_TYPED_DISPATCH_AMOUNT',
    'early-negative': 'NEGATIVE_CONTROL_TYPED_DISPATCH_EARLY',
    'loan-negative': 'NEGATIVE_CONTROL_TYPED_DISPATCH_LOAN',
}
SCOPE = ('Native64, one unlogged nested tuple on two distinct initialized typed cells. '
         'Symbolic u64 balances, tags and amount. Separate fixed competing writer with '
         'optional same-address generation reuse. Actual Store MemoryView, ModuleRef, '
         'lease, guards, Context counter and directory operations on the Store loans '
         'carrier. Supplied Global boxes, stable routing, exclusive frame, healthy store, '
         'fixture contracts and selected metadata operations. No Nyxus allocator, '
         'actual root/Active, persistent reopen, Hylix, Wasm, history or IC rollback claim.')
ADAPTERS = (Path(loans.__file__), Path(loans.metadata.__file__), Path(rechain_pure.__file__))
SDK = (loans.metadata.LIB, loans.metadata.BACKEND, loans.metadata.SCOPE, loans.DATA, loans.CHILDREN,
       STORE / 'binding.rs', STORE / 'binding/transition.rs', STORE / 'reducer.rs')
SUPPORT = loans.PROOFS / 'kani/support.rs'
CARRIER = loans.PROOFS / 'kani/carrier.rs'


def inputs():
    return tuple(dict.fromkeys((
        Path(__file__), MANIFEST, *SDK, *ADAPTERS, SUPPORT, CARRIER, *sorted(PROOFS.glob('*.rs')),
        *source_kani.INPUTS,
    )))


def hashes(paths, base=ROOT):
    return {(ROOT / name).relative_to(base).as_posix(): digest
            for name, digest in source_kani.snapshot(paths).items()}


def staged_sources(suite):
    kani.require(suite in SUITES, 'Unknown typed dispatch suite')
    once = rechain_pure.replace_once
    context, _ = loans.context()
    # Only the supplied leaf type and constructor argument change. Keep the
    # actual guards, lookup, typed binds and concrete Box ownership intact.
    context = once(context, 'type Data=u64; type Children=(); const CONTRACT:[u8;32] = M::CONTRACT;',
                   'type Data=Account; type Children=(); const CONTRACT:[u8;32] = M::CONTRACT;')
    support = once(SUPPORT.read_text(), 'fn new(value: u64)', 'fn new(value: Account)')
    support = once(support, complete_item(support, 'fn publish_next_epoch('))
    fatal = complete_item(loans.metadata.LIB.read_text(), 'pub(crate) fn fatal(')
    main = '\n'.join((context, support, fatal, 'mod binding;', 'mod reducer;', 'include!("accounts.rs");',
                     'include!(' + json.dumps(str(PROOFS / 'cases.rs')) + ');', 'fn main() {}\n'))
    # Omit the actor/service traits ahead of Memory and the Hylix expansion.
    binding = (STORE / 'binding.rs').read_text()
    binding = once(binding, binding[binding.index('mod actor_type {'):binding.index('pub struct Memory<')])
    transition = (STORE / 'binding/transition.rs').read_text()
    transition = once(once(transition, 'Scope, hylix};', 'Scope};'), 'owners!(hylix, HylixData, Read);')
    accounts = (PROOFS / 'accounts.rs').read_text()
    if suite == 'reverse-negative':
        accounts = once(once(accounts, 'pure(from, debit', 'pure(to, debit'), 'pure(to, credit', 'pure(from, credit')
    elif suite == 'omit-negative':
        accounts = once(accounts, 'pure(to, credit, install)', 'pure(to, credit, |_, _| {})')
    elif suite == 'early-negative':
        accounts = once(accounts, 'reducer::dispatch(&amount, &(source, (destination,)))',
                        'match reducer::dispatch(&amount, &source)? { Ok(()) => '
                        'reducer::dispatch(&amount, &destination), Err(e) => Ok(Err(e)) }')
    elif suite == 'loan-negative':
        drop = complete_item(main, "impl<T> Drop for DataMut<'_, T>")
        main = once(main, drop, once(drop, 'self.cx.unloan();'))
    return {'main.rs': main.encode(), 'accounts.rs': accounts.encode(), 'binding.rs': binding.encode(),
            'binding/transition.rs': transition.encode(), 'reducer.rs': (STORE / 'reducer.rs').read_bytes()}


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    kani.require(hashes((*SDK, *ADAPTERS)) == manifest['source'], 'Typed dispatch source changed since review')
    files = hashes((*PROOFS.glob('*.rs'), SUPPORT, CARRIER), PROOFS.parent)
    kani.require(files == manifest['files'], 'Typed dispatch proof inventory changed')
    kani.require(set(manifest['suites']) == {PREFIX + suite for suite in SUITES}, 'Typed dispatch suite drift')
    for suite, harnesses in SUITES.items():
        staged_sources(suite)
        inventory = kani.kani_obligations.required(PREFIX + suite, harnesses, manifest=manifest)
        for rows in inventory.values():
            kani.require(any(item.category == 'cover' for item in rows), 'Missing typed dispatch witness')
            if suite in NEGATIVES:
                marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
                kani.require(sum(item.description == marker and item.category == 'assertion' for item in rows) == 1,
                             'Missing designated typed dispatch failure')
    return manifest


def run(suite):
    source_kani.run('typed-dispatch', suite, SUITES[suite], scope=SCOPE, inputs=inputs, audit=audit_source,
                    stage=staged_sources, negative=NEGATIVES.get(suite), cbmc_args=('--unwindset', 'memcmp.0:36'),
                    seconds=150 if suite == 'proof' else 90)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    for suite in SUITES if args.suite == 'all' else (args.suite,):
        run(suite)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, ValueError, OSError, KeyError, subprocess.CalledProcessError) as error:
        print('Typed dispatch refused:', error, file=sys.stderr)
        sys.exit(1)
