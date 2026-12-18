#!/usr/bin/env python3
"""Check Takt retry decisions through actual node commit and ready queue publication."""
import argparse
from collections import Counter
import json
from pathlib import Path
import tomllib

import kani
import source_kani
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/takt-persistence'
MANIFEST = Path(__file__).with_suffix('.toml')
TAKT = ROOT / 'cdk-rsx/crates/cdk-rsx-takt/src'
ENGINE, MEMORY, TYPES, COMMIT, TABLE, READY = PRODUCTS = tuple(
    TAKT / p for p in ('engine.rs', 'memory/v1.rs', 'types.rs', 'engine/commit.rs', 'memory/node_table.rs', 'ready.rs'))
COMPONENT = 'takt-persistence'
SCOPE = ('Native64, one running execution, two blocked rows with eight argument bytes each, '
         'one prior ready item. Actual resume and retry_execution through existing row commit and '
         'inline/spilled queue flush. Projected state, successful RefCell access, fixed two-slot storage, std deques, '
         'value payloads, notification sink. No Nyxus allocator, Store, scheduler, ABI, IC or Wasm guarantee.')
SUITES = {'resume': {'resume_first', 'resume_last'}, 'batch': {'batch_saved'},
          'task-negative': {'resume_first'}, 'work-negative': {'resume_last'},
          'request-negative': {'resume_last'}, 'duplicate-negative': {'resume_first'},
          'refusal-negative': {'batch_saved'}}
NEGATIVES = {
    'task-negative': 'exact saved rows including every task field and request byte',
    'request-negative': 'exact saved rows including every task field and request byte',
    'work-negative': 'exact ready identities preserve the older work and FIFO order',
    'duplicate-negative': 'exact ready identities preserve the older work and FIFO order',
    'refusal-negative': 'exact saved rows including every task field and request byte',
}
SECONDS = 150
# This pinned toolchain implements generic swap of a projected Task with
# eight-byte chunks. Give only that loop and byte comparison larger bounds.
SWAP = ('_RINvNvNtCs8xvirJzNMvV_4core3ptr25swap_nonoverlapping_bytes'
        '26swap_nonoverlapping_chunksKj8_ECscrgiVT8UQOZ_6object.0')
CBMC = ('--unwindset', f'memcmp.0:65,{SWAP}:40')


def inputs():
    return (Path(__file__), MANIFEST, *PRODUCTS, *sorted(PROOFS.glob('*.rs')), *source_kani.INPUTS)


def once(source, old, new):
    kani.require(source.count(old) == 1, 'Missing or ambiguous Takt staging anchor: ' + old)
    return source.replace(old, new)


def items(source, names):
    return '\n'.join(complete_item(source, name) for name in names)


def rows():
    memory = MEMORY.read_text()
    declarations = [
        '#[repr(C, u8)]\n#[derive(Clone, Copy, Default, PartialEq, Eq)]\n'
        + complete_item(memory, 'pub(crate) enum StoredOption<T>'),
        items(memory, ('impl<T> StoredOption<T> {', 'impl<T> From<Option<T>> for StoredOption<T> {',
                       'impl<T> From<StoredOption<T>> for Option<T> {')),
        '#[derive(Clone, Copy, PartialEq, Eq)]\n' + complete_item(TYPES.read_text(), 'pub enum Problem {'),
    ]
    for name in ('pub struct Key {', 'pub enum Safety {', 'pub enum BlockReason {', 'pub enum Transport {',
                 'pub enum Priority {', 'pub struct ExternalAddress {', 'pub(crate) struct Work {',
                 'pub(crate) struct WakeKey {', 'pub(crate) struct Parent {'):
        declarations.append('#[derive(Clone, Copy, PartialEq, Eq)]\n' + complete_item(memory, name))
    for name in ('pub enum Failure<E>', 'pub enum Phase {', 'pub(crate) enum SharedOutcome<',
                 'pub(crate) enum SharedStatus<', 'pub(crate) struct SavedRequest {',
                 'pub(crate) struct Task<', 'pub(crate) struct Node<'):
        tag = '#[repr(C, u8)]\n' if 'enum ' in name else ''
        declarations.append(tag + '#[derive(Clone, Copy, PartialEq, Eq)]\n' + complete_item(memory, name))
    return '\n'.join(declarations)


def stage(suite):
    kani.require(suite in SUITES, 'Unknown Takt persistence suite')
    engine = items(ENGINE.read_text(), (
        'fn execution(&self, id:', 'fn node_entry(', 'fn key(namespace:', 'fn work(e:',
        'fn replay_allowed(', 'fn locate_visit(', 'fn retry_candidate(',
        'fn save_node(', 'fn changed(&self)', 'fn queue(e:', 'fn flush(&self,',
        'fn resume_node(', 'pub fn resume(', 'pub fn retry_execution('))
    commit = complete_item(COMMIT.read_text(), 'pub(super) fn node<')
    if suite == 'task-negative':
        commit = once(commit, 'swap(&mut saved.task, task);', '')
    elif suite == 'request-negative':
        line = 'swap(&mut saved.task, task);'
        commit = once(commit, line, line + '\n    saved.task.as_mut().unwrap().request.as_mut().unwrap().args[7] ^= 1;')
    elif suite == 'work-negative':
        work = complete_item(engine, 'fn work(e:')
        engine = once(engine, work, once(work, 'node: n.id,', 'node: n.id ^ 1,'))
    elif suite == 'duplicate-negative':
        engine = once(engine, 'state.ready.push_back(work);', 'state.ready.push_back(work); state.ready.push_back(work);')
    elif suite == 'refusal-negative':
        line = 'if let Err(p) = self.retry_candidate(&e, n, key, now) {'
        engine = once(engine, line, line + '\n                e.nodes.rows.borrow_mut().entries[0].queued = true;')
    source = (PROOFS / 'carrier.rs').read_text()
    fragments = dict(ROWS=rows(), ENGINE=engine, COMMIT=commit,
                     TABLE=complete_item(MEMORY.read_text(), 'pub(crate) struct NodeTable<'),
                     LOOKUP=items(TABLE.read_text(), ('pub(crate) fn get(', 'pub(crate) fn get_mut(',
                                                      'pub(crate) fn values(', 'pub(crate) fn range(')),
                     READY=items(READY.read_text(), ('pub(crate) enum ReadyQueue<T>', 'impl<T> ReadyQueue<T>')))
    for name, body in fragments.items():
        source = once(source, '// SDK_' + name, body)
    kani.require('// SDK_' not in source, 'Unfilled Takt persistence source anchor')
    source += '\ninclude!(' + json.dumps(str(PROOFS / 'cases.rs')) + ');\nfn main() {}\n'
    return {'main.rs': source.encode()}


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    kani.require(manifest['products'] == source_kani.snapshot(PRODUCTS), 'Takt persistence production source changed')
    kani.require(manifest['files'] == {str(p.relative_to(PROOFS.parent)): kani.sha(p)
                                      for p in PROOFS.glob('*.rs')}, 'Takt persistence fixture changed')
    kani.require(set(manifest['suites']) == {COMPONENT + '-' + s for s in SUITES},
                 'Takt persistence suite inventory changed')
    for suite, harnesses in SUITES.items():
        stage(suite)
        inventory = kani.kani_obligations.required(COMPONENT + '-' + suite, harnesses, manifest=manifest)
        for harness, obligations in inventory.items():
            counts = Counter(item.category for item in obligations)
            kani.require(counts == {'assertion': 5, 'cover': 2 if harness == 'batch_saved' else 7},
                         f'Changed Takt persistence obligations in {suite}/{harness}')
            if suite in NEGATIVES:
                marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
                kani.require(sum(item.description == marker and item.category == 'assertion'
                                 for item in obligations) == 1, 'Missing designated persistence control')
    return manifest


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', *SUITES))
    selected = parser.parse_args().suite
    for name in SUITES if selected == 'all' else [selected]:
        source_kani.run(COMPONENT, name, SUITES[name], scope=SCOPE, inputs=inputs, audit=audit_source,
                        stage=stage, negative=NEGATIVES.get(name), cbmc_args=CBMC, seconds=SECONDS)
