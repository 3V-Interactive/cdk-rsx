#!/usr/bin/env python3
"""Check Rechain recording and replay on the same nested typed Store dispatch."""
import argparse
import json
from pathlib import Path
import tomllib

import kani
import rechain_admission as admission
import source_kani
import typed_dispatch as typed
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/logged-transfer'
REACTOR = admission.RECHAIN.parents[1] / 'cdk-rsx-reactor/src/error.rs'
MANIFEST = Path(__file__).with_suffix('.toml')
SOURCES = (Path(typed.__file__), typed.MANIFEST, Path(admission.__file__), admission.MANIFEST, REACTOR)
COMPONENT = 'logged-transfer'
SCOPE = ('Native64 one recorded transfer through two independent typed Store cells, '
         'public projected retained record, listener, fresh Store query and replay on '
         'local Account copies. Symbolic u64 balances, tags and amount, hook refusal and byte limit. '
         'Supplied Global boxes, healthy Store directory, projected chain, payload and header. '
         'Excludes stable persistence, actual Wire, hashing, IC rollback, Wasm and arbitrary history.')
MARKER = 'the exact record and both typed owners agree with the transfer and its replay'
CONTROLS = {
    'payload-negative': ('logged.rs', 'payload: record.bytes,',
                         'payload: { let mut bytes = record.bytes; bytes[7] ^= 128; bytes },'),
    'refusal-negative': ('logged.rs', 'return Ok(Err(DispatchError::Rechain(LibraryError::StorageFull)));',
                         'reducers.commit(plan, &CommitToken { chain: id, block: block_id })?; '
                         'return Ok(Err(DispatchError::Rechain(LibraryError::StorageFull)));'),
    'credit-negative': ('accounts.rs', 'owner.balance = change.next_balance;',
                        'owner.balance = owner.balance.min(change.next_balance);'),
}
SUITES = {s: {'logged::transfer_commit'} for s in ('proof', *CONTROLS)}


def harness_seconds(suite):
    # This control deliberately commits on the refusal path, so CBMC also
    # follows both owner writes and checks the retained frame on that path.
    return 420 if suite == 'refusal-negative' else 300


def inputs():
    return tuple(dict.fromkeys((Path(__file__), MANIFEST, *SOURCES, *typed.inputs(), *admission.inputs(),
                                *sorted(PROOFS.glob('*.rs')))))


def stage(suite):
    kani.require(suite in SUITES, 'Unknown logged transfer suite')
    once = admission.pure.replace_once
    files = typed.staged_sources('proof')
    chain = admission.stage('proof')
    for shared in ('reducer.rs', 'binding/transition.rs'):
        kani.require(files[shared] == chain[shared], 'Store selection differs between dispatchers')
    # Keep the actual Store, authority and Reactor error conversion. Only the
    # logged tree may commit through the dispatcher. Replay is a local call.
    files['cdk_rsx_reactor.rs'] = REACTOR.read_bytes()
    files['history.rs'] = chain['history.rs'] + b'\nuse crate::cdk_rsx_reactor;\n'
    files['main.rs'] = once(files['main.rs'].decode(),
        'include!(' + json.dumps(str(typed.PROOFS / 'cases.rs')) + ');',
        'extern crate self as cdk_rsx_store;\nmod cdk_rsx_reactor;\nmod history;\nmod logged;\n'
        'use logged::{block, Chain, Saved};').encode()
    for item in ('memory_items.rs', 'block_items.rs'):
        files[item] = chain[item]

    # Reuse the retained carrier and the complete selected Rechain algorithms.
    # Leave out the other harness's ordinary RefCell owner and two-byte chain.
    source = chain['main.rs'].decode()
    context = (admission.PROOFS / 'context.rs').read_text()
    kani.require(source.count(context) == 1, 'Expected one Rechain carrier')
    source = source[source.index(context):]
    context8 = once(context, complete_item(context, 'impl Chain for Transfers {'))
    context8 = once(context8, complete_item(context, 'fn send('))
    context8 = once(context8, 'bytes: [u8; 2]', 'bytes: [u8; 8]')
    kani.require(context8.count('pub payload: [u8; 2]') == 2, 'Expected Block and StoredBlock payloads')
    context8 = context8.replace('pub payload: [u8; 2]', 'pub payload: [u8; 8]')
    context8 = once(once(context8, '8 + 2 + 32', '8 + 8 + 32'), 'max_payload_bytes: 2', 'max_payload_bytes: 8')
    context8 = once(once(context8, 'mod block {', 'pub(crate) mod block {'),
                    'struct Saved {', 'pub(crate) struct Saved {')
    context8 = once(context8, 'mod memory {', 'mod memory { use crate::cdk_rsx_reactor;')
    kani.require(context8.count('Error::Borrowed') == 2, 'Unexpected chain borrow errors')
    context8 = context8.replace('Error::Borrowed', 'Error::Memory(crate::Error::Borrowed)')
    source = once(source, context, context8)
    source = once(source, 'include!(' + json.dumps(str(admission.PROOFS / 'cases.rs')) + ');\nfn main() {}',
                  'include!(' + json.dumps(str(PROOFS / 'cases.rs')) + ');')
    imports = ('use crate::{history::{CommitToken, Commit, recorded}, cdk_rsx_reactor::{Error, Result}};\n'
               'use std::cell::{Ref, RefCell, RefMut};\n')
    files['logged.rs'] = (imports + source).encode()
    if suite in CONTROLS:
        filename, old, new = CONTROLS[suite]
        files[filename] = once(files[filename].decode(), old, new).encode()
    return files


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    kani.require(manifest['sources'] == source_kani.snapshot(SOURCES), 'Logged transfer source changed')
    typed.audit_source()
    admission.audit_source()
    authored = (*PROOFS.glob('*.rs'), typed.CARRIER, typed.SUPPORT, typed.PROOFS / 'accounts.rs',
                admission.PROOFS / 'context.rs')
    kani.require(manifest['files'] == typed.hashes(authored, PROOFS.parent), 'Logged transfer fixture changed')
    kani.require(set(manifest['suites']) == {COMPONENT + '-' + s for s in SUITES},
                 'Logged transfer suite inventory changed')
    for suite, harnesses in SUITES.items():
        stage(suite)
        inventory = kani.kani_obligations.required(COMPONENT + '-' + suite, harnesses, manifest=manifest)
        for rows in inventory.values():
            kani.require(sum(item.category == 'cover' for item in rows) == 7, 'Missing logged transfer witness')
            marker = kani.kani_obligations.normalized(json.dumps(MARKER))
            kani.require(sum(item.description == marker and item.category == 'assertion' for item in rows) == 1,
                         'Missing joint transfer claim')
    return manifest


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*SUITES, 'all'))
    action = parser.parse_args().suite
    for suite in SUITES if action == 'all' else [action]:
        source_kani.run(COMPONENT, suite, SUITES[suite], scope=SCOPE, inputs=inputs, audit=audit_source,
                        stage=stage, negative=MARKER if suite in CONTROLS else None,
                        cbmc_args=admission.CBMC, seconds=harness_seconds(suite))
