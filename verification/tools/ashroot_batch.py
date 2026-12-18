#!/usr/bin/env python3
"""Bind Ashroot check_inserts to ordered per-row commit on a finite schema."""
import argparse
import json
from pathlib import Path
import sys
import tomllib

import ashroot_integrity as scalar
import kani
import source_kani
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/ashroot-batch'
MANIFEST = Path(__file__).with_suffix('.toml')
CONTRACTS = scalar.PROOFS / 'contracts.rs'
NATIVE = scalar.ASHROOT / 'src/backend/native.rs'
ADMISSION = scalar.ASHROOT / 'src/check_inserts.rs'
SDK = (*scalar.SOURCES.values(), NATIVE, ADMISSION, scalar.ASHROOT / 'build.rs')
SCOPE = ("Native64, up to two stable ordered inserts in a coherent three-ID schema with sparse u8 unique and "
         "self or external foreign index. Actual selected check_inserts, Cons/Nil/Unique/Foreign batch checks, "
         "mutate_locked, native edit_with and scalar index commit. Supplied fault-free access, array rows and "
         "indexes, exclusive Entry slots and two-key scratch sets/maps. No actual backend collections, physical "
         "admission, arbitrary schema, owning payload, concurrent, trap, IC or Wasm guarantee.")
SUITES = {
    'proof': {'empty', 'self_single', 'external_single', 'self_foreign', 'native_entry'},
    'unique-negative': {'missing_unique'}, 'limit-negative': {'reject_legal'},
    'input-negative': {'stale_input'}, 'order-negative': {'reverse_parent'},
    'index-negative': {'skip_index'},
}
NEGATIVES = {
    'unique-negative': 'NEGATIVE_BATCH_UNIQUE', 'limit-negative': 'NEGATIVE_BATCH_LIMIT',
    'input-negative': 'NEGATIVE_BATCH_CHANGED_INPUT', 'order-negative': 'NEGATIVE_BATCH_REVERSE_PARENT',
    'index-negative': 'NEGATIVE_BATCH_INDEX',
}


def once(text, old, new):
    kani.require(text.count(old) == 1, 'Missing or ambiguous batch specialization: ' + old)
    return text.replace(old, new)


def batch_index(index):
    """Specialize Unique, default Foreign and Cons/Nil implementations exactly as in scalar."""
    unique = scalar.unique_macro(index)
    foreign = complete_item(index, 'pub unsafe trait Definition<S: TableSpec>')
    cons = complete_item(index, 'impl<S, H, T> IndexChain<S> for Cons<H, T>')
    nil = complete_item(index, 'impl<S: TableSpec> IndexChain<S> for Nil {')

    def pair(src):
        return complete_item(src, 'fn prepare_batch(') + complete_item(src, 'fn validate_batch(')

    parts = []
    for name, source in [('Unique', unique), ('Foreign', foreign), ('Nil', nil),
                         ('Pair', cons), ('ForeignTail', cons)]:
        code = pair(source).replace('S::Key', 'u8').replace('S::Row', 'Row')
        code = code.replace('std::collections::BTreeSet<u8>', 'Ids')
        if name in ('Pair', 'ForeignTail'):
            head, tail, state, delta = (
                ('Unique', 'ForeignTail::<SELF>', 'IndexState', 'Delta') if name == 'Pair' else
                ('Foreign::<SELF>', 'Nil', '(Ordered,())', '(Change<u8>,())'))
            code = scalar.replace(code, [('H::', head + '::'), ('T::', tail + '::'),
                                         ('Self::State', state), ('Self::Delta', delta)])
        if name in ('Unique', 'Foreign'):
            code = scalar.replace(code, [('Self::Storage', 'Ordered'), ('Self::Delta', 'Change<u8>')])
        if name == 'Unique':
            code = scalar.replace(code, [('$unique', 'true'), ('P::Position::INDEX', 'ScorePosition::INDEX'),
                                         ('project::<S, P>', 'project::<Score>'),
                                         ('std::collections::BTreeMap::new()', 'Scratch::default()')])
        owner = name if name in ('Unique', 'Nil') else '<const SELF: bool> ' + name + '<SELF>'
        parts.append('impl ' + owner + ' {' + code + '}\n')
    return ''.join(parts)


def protocol(db, admission, native, scalar_protocol):
    edit = complete_item(native, "fn edit_with<'a, I: PrimaryKey, T>(")
    edit = scalar.replace(edit, [("fn edit_with<'a, I: PrimaryKey, T>(", 'fn edit_with<T>('),
                                 ('Self::Rows<I>', '[Option<Row>;N]'), ('key: I', 'key: u8'),
                                 ("Self::Input<'a>", 'Self'),
                                 ('use std::collections::btree_map::Entry;', 'use crate::Entry;')])
    body = scalar.body(admission, 'pub fn check_inserts<S: TableIn<D>>(')
    body = scalar.replace(body, [('self.read::<S, _>', 'self.read'),
                                 ('std::collections::BTreeSet::new()', 'Ids::default()'),
                                 ('S::Row::', 'Row::'), ('S::validate', 'validate'),
                                 ('S::Position::INDEX', 'TABLE'), ('Child::<D>::', 'Child::'),
                                 ('S::Indexes::', 'Pair::<SELF>::')])
    insert = scalar.body(db, "pub fn insert<'a, S>(")
    insert = once(insert, 'self.mutate::<S>(scope, id, WriteMode::Insert, false, |_| Ok(input))',
                  'self.mutate_locked(scope, id, WriteMode::Insert, false, |_| Ok(input), gate, &mut Context)')
    scalar_protocol = once(scalar_protocol, complete_item(scalar_protocol, 'fn edit_with<T>('), edit)
    return (scalar_protocol.replace("Scope<'_>", "Scope").replace("Context<'_>", "Context")
            + 'impl<const WRITE:bool,const SELF:bool> Database<WRITE,SELF> {'
            + 'fn check_inserts(&self,access:&Scope,rows:&[(u8,Row)],max_items:usize)->Result<()>' + body
            + 'fn insert(&self,scope:&Scope,id:u8,input:Row,gate:&mut RootData)->Result<()>' + insert + '}\n')


def assemble(suite):
    sources, _ = scalar.canonical()
    contracts = CONTRACTS.read_text()
    # Share the reviewed finite scalar schema and pure projections. The
    # effects in this lane support insertions only, without injected faults.
    schema = (contracts[:contracts.index('impl Ordered {')]
              + contracts[contracts.index('trait Projection {'):contracts.index('enum Fault {')])
    schema = schema[:schema.rindex('#[derive(')]
    methods = protocol(scalar.SOURCES['database.rs'].read_text(), ADMISSION.read_text(),
                       NATIVE.read_text(), sources['protocol.rs'].decode())
    index = sources['index.rs'].decode() + batch_index(scalar.SOURCES['index.rs'].read_text())
    if suite == 'unique-negative':
        index = once(index, '&& previous != id', '&& previous == id')
    if suite == 'limit-negative':
        methods = once(methods, 'if rows.len() > max_items', 'if rows.len() >= max_items')
    if suite == 'index-negative':
        index = once(index, 'Unique::commit(&mut state.0, id, delta.0);', '')
    main = ('#![allow(dead_code,unexpected_cfgs,unused_imports,unused_mut,dropping_copy_types)]\n'
            'include!("context.rs");\ninclude!("schema.rs");\n'
            + 'include!(' + json.dumps(str(PROOFS / 'effects.rs')) + ');\n'
            + 'include!("index.rs");\ninclude!("protocol.rs");\n'
            + 'include!(' + json.dumps(str(PROOFS / 'cases.rs')) + ');\nfn main(){}\n')
    return {'main.rs': main.encode(), 'context.rs': sources['context.rs'], 'schema.rs': schema.encode(),
            'protocol.rs': methods.encode(), 'index.rs': index.encode()}


def inputs():
    return (Path(__file__), MANIFEST, *SDK, Path(scalar.__file__), CONTRACTS,
            *sorted(PROOFS.glob('*.rs')), *source_kani.INPUTS)


def stage(suite):
    kani.require(suite in SUITES, 'Unknown Ashroot batch suite')
    pins = tomllib.loads(MANIFEST.read_text())
    kani.require(pins['source'] == source_kani.snapshot((*SDK, Path(scalar.__file__), CONTRACTS)),
                 'Ashroot batch source drift')
    return assemble(suite)


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    files = {path.relative_to(PROOFS.parent).as_posix(): kani.sha(path) for path in PROOFS.glob('*.rs')}
    kani.require(files == manifest['files'], 'Ashroot batch proof inventory changed')
    kani.require(set(manifest['suites']) == {'ashroot-batch-' + suite for suite in SUITES},
                 'Ashroot batch suite inventory changed')
    for suite, harnesses in SUITES.items():
        stage(suite)
        inventory = kani.kani_obligations.required('ashroot-batch-' + suite, harnesses, manifest=manifest)
        for obligations in inventory.values():
            kani.require(any(item.category == 'cover' for item in obligations), 'Missing batch witness')
            if suite in NEGATIVES:
                intended = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
                kani.require(sum(item.description == intended and item.category == 'assertion'
                                 for item in obligations) == 1, 'Missing designated Ashroot batch control')
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'audit', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    if args.suite == 'audit':
        audit_source()
        return
    for suite in SUITES if args.suite == 'all' else (args.suite,):
        source_kani.run('ashroot-batch', suite, SUITES[suite], scope=SCOPE, inputs=inputs,
                        audit=audit_source, stage=stage, negative=NEGATIVES.get(suite),
                        seconds=120 if suite == 'proof' else 90)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, ValueError, OSError, KeyError) as error:
        print('Ashroot batch refused:', error, file=sys.stderr)
        sys.exit(1)
