#!/usr/bin/env python3
"""Qualify one small raw-copy operation under the unchanged released Kani pin."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import tomllib
import uuid

import kani
import run_receipt

PROOF = kani.ROOT / 'verification/proofs/allocator/kani/resize_copy.rs'
MANIFEST = PROOF.with_suffix('.toml')
EXPECTED = {'resize-copy': {'resize_copy::copy_window'},
            'resize-copy-negative': {'resize_copy::wrong_prefix'}}
NEGATIVE = {'resize-copy-negative': 'NEGATIVE_CONTROL_RESIZE_COPY_PREFIX'}


def run(suite):
    manifest = tomllib.loads(MANIFEST.read_text())
    kani.kani_obligations.required(suite, EXPECTED[suite], manifest=manifest)
    tool = kani.kani_install.capture(kani.TEMP)
    inputs = tuple(dict.fromkeys([PROOF, MANIFEST, Path(__file__), Path(kani.__file__),
        Path(kani.__file__).with_suffix('.toml'), Path(run_receipt.__file__),
        *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]))
    before = {str(p.relative_to(kani.ROOT)): kani.sha(p) for p in inputs}
    output = kani.TEMP / ('resize-copy-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + ('negative' if suite in NEGATIVE else 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    main = '#![allow(dead_code,unexpected_cfgs)]\nmod resize_copy { include!(' + json.dumps(str(PROOF)) + '); }\nfn main(){}\n'
    (output / 'main.rs').write_text(main)
    staged = {'main.rs': kani.sha(output / 'main.rs')}
    receipt = run_receipt.write(kani.ROOT, output, {'sources': before, 'staged': staged,
        'toolIdentity': tool, 'suite': suite, 'harnesses': sorted(EXPECTED[suite]),
        'scope': 'one disjoint initialized 8-byte source/12-byte destination; native64; no page/provider theorem'})
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'resize-copy-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code -A unexpected_cfgs' + (' --cfg copy_negative' if suite in NEGATIVE else '')
    args = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--export-json', output / 'result.json',
            '--jobs', '2', '--output-format', 'terse']
    print('Copy window:', output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run([str(x) for x in args], cwd=kani.ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    kani.require(before == {str(p.relative_to(kani.ROOT)): kani.sha(p) for p in inputs}, 'Copy-window sources changed')
    kani.require(tool == kani.kani_install.capture(kani.TEMP), 'Copy-window tools changed')
    kani.EXPECTED_HARNESSES.update(EXPECTED)
    kani.NEGATIVE_CONTROLS.update(NEGATIVE)
    summary = kani.validate_run(output, suite, result.returncode, manifest=manifest)
    print(json.dumps({'suite': suite, 'summary': summary, 'output': str(output)}, indent=2))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*EXPECTED, 'all'), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.kani-runner.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        for suite in EXPECTED if args.suite == 'all' else (args.suite,):
            run(suite)
