#!/usr/bin/env python3
"""Check Rechain dispatch, retained writes, readback and replay over a bounded chain."""
import argparse
import json
from pathlib import Path
import tomllib

import kani
import rechain_pure as pure
import source_kani
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/rechain-admission'
MANIFEST = Path(__file__).with_suffix('.toml')
RECHAIN = pure.SDK / 'cdk-rsx-rechain/src'
FIXTURE = pure.PROOFS / 'fixture.rs'
LIB = RECHAIN / 'lib.rs'
BLOCK = RECHAIN / 'block.rs'
MEMORY = RECHAIN / 'memory/mod.rs'
STATE = RECHAIN / 'memory/v1.rs'
SETTINGS = RECHAIN / 'settings.rs'
PRODUCTS = (LIB, BLOCK, MEMORY, STATE, SETTINGS, *(pure.SDK / p for p in pure.SOURCES.values()))
CONTROLS = {
    'size-negative': ('header.len() + block.payload.len() + 32', 'header.len() + block.payload.len() + 31'),
    'append-negative': ('state.history.push_back(memory::save_block(header, block));', 'drop((header, block));'),
    'payload-negative': ('payload: record.bytes,', 'payload: [record.bytes[1], record.bytes[0]],'),
    'sequence-negative': ('.next = next;', '.next = block_id;'),
}
SUITES = {'proof': {'two_dispatches', 'disabled', 'boundary'},
          **{suite: {'boundary'} for suite in CONTROLS}}
MARKER = 'only an admitted transformed action may advance its owner and history together'
SCOPE = ('Native64 production Rechain dispatch, Store reducer and recorded adapter on RefCell owners. '
         'One public retained chain of at most two records or disabled logging, projected fixed-width header, '
         'payload, parent link and two slots. No real Wire, hashing, storage backend, IC, Wasm or general replay theorem.')
CBMC = ('--unwindset', 'memcmp.0:36')


def inputs():
    return tuple(dict.fromkeys([Path(__file__), MANIFEST, *PRODUCTS, *sorted(PROOFS.glob('*.rs')),
                                FIXTURE, Path(pure.__file__), pure.MANIFEST, *source_kani.INPUTS]))


def select(source, *items):
    return '\n'.join(complete_item(source, name) for name in items)


def line(source, prefix):
    matches = [s for s in source.splitlines() if s.startswith(prefix)]
    kani.require(len(matches) == 1, 'Expected one declaration: ' + prefix)
    return matches[0]


def stage(suite):
    kani.require(suite in SUITES, 'Unknown Rechain admission suite')
    files = pure.staged_sources('proof')
    lib, block, state, memory, settings = (f.read_text() for f in (LIB, BLOCK, STATE, MEMORY, SETTINGS))
    # Reuse the audited pure reducer bindings, removing only the Chain
    # declarations for the fixture with a record hook and richer errors.
    fixture = FIXTURE.read_text()
    fixture = pure.replace_once(fixture, complete_item(fixture, 'pub trait Chain {'))
    fixture = pure.replace_once(fixture, complete_item(fixture, 'impl Chain for Transfers {'))
    fixture = pure.replace_once(fixture, '    Borrowed,', "    Borrowed, Overflow, InvalidInput(&'static str),")
    derived = '#[derive(PartialEq, Eq)]\n'
    copied = '#[derive(Clone, Copy, PartialEq, Eq)]\n'
    dispatch = complete_item(lib, 'pub fn dispatch<C: Chain, R:')
    if suite in CONTROLS:
        dispatch = pure.replace_once(dispatch, *CONTROLS[suite])
    main = '\n'.join((
        fixture, (PROOFS / 'context.rs').read_text(),
        copied + complete_item(settings, 'pub enum CommitmentMode {'),
        copied + complete_item(settings, 'pub struct Limits {'),
        'mod settings { ' + line(settings, 'pub const MAX_READ_POLICY_BYTES:') + ' }',
        derived + complete_item(lib, 'pub enum LibraryError {'),
        derived + complete_item(lib, 'pub enum DispatchError<E> {'),
        '#[derive(Clone, Copy, Default)]', select(state, 'pub struct ParentHash {', 'impl ParentHash {'),
        complete_item(lib, 'fn record_time('),
        'impl View {', select(lib, 'fn count(&self, id: u8,', "fn record<'s>("), dispatch, '}',
        'include!(' + json.dumps(str(PROOFS / 'cases.rs')) + ');', 'fn main() {}\n'))
    files['main.rs'] = main.encode()
    files['block_items.rs'] = '\n'.join((line(block, 'pub const RECORD_FORMAT:'),
        complete_item(block, 'pub fn validate_parts('), 'impl Block {',
        complete_item(block, 'pub fn validate(&self)'), '}')).encode()
    files['memory_items.rs'] = select(memory, 'pub(crate) fn save_block(',
        'pub(crate) fn load(', 'pub(crate) fn stored_bytes(').encode()
    return files


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    kani.require(manifest['sdk'] == source_kani.snapshot(PRODUCTS), 'Rechain dispatch source drift')
    files = {f.relative_to(PROOFS.parent).as_posix(): kani.sha(f)
             for f in [FIXTURE, *PROOFS.glob('*.rs')]}
    kani.require(manifest['files'] == files, 'Rechain dispatch fixture drift')
    kani.require(set(manifest['suites']) == {'rechain-admission-' + s for s in SUITES},
                 'Rechain dispatch suite drift')
    for suite, harnesses in SUITES.items():
        stage(suite)
        inventory = kani.kani_obligations.required('rechain-admission-' + suite, harnesses, manifest=manifest)
        for rows in inventory.values():
            kani.require(any(item.category == 'cover' for item in rows), 'Missing dispatch cover')
            if suite in CONTROLS:
                marker = kani.kani_obligations.normalized(json.dumps(MARKER))
                kani.require(sum(item.description == marker and item.category == 'assertion' for item in rows) == 1,
                             'Missing designated dispatch control assertion')
    return manifest


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*SUITES, 'all'))
    action = parser.parse_args().suite
    for suite in SUITES if action == 'all' else [action]:
        source_kani.run('rechain-admission', suite, SUITES[suite], scope=SCOPE, inputs=inputs,
                        audit=audit_source, stage=stage, negative=MARKER if suite in CONTROLS else None,
                        cbmc_args=CBMC, seconds=120)
