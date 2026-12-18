#!/usr/bin/env python3
"""Check Rechain Reader's local gap selection and acknowledged prefix writes."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tomllib

import kani
import source_kani
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/rechain-reader'
READER = ROOT / 'cdk-rsx/crates/cdk-rsx-rechain/src/reader/mod.rs'
BLOCK = READER.parents[1] / 'block.rs'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {
    'proof': {'local_gap_before_saved_archive', 'acknowledged_prefix_sets_cursor_and_hash'},
    'gap-negative': {'previous_choice_strands_local_prefix'},
    'prefix-negative': {'partial_error_cannot_save_the_suffix_hash'},
}
NEGATIVES = {
    'gap-negative': 'NEGATIVE_CONTROL_READER_OLD_ROUTE_SKIPS_GAP',
    'prefix-negative': 'NEGATIVE_CONTROL_READER_ACKS_UNREAD_HASH',
}
SCOPE = ('Native64 Reader begin window, clipping and source enqueue arguments for 0..1 '
         'saved redirects. Enqueue records calls only. Apply acknowledgement and cursor '
         'writes on 0..2 already verified adjacent actions with in-range replies. '
         'Excludes scheduling, decoding, Store, trap behavior, persistence and liveness.')
PREFIX = 'rechain-reader-'


def inputs():
    return tuple(dict.fromkeys((
        Path(__file__), MANIFEST, READER, BLOCK, *sorted(PROOFS.glob('*.rs')),
        *source_kani.INPUTS,
    )))


def between(source, first, after):
    kani.require(source.count(first) == source.count(after) == 1, 'Reader fragment anchors changed')
    start = source.index(first)
    return source[start:source.index(after, start)]


def fragments(source):
    begin = complete_item(source, 'pub fn begin(')
    apply = complete_item(source, 'pub fn apply<T:')
    return {
        'result': complete_item(source, 'pub enum ReadResult<E>'),
        'window': between(begin, '            first: original.next,', '            routes:'),
        'clip': complete_item(begin, '            for route in saved.redirects.iter() {'),
        'gap': between(begin, '        let source_end =', '        Ok(poll)'),
        'acknowledgement': between(apply, '        let (accepted, error) =', '        crate::abort_on_commit_error'),
        'cursor': between(apply, '            saved.initialized =', '            memory::replace_redirects('),
    }


def legacy_gap(gap):
    # Reintroduce both pre-aa0db8f6b choices only for this semantic control.
    old = gap[gap.index('        if !original.initialized || original.next < source_end {'):]
    return old.replace('!original.initialized || original.next < source_end', 'poll.routes.is_empty()') \
              .replace('source_end - original.next', 'poll.end - original.next')


def staged_sources(suite):
    kani.require(suite in SUITES, 'Unknown Reader suite')
    manifest = tomllib.loads(MANIFEST.read_text())
    source = READER.read_bytes()
    kani.require(hashlib.sha256(source).hexdigest() == manifest['reader_sha256'],
                 'Reader source changed since fragment review')
    kani.require(BLOCK.read_text().splitlines().count('pub type Hash = [u8; 32];') == 1,
                 'Reader hash representation changed')
    selected = fragments(source.decode())
    if suite == 'gap-negative':
        selected['gap'] = legacy_gap(selected['gap'])
    fixture = (PROOFS / 'fixture.rs').read_text()
    for key, body in selected.items():
        marker = '// SDK:' + key
        kani.require(fixture.count(marker) == 1, 'Missing or ambiguous Reader fixture seam')
        fixture = fixture.replace(marker, body)
    kani.require('// SDK:' not in fixture, 'Unfilled Reader fixture seam')
    main = (fixture + '\ninclude!(' + json.dumps(str(PROOFS / 'harnesses.rs')) + ');\n').encode()
    return {'main.rs': main}


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    files = {path.relative_to(PROOFS.parent).as_posix(): kani.sha(path)
             for path in PROOFS.glob('*.rs')}
    kani.require(files == manifest['files'], 'Reader proof inventory changed')
    kani.require(set(manifest['suites']) == {PREFIX + suite for suite in SUITES},
                 'Reader suite inventory changed')
    for suite, harnesses in SUITES.items():
        staged_sources(suite)
        inventory = kani.kani_obligations.required(PREFIX + suite, harnesses, manifest=manifest)
        if suite in NEGATIVES:
            intended = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
            kani.require(sum(item.description == intended and item.category == 'assertion'
                             for rows in inventory.values() for item in rows) == 1,
                         'Missing designated Reader negative assertion')
        else:
            kani.require(all(any(item.category == 'cover' for item in rows)
                             for rows in inventory.values()), 'Missing Reader nonvacuity cover')
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    for suite in SUITES if args.suite == 'all' else (args.suite,):
        source_kani.run('rechain-reader', suite, SUITES[suite], scope=SCOPE, inputs=inputs,
                        audit=audit_source, stage=staged_sources, negative=NEGATIVES.get(suite))


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, ValueError, OSError, KeyError, subprocess.CalledProcessError) as error:
        print('Rechain Reader refused:', error, file=sys.stderr)
        sys.exit(1)
