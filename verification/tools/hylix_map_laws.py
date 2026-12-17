#!/usr/bin/env python3
"""Check Hylix search and scoped u64 value edits on packed nodes."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tomllib

import kani
import source_kani
from kani import require
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/hylix-map-laws'
SDK = ROOT / 'cdk-rsx/crates'
MANIFEST = Path(__file__).with_suffix('.toml')
MAP = SDK / 'cdk-rsx-collections/src/hylix/map.rs'
GUARDS = MAP.with_name('mod.rs')
ARENA = SDK / 'cdk-rsx-engine-hylix/src/arena.rs'
CODEC = ARENA.with_name('codec.rs')
SOURCES = (MAP, GUARDS, ARENA, CODEC)
COMPONENT = 'hylix-map-laws'
SUITES = {
    'proof': {'all_ranks', 'value_plane', 'point_edit', 'right_child', 'root_offset', 'no_extra_write'},
    'leaf': {'leaf_update', 'partial_transfer'},
    'alias-negative': {'partial_transfer'},
    'child-negative': {'right_child'},
    'offset-negative': {'root_offset'},
    'neighbor-negative': {'no_extra_write'},
}
NEGATIVE = {
    'alias-negative': 'partial transfer fresh descriptor and point lookup',
    'child-negative': 'right child contains the last key',
    'offset-negative': 'root edit addresses its value',
    'neighbor-negative': 'a leaf edit writes only once',
}
SCOPE = ('Native64 Map<u64,u64>, ordered rank representatives with 0..31 live keys, '
         'arbitrary slot write geometry, one fixed 32-row split shape to the Storage write '
         'boundary or arbitrary two-key leaf edit or partial transfer with descriptor readback. '
         'Single-threaded, supplied initialized node prefixes, ordinary successful loans and '
         'normal guard drop. No allocation, structural changes, real provider, Wasm or IC claim.')


def inputs():
    return (*source_kani.INPUTS, Path(__file__), MANIFEST, *SOURCES, *sorted(PROOFS.glob('*.rs')))


def once(source, old, new):
    require(source.count(old) == 1, 'Missing or ambiguous Hylix source selection: ' + old)
    return source.replace(old, new)


def items(source, anchors):
    return '\n'.join(complete_item(source, anchor) for anchor in anchors)


def selection():
    tree, guards, arena, codec = (path.read_text() for path in SOURCES)
    # The bytes of the compile-time source policy do not enter any operation.
    block = items(arena, ['pub struct Block {', 'impl Block {', 'impl Codec for Block {'])
    block = once(block, 'cdk_rsx_source_policy::source_policy!("arena.rs")', 'CODEC_POLICY')
    carrier = complete_item(tree, 'impl<K: HylixValue, V: HylixValue> Codec for Map<K, V>')
    carrier = once(carrier, 'cdk_rsx_source_policy::source_policy!("mod.rs", "map.rs", "map_build.rs")',
                   'CODEC_POLICY')
    # Both geometry declarations are pinned by the SDK source inventory.
    constants = tree[tree.index('const NODE_HEADER:'):tree.index('/// Key ordering')]
    capacity = tree[tree.index('const CAPACITY:'):tree.index('pub const fn new() -> Self')]
    point = tree[:tree.index('impl<K: Key<K>, V: HylixValue> Map<K, V>')]
    methods = items(point, ['pub fn len(&self) -> usize', 'fn header(', 'fn key_offset(',
                           'fn value_offset(', 'fn children_at(', 'fn key_in(', 'fn value_in(',
                           'fn child_in(', 'fn search_in(', 'fn locate_by(', 'fn locate_from(',
                           'pub fn get<Q: ?Sized>', 'pub fn get_mut<Q: ?Sized>'])
    handle = items(guards, ['pub struct Read<', "impl<T> Deref for Read<'_, T>",
                            "impl<'a, T> Read<'a, T>", 'pub struct Edit<',
                            "impl<T: Codec> Deref for Edit<'_, T>",
                            "impl<T: Codec> DerefMut for Edit<'_, T>",
                            "impl<'a, T: Codec> Edit<'a, T>", "impl<T: Codec> Drop for Edit<'_, T>"])
    return '\n'.join([
        '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]', block,
        items(codec, ['macro_rules! scalars', 'pub fn encode<T: Codec>',
                      'pub fn with_encoded<T: Codec, R>']),
        'scalars!(u64);',
        'mod collection { use super::*; use crate as cdk_rsx_engine_hylix;', handle,
        '} use collection::{Read, Edit};',
        complete_item(guards, 'fn must<T>'),
        constants,
        items(tree, ['pub trait Key<Q:', 'impl<T: HylixValue + Ord> Key<T> for T',
                     'pub struct Map<K: HylixValue, V: HylixValue>']),
        'impl<K: HylixValue, V: HylixValue> Map<K, V> {', capacity, methods, '}', carrier,
    ])


def stage(suite):
    require(suite in SUITES, 'Unknown Hylix map suite')
    code = selection()
    # Each control runs the same concrete harness admitted on unmodified SDK code.
    if suite == 'alias-negative':
        code = once(code, 'Edit::new(value, block, at)',
                    'Edit::new(value, block, if at == 32 { 24 } else { at })')
    elif suite == 'child-negative':
        code = once(code, 'Self::child_in(bytes, count, leaf, index)?',
                    'Self::child_in(bytes, count, leaf, index ^ 1)?')
    elif suite == 'offset-negative':
        code = once(code, 'Edit::new(value, block, at)', 'Edit::new(value, block, at + 8)')
    elif suite == 'neighbor-negative':
        code = once(code, 'with_storage(|storage| storage.write(self.block, self.at, bytes))',
                    'with_storage(|storage| { storage.write(self.block, self.at + 8, bytes)?; '
                    'storage.write(self.block, self.at, bytes) })')
    fixture = 'leaf.rs' if suite in ('leaf', 'alias-negative') else 'harnesses.rs'
    main = ('include!(' + json.dumps(str(PROOFS / 'storage.rs')) + ');\n' + code +
            '\ninclude!(' + json.dumps(str(PROOFS / fixture)) + ');\n')
    return {'main.rs': main.encode()}


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    require({p.relative_to(SDK).as_posix(): kani.sha(p) for p in SOURCES} == manifest['sdk'],
            'Hylix SDK source changed since map proof review')
    require({p.relative_to(PROOFS.parent).as_posix(): kani.sha(p)
             for p in PROOFS.glob('*.rs')} == manifest['files'], 'Hylix map proof input drift')
    require(set(manifest['suites']) == {f'{COMPONENT}-{s}' for s in SUITES},
            'Hylix map suite inventory drift')
    for suite, harnesses in SUITES.items():
        stage(suite)
        inventory = kani.kani_obligations.required(f'{COMPONENT}-{suite}', harnesses,
                                                  manifest=manifest)
        if suite in NEGATIVE:
            marker = kani.kani_obligations.normalized(json.dumps(NEGATIVE[suite]))
            require(sum(item.description == marker and item.category == 'assertion'
                        for rows in inventory.values() for item in rows) == 1,
                    'Missing designated Hylix map mutation assertion')
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('audit', 'all', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    if args.suite == 'audit':
        audit_source()
        return
    for suite in SUITES if args.suite == 'all' else (args.suite,):
        source_kani.run(COMPONENT, suite, SUITES[suite], scope=SCOPE, inputs=inputs,
                        audit=audit_source, stage=stage, negative=NEGATIVE.get(suite), seconds=150)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, ValueError, OSError, KeyError, subprocess.CalledProcessError) as error:
        print('Hylix map verification refused:', error, file=sys.stderr)
        sys.exit(1)
