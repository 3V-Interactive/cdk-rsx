#!/usr/bin/env python3
"""Check Rechain Reader's local gap selection and acknowledged prefix writes."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

import checkpoint_seal
import kani
import recorded_process
import run_receipt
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
        Path(kani.__file__), Path(kani.buddy_fragments.__file__), Path(checkpoint_seal.__file__),
        *kani.kani_install.INPUTS, *kani.kani_obligations.INPUTS,
        *recorded_process.INPUTS, *run_receipt.INPUTS,
    )))


def snapshot():
    paths = inputs()
    kani.require(all(map(run_receipt.regular, paths)), 'Missing or symlinked Reader input')
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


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


def staged_source(suite):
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
    return (fixture + '\ninclude!(' + json.dumps(str(PROOFS / 'harnesses.rs')) + ');\n').encode()


def verify_stage(output, suite):
    path = output / 'main.rs'
    kani.require(run_receipt.regular(path) and path.read_bytes() == staged_source(suite),
                 'Staged Reader source differs from canonical fragments')


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    files = {path.relative_to(PROOFS.parent).as_posix(): kani.sha(path)
             for path in PROOFS.glob('*.rs')}
    kani.require(files == manifest['files'], 'Reader proof inventory changed')
    kani.require(set(manifest['suites']) == {PREFIX + suite for suite in SUITES},
                 'Reader suite inventory changed')
    for suite, harnesses in SUITES.items():
        staged_source(suite)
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


def environment(output):
    base = kani.environment()
    env = {key: base[key] for key in ('KANI_HOME', 'RUSTUP_HOME', 'RUSTUP_AUTO_INSTALL',
           'RUSTC', 'CARGO', 'RUSTUP_TOOLCHAIN', 'PYTHONDONTWRITEBYTECODE')}
    env.update(PATH=f'{kani.KANI}/toolchain/bin:/run/current-system/sw/bin:/usr/bin:/bin',
               LANG='C.UTF-8', LC_ALL='C.UTF-8', CARGO_HOME=str(output / 'cargo-home'),
               TMPDIR=str(output / 'temp'), RUSTFLAGS='--edition=2024 -A dead_code')
    return env


def run(suite):
    checkout = run_receipt.checkout(ROOT)
    before = snapshot()
    manifest = audit_source()
    key = PREFIX + suite
    kani.EXPECTED_HARNESSES[key] = SUITES[suite]
    if suite in NEGATIVES:
        kani.NEGATIVE_CONTROLS[key] = NEGATIVES[suite]
    tools = kani.kani_install.capture(kani.TEMP)
    output = Path(tempfile.mkdtemp(prefix=key + '-', dir=kani.TEMP))
    (output / 'temp').mkdir()
    main = output / 'main.rs'
    main.write_bytes(staged_source(suite))
    command = list(map(str, [kani.LAUNCHER / 'kani', main, '--target-dir', output / 'target',
                            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact',
                            '--export-json', output / 'result.json']))
    for name in sorted(SUITES[suite]):
        command.extend(['--harness', name])
    env = environment(output)
    cap = 90 * len(SUITES[suite]) + 60
    receipt = run_receipt.write(ROOT, output, {
        **checkout, 'sources': before, 'staged': {'main.rs': kani.sha(main)}, 'binaries': tools,
        'scope': SCOPE, 'suite': suite, 'command': command, 'environment': env,
        'cwd': str(output), 'timeout_seconds': cap,
    })
    print('RECHAIN_READER_RUN', suite, output, flush=True)
    code = recorded_process.run(output, 'run', command, env, cap, description=key)
    receipt.verify()
    verify_stage(output, suite)
    kani.require(snapshot() == before, 'Reader proof inputs changed during execution')
    kani.kani_install.verify(tools, kani.TEMP)
    kani.require(recorded_process.verify(output, 'run', command, cap, env, description=key) == code,
                 'Recorded Reader process exit changed')
    summary = kani.validate_run(output, key, code, manifest=manifest)
    seal = checkpoint_seal.capture(output, kind=key, qualification={'summary': summary, 'exit': code})
    print('RECHAIN_READER', kani.result_status(key), suite, output, seal, flush=True)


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
        print('Rechain Reader refused:', error, file=sys.stderr)
        sys.exit(1)
