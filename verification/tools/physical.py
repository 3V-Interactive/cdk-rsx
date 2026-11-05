#!/usr/bin/env python3
"""Check verbatim private read/write bodies in a native owned byte-window context."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import kani

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/physical'
PRODUCT = kani.PLATFORM / 'memory/page_pool.rs'
EXPECTED = {
    'physical': {'proofs::' + name for name in (
        'window_read_is_exact_and_preserves_bytes',
        'window_write_has_exact_value_and_frame', 'oracle_byte_word_bijection',
        'aligned_write_refines_three_word_image')},
    'physical-negative': {'proofs::negative_big_endian_word'},
}


def source_item(text, anchor):
    """Keep the complete item bytes; reject missing, duplicate or truncated items."""
    kani.require(text.count(anchor) == 1, 'Raw-access item anchor is not unique: ' + anchor)
    start = text.index(anchor)
    opening = start + len(anchor) - 1
    kani.require(anchor.endswith('{'), 'Raw-access item anchor must end at opening brace')
    depth, end = 1, opening + 1
    while depth:
        kani.require(end < len(text), 'Unterminated raw-access source item')
        depth += (text[end] == '{') - (text[end] == '}')
        end += 1
    return text[start:end]


def raw_methods(text):
    # These private items contain no strings/comments with braces. Reject such
    # syntax rather than silently applying a brace counter to a changed grammar.
    result = []
    for anchor in ('    fn read(&self, offset: usize) -> u64 {',
                   '    fn write(&mut self, offset: usize, value: u64) {'):
        selected = source_item(text, anchor)
        kani.require(not any(token in selected for token in ('"', '//', '/*', "'")),
                     'Raw-access source item needs a reviewed parser update')
        result.append(selected)
    return '\n'.join(result)


def run(suite, timeout):
    tool_identity = kani.kani_install.capture(kani.TEMP)
    kani.kani_obligations.required(suite, EXPECTED[suite])
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    inputs = [PRODUCT, PROOFS / 'kani/window_fixture.rs', PROOFS / 'kani/windows.rs',
              PROOFS / 'kani/negative.rs', PROOFS / 'shared/byte_word.rs',
              Path(__file__), Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
              *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]
    before = {str(path.relative_to(ROOT)): kani.sha(path) for path in inputs}
    # The receiver context changes deliberately: no page count, unsafe Backing
    # implementation, Pool constructor, saved-format admission or provider claim.
    selected = raw_methods(PRODUCT.read_text())
    wrapper = ('include!(' + json.dumps(str(PROOFS / 'kani/window_fixture.rs'))
               + ');\nimpl Window<\'_> {\n' + selected + '\n}\n')
    proof = PROOFS / ('kani/negative.rs' if suite.endswith('negative') else 'kani/windows.rs')
    main = ('#![allow(dead_code, unexpected_cfgs)]\nextern crate core;\n'
            + wrapper
            + '#[cfg(kani)] mod proofs { include!(' + json.dumps(str(proof)) + '); }\nfn main() {}\n')
    (output / 'main.rs').write_text(main)
    staged = {path.name: kani.sha(path) for path in output.iterdir() if path.is_file()}
    identities = {'factory': kani.git(ROOT, 'rev-parse', 'HEAD'),
                  'sdk': kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
                  'sdkStatus': kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
                  'sources': before, 'toolIdentity': tool_identity, 'staged': staged,
                  'exactSelectedItemBytes': len(selected.encode()),
                  'scope': 'native64 little-endian; selected raw bodies, different receiver, 24-byte windows'}
    (output / 'inputs.json').write_text(json.dumps(identities, indent=2) + '\n')
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'physical-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code -A unexpected_cfgs'
    result = output / 'result.json'
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
            '--export-json', result, '--jobs', '2', '--output-format', 'terse']
    print('Running ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(x) for x in argv], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    kani.require(before == {str(path.relative_to(ROOT)): kani.sha(path) for path in inputs},
                 'Source changed during physical verification')
    kani.require(staged == {name: kani.sha(output / name) for name in staged},
                 'Staged proof changed during verification')
    kani.require(result.is_file(), 'No complete result: inspect ' + str(output / 'run.log'))
    kani.EXPECTED_HARNESSES.update(EXPECTED)
    kani.NEGATIVE_CONTROLS['physical-negative'] = 'NEGATIVE_CONTROL_BIG_ENDIAN_MATCHES_NATIVE_LITTLE_ENDIAN'
    kani.kani_install.verify(tool_identity, kani.TEMP)
    summary = kani.validate_run(output, suite, process.returncode)
    print(json.dumps({'suite': suite, 'status': kani.result_status(suite),
                      'summary': summary, 'output': str(output)}, indent=2))
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--timeout', type=int, default=30)
    args = parser.parse_args()
    kani.TEMP.mkdir(exist_ok=True)
    with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        run('physical', args.timeout)
        run('physical-negative', args.timeout)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Physical verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
