#!/usr/bin/env python3
"""Qualify runtime-closure erasure correspondence with designated bad variants."""
from pathlib import Path
import datetime
import fcntl
import json
import shutil
import subprocess
import sys
import uuid

import creusot
import creusot_frontend
import creusot_report
from creusot_frontend import require, require_compile_rejection, stage

FIXTURE = creusot.ROOT / 'verification/proofs/toolchain/creusot/closures.rs'
CACHE = creusot.TEMP / 'creusot-closure-owner'


def staged_inputs(directory):
    return [path for path in directory.rglob('*') if path.is_file()
            and (path.suffix == '.rs' or path.name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'))]


def variants(source):
    # Mutate only the proof module: targets remain independently unchanged.
    prefix, checked = source.split('mod proof {', 1)
    changes = (
        ('body', 'fn checked_limit(bound: usize) -> bool { apply(|item| item > bound, 7) }',
         'fn checked_limit(bound: usize) -> bool { apply(|item| item >= bound, 7) }', 'checked_limit'),
        ('capture-choice', 'fn checked_capture(pair: (usize, usize)) -> usize { apply0(|| pair.0) }',
         'fn checked_capture(pair: (usize, usize)) -> usize { apply0(|| pair.1) }', 'checked_capture'),
        ('capture-order', 'fn checked_capture_order(pair: (usize, usize)) -> usize { apply0(|| pair.0 - pair.1) }',
         'fn checked_capture_order(pair: (usize, usize)) -> usize { apply0(|| pair.1 - pair.0) }', 'checked_capture_order'),
        ('read-before-write', 'apply0(|| { let old = n; n = 0; old })',
         'apply0(|| { n = 0; n })', 'checked_read'),
        ('effect-order', 'apply0(|| { *cell = 1; *cell = 2; *cell })',
         'apply0(|| { *cell = 2; *cell = 1; *cell })', 'checked_effects'),
        ('capture-mode', 'apply(move |item| item > bound, 7)',
         'apply(|item| item > bound, 7)', 'checked_move'),
        ('binder-type', 'fn checked_binder_type() { retain(|value: usize| value); }',
         'fn checked_binder_type() { retain(|value: u16| value); }', 'checked_binder_type'),
        ('binder-count', 'fn checked_binder_count() { retain(|first: usize, _second: usize| first); }',
         'fn checked_binder_count() { retain(|first: usize| first); }', 'checked_binder_count'),
        ('nested-body', 'inner_value > outer_value && outer_value > bound',
         'inner_value >= outer_value && outer_value > bound', 'checked_nested'),
        ('unsupported-pattern', 'fn checked_binder_pattern() { retain(|value: (usize, usize)| value.0); }',
         'fn checked_binder_pattern() { retain(|(first, _second): (usize, usize)| first); }',
         'unsupported closure parameter pattern'),
        ('unsupported-body-pattern', 'fn checked_binder_pattern() { retain(|value: (usize, usize)| value.0); }',
         'fn checked_binder_pattern() { retain(|value: (usize, usize)| { let (.., last) = value; last }); }',
         'unsupported closure body pattern'),
    )
    result = [('positive', source, None)]
    for name, old, new, designated in changes:
        require(checked.count(old) == 1, 'Closure mutation anchor changed: ' + name)
        result.append((name, prefix + 'mod proof {' + checked.replace(old, new), designated))
    return result


def run():
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    CACHE.mkdir(parents=True, exist_ok=True)
    with (CACHE / 'lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        home = CACHE / 'cargo-home'
        if not home.exists():
            shutil.copytree(creusot.INSTALL / 'cargo-home', home)
        paths = [FIXTURE, Path(__file__), Path(creusot.__file__),
                 Path(creusot_frontend.__file__), Path(creusot_report.__file__),
                 *[creusot.PROOF.parent / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')],
                 Path(creusot.__file__).with_suffix('.toml'),
                 Path(creusot.__file__).with_suffix('.nix'), *creusot.FRONTEND_PATCHES]
        before = {str(path.relative_to(creusot.ROOT)): creusot.sha(path) for path in paths}
        output = creusot.TEMP / ('creusot-closures-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + uuid.uuid4().hex[:8])
        output.mkdir()
        (output / 'inputs.json').write_text(json.dumps({
            'factory': creusot.git(creusot.ROOT, 'rev-parse', 'HEAD'),
            'sdk': creusot.git(creusot.ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
            'sources': before, 'tool': str(creusot.TOOL.resolve()), 'binaries': binaries,
        }, indent=2) + '\n')
        print('Closure-erasure qualification: ' + str(output), flush=True)
        env = creusot.environment(output)
        identity = creusot.TOOL.resolve().name
        env.update(CARGO_HOME=str(home), CARGO_TARGET_DIR=str(CACHE / ('target-' + identity)),
                   XDG_CACHE_HOME=str(CACHE / ('cache-' + identity)), CARGO_TERM_COLOR='never')
        staged_directories, staged_before = [], {}

        def unchanged():
            require(before == {str(path.relative_to(creusot.ROOT)): creusot.sha(path) for path in paths},
                    'Closure qualification inputs changed')
            current = [path for directory in staged_directories for path in staged_inputs(directory)]
            require(all(not path.is_symlink() for path in current)
                    and staged_before == {str(path): creusot.sha(path) for path in current},
                    'Closure staged inputs changed')
            require(creusot.validate_binaries() == binaries, 'Closure tool/configuration identity changed')

        try:
            for name, source, designated in variants(FIXTURE.read_text()):
                directory = output / name
                stage(directory, source)
                staged_directories.append(directory)
                staged_before.update({str(path): creusot.sha(path) for path in staged_inputs(directory)})
                with (directory / 'run.log').open('w') as log:
                    result = subprocess.run([
                        str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot',
                        '--erasure-check=error', 'proof', '--only=coma', '--', '--locked', '--offline',
                    ], cwd=directory, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=240)
                unchanged()
                log = (directory / 'run.log').read_text()
                if designated is None:
                    require(result.returncode == 0, 'Positive closure fixture failed: ' + str(directory))
                    print('PASS positive: strict erasure translated (not a logical helper proof)', flush=True)
                else:
                    if name.startswith('unsupported-'):
                        require_compile_rejection(log, result.returncode, 'unsupported syntax for #[erasure] check in proof::checked_binder_pattern')
                        require(log.count(designated) == 1, 'Missing or repeated designated closure pattern rejection')
                    else:
                        require_compile_rejection(log, result.returncode, 'failed #[erasure] check for proof::' + designated)
                    print('EXPECTED_REJECTION ' + name, flush=True)
        finally:
            unchanged()


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            run()
    except (RuntimeError, OSError, subprocess.SubprocessError) as error:
        print('Closure qualification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
