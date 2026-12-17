#!/usr/bin/env python3
"""Check Store and Rechain plan binding, loan lifetime and nested refusal."""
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

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/rechain-pure'
SDK = ROOT / 'cdk-rsx/crates'
STORE = 'reducer.rs'
ADAPTER = 'history.rs'
TRANSITION = 'binding/transition.rs'
SOURCES = {
    STORE: 'cdk-rsx-store/src/reducer.rs',
    ADAPTER: 'cdk-rsx-rechain/src/reducer.rs',
    TRANSITION: 'cdk-rsx-store/src/' + TRANSITION,
}
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {'proof': {'bound_transfer', 'nested_owners', 'busy_descendant'},
          'redirect-negative': {'redirected_plan'}}
NEGATIVES = {'redirect-negative': 'NEGATIVE_CONTROL_RECHAIN_REDIRECT'}
SCOPE = ('Native64 Store dispatch and Rechain recorded adapter on three-byte RefCell owners. '
         'One transfer with a competing loan and wrapper, or three nested reducers with '
         'typed refusals or a busy final child. Excludes real Store backing, persistence, '
         'Rechain history and dispatch, collections, Hylix and IC behavior.')
PREFIX = 'rechain-pure-'


def inputs():
    return tuple(dict.fromkeys((
        Path(__file__), MANIFEST, *(SDK / name for name in SOURCES.values()), *sorted(PROOFS.glob('*.rs')),
        Path(kani.__file__), Path(kani.buddy_fragments.__file__), Path(checkpoint_seal.__file__),
        *kani.kani_install.INPUTS, *kani.kani_obligations.INPUTS,
        *recorded_process.INPUTS, *run_receipt.INPUTS,
    )))


def snapshot():
    paths = inputs()
    kani.require(all(map(run_receipt.regular, paths)), 'Missing or symlinked pure reducer input')
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def replace_once(source, old, new=''):
    kani.require(source.count(old) == 1, 'Missing or ambiguous pure reducer seam')
    return source.replace(old, new)


def staged_sources(suite):
    kani.require(suite in SUITES, 'Unknown pure reducer suite')
    pins = tomllib.loads(MANIFEST.read_text())['sdk']
    sources = {name: (SDK / path).read_bytes() for name, path in SOURCES.items()}
    kani.require({SOURCES[name]: hashlib.sha256(data).hexdigest() for name, data in sources.items()} == pins,
                 'Rechain reducer source changed since adapter review')

    # Keep Store dispatch, tuple composition and the recorded bridge. The
    # RefCell fixture supplies only the ordinary memory view, not Hylix.
    transition = replace_once(sources[TRANSITION].decode(), 'Scope, hylix};', 'Scope};')
    transition = replace_once(transition, 'owners!(hylix, HylixData, Read);')
    if suite == 'redirect-negative':
        # Expose only the owner to this mutant so the receiving wrapper
        # can redirect it. Keep the loan and actual commit body intact.
        transition = replace_once(transition, '    owner: B,\n    lease: B::Lease,',
                                  '    pub(crate) owner: B,\n    lease: B::Lease,')
        sources[STORE] = replace_once(
            sources[STORE].decode(), 'plan.commit()',
            'let mut plan = plan; plan.owner = self.owner; plan.commit()'
        ).encode()
    sources[TRANSITION] = transition.encode()
    fixture = (PROOFS / 'fixture.rs').read_text()
    sources['main.rs'] = (fixture + '\ninclude!(' + json.dumps(str(PROOFS / 'harnesses.rs')) + ');\n').encode()
    return sources


def verify_stage(output, suite):
    canonical = {name: hashlib.sha256(data).hexdigest() for name, data in staged_sources(suite).items()}
    run_receipt.verify_staged(output, canonical)


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    files = {path.relative_to(PROOFS.parent).as_posix(): kani.sha(path)
             for path in PROOFS.glob('*.rs')}
    kani.require(files == manifest['files'], 'Pure reducer proof inventory changed')
    kani.require(set(manifest['suites']) == {PREFIX + suite for suite in SUITES},
                 'Pure reducer suite inventory changed')
    for suite, harnesses in SUITES.items():
        staged_sources(suite)
        inventory = kani.kani_obligations.required(PREFIX + suite, harnesses, manifest=manifest)
        if suite in NEGATIVES:
            intended = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
            kani.require(sum(item.description == intended and item.category == 'assertion'
                             for rows in inventory.values() for item in rows) == 1,
                         'Missing designated pure reducer negative assertion')
        else:
            kani.require(all(any(item.category == 'cover' for item in rows)
                             for rows in inventory.values()), 'Missing pure reducer nonvacuity cover')
    return manifest


def prepare(output, suite):
    key = PREFIX + suite
    kani.EXPECTED_HARNESSES[key] = SUITES[suite]
    if suite in NEGATIVES:
        kani.NEGATIVE_CONTROLS[key] = NEGATIVES[suite]
    (output / 'temp').mkdir()
    staged = {}
    for name, data in staged_sources(suite).items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        staged[name] = hashlib.sha256(data).hexdigest()
    command = list(map(str, [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
                            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact',
                            '--export-json', output / 'result.json']))
    for name in sorted(SUITES[suite]):
        command.extend(['--harness', name])
    return staged, command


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
    tools = kani.kani_install.capture(kani.TEMP)
    output = Path(tempfile.mkdtemp(prefix=key + '-', dir=kani.TEMP))
    staged, command = prepare(output, suite)
    env = environment(output)
    cap = 90 * len(SUITES[suite]) + 60
    receipt = run_receipt.write(ROOT, output, {
        **checkout, 'sources': before, 'staged': staged, 'binaries': tools,
        'scope': SCOPE, 'suite': suite, 'command': command, 'environment': env,
        'cwd': str(output), 'timeout_seconds': cap,
    })
    print('RECHAIN_PURE_RUN', suite, output, flush=True)
    code = recorded_process.run(output, 'run', command, env, cap, description=key)
    receipt.verify()
    verify_stage(output, suite)
    kani.require(snapshot() == before, 'Pure reducer proof inputs changed during execution')
    kani.kani_install.verify(tools, kani.TEMP)
    kani.require(recorded_process.verify(output, 'run', command, cap, env, description=key) == code,
                 'Recorded pure reducer process exit changed')
    summary = kani.validate_run(output, key, code, manifest=manifest)
    seal = checkpoint_seal.capture(output, kind=key, qualification={'summary': summary, 'exit': code})
    print('RECHAIN_PURE', kani.result_status(key), suite, output, seal, flush=True)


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
        print('Rechain pure reducer refused:', error, file=sys.stderr)
        sys.exit(1)
