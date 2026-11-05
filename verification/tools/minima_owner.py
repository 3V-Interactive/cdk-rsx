#!/usr/bin/env python3
"""Direct-source Minima metadata feasibility with an explicit allocator context."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import re
import subprocess
import sys
import tomllib
import uuid

import kani
import kani_obligations as inventory
import run_receipt
from platform_providers import item

ROOT = kani.ROOT
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-engine-minima/src/storage.rs'
LIB = PRODUCT.with_name('lib.rs')
PROOFS = ROOT / 'verification/proofs/minima/kani'
MANIFEST = PROOFS / 'obligations.toml'
SUITES = {'probe': ('probe.rs', {'proofs::probe::actual_owner_reuse_probe'})}
NEGATIVES = {}


def declaration(source, signature, attributes=True):
    body = item(source, signature)
    if not attributes:
        return body
    start = source.index(signature)
    begin = source.rfind('#[repr(', 0, start)
    kani.require(begin >= 0 and re.fullmatch(r'(?:#\[[^\n]+\]\s*)+', source[begin:start]) is not None,
                 'Unexpected metadata attributes: ' + signature)
    return source[begin:start] + body


def fragments(source):
    selected = []
    for signature, attributes in (
        ('pub struct CollectionId {', True), ('struct Owner {', True),
        ('struct Slot {', True), ('struct Page {', True), ('impl Page {', False),
        ('struct Authority {', False), ('struct RootInner {', False),
        ('pub struct Root {', True), ('impl Root {', False),
        ('struct BlockAuthority {', True), ('pub struct Block {', False),
        ('impl Block {', False), ('impl Drop for Block {', False),
    ):
        selected.append(declaration(source, signature, attributes))
    # BlockRef has a lifetime but no repr annotation; retain its exact Copy derive.
    signature = "pub struct BlockRef<'a> {"
    body = item(source, signature)
    start = source.index(signature)
    prefix = '#[derive(Clone, Copy)]\n'
    kani.require(source[start-len(prefix):start] == prefix, 'BlockRef derive changed')
    selected.append(prefix + body)
    selected.append(item(source, "impl BlockRef<'_> {"))
    return selected


def source_context(source, library):
    for binding in ('use cdk_rsx_engine_nyxus::{Nyxus, NyxusData};',
                    'type RetainedVec<T> = std::vec::Vec<T, Nyxus>;',
                    'use std::rc::Rc;', 'use core::cell::{Cell, RefCell};'):
        kani.require(source.splitlines().count(binding) == 1,
                     'Minima modeled allocator/metadata binding changed: ' + binding)
    constants = []
    for text, names in ((source, ('LIVE',)), (library, ('BLOCK_BYTES',))):
        lines = text.splitlines()
        for name in names:
            found = [line for line in lines if re.match(r'(?:pub )?const ' + name + r':', line)]
            kani.require(len(found) == 1, 'Minima source constant changed: ' + name)
            constants += found
    selected = fragments(source)
    prefix = ('#![feature(allocator_api)]\n#![allow(dead_code)]\n'
        'use std::alloc::Global as Nyxus;\nuse std::rc::Rc;\nuse core::cell::{Cell, RefCell};\n'
        'type RetainedVec<T> = std::vec::Vec<T, Nyxus>;\n'
        'mod error;\nuse error::{MemoryError as Error, MemoryResult as Result};\n')
    return prefix + '\n'.join(constants + selected), selected


def stage(output, suite):
    context, selected = source_context(PRODUCT.read_text(), LIB.read_text())
    (output / 'error.rs').write_bytes((kani.PLATFORM / 'memory/error.rs').read_bytes())
    (output / 'main.rs').write_text(context
        + '\n#[cfg(kani)] mod proofs { use super::*; include!('
        + json.dumps(str(PROOFS / 'support.rs')) + ');\nmod ' + suite.replace('-', '_')
        + ' { include!(' + json.dumps(str(PROOFS / SUITES[suite][0])) + '); } }\nfn main() {}\n')
    return {name: kani.sha(output / name) for name in ('main.rs', 'error.rs')}, selected


def obligations(suite):
    return inventory.required(suite, SUITES[suite][1],
        manifest=tomllib.loads(MANIFEST.read_text()), proof_root=PROOFS)


def validate_report(report, suite, exit_code):
    kani.require(report['tools']['kani'] == kani.PIN['version']
        and report['tools']['rustc'] == kani.PIN['rustc_version']
        and report['tools']['cbmc'].startswith(kani.PIN['cbmc_version'] + ' ')
        and report['metadata']['target'] == kani.PIN['target'], 'Unexpected Minima tool/target')
    required = obligations(suite)
    section = report['verification_results']
    summary, results = section['summary'], section['results']
    count = len(required)
    kani.require(summary['status'] == 'completed'
        and summary['executed'] == count and summary['total_harnesses'] == count,
        'Incomplete Minima summary')
    kani.require(isinstance(results, list) and len(results) == count
        and {result['harness_id'] for result in results} == set(required),
        'Missing, duplicate or extra Minima harness')
    negative = suite in NEGATIVES
    failures = []
    for result in results:
        kani.require(result['status'] == ('Failure' if negative else 'Success'),
                     'Minima harness did not complete as expected')
        checks = result['checks']
        kani.require(isinstance(checks, list) and checks, 'Minima harness lacks checks')
        inventory.validate(checks, required[result['harness_id']], result['harness_id'], negative=negative)
        for check in checks:
            if check['category'] == 'cover':
                kani.require(check['status'] == 'Satisfied', 'Minima witness not reachable')
            else:
                kani.require(check['status'] in ('Success', 'Unreachable', 'Failure') if negative
                    else check['status'] in ('Success', 'Unreachable'), 'Unexpected Minima safety status')
            if check['status'] == 'Failure': failures.append(check)
    if negative:
        kani.require(exit_code == 1 and summary['successful'] == 0 and summary['failed'] == count
            and len(failures) == 1 and failures[0]['category'] == 'assertion'
            and failures[0]['description'].strip('"') == NEGATIVES[suite],
            'Minima control must fail only its designated assertion')
    else:
        kani.require(exit_code == 0 and summary['successful'] == count and summary['failed'] == 0,
                     'Minima verification did not pass')
    return summary


def run(suite, timeout):
    obligations(suite)
    checkout = run_receipt.checkout(ROOT)
    tool_identity = kani.kani_install.capture(kani.TEMP)
    sources = [PRODUCT, LIB, kani.PLATFORM / 'memory/error.rs', *sorted(PROOFS.glob('*')),
        Path(__file__), Path(run_receipt.__file__), Path(kani.__file__),
        Path(kani.__file__).with_suffix('.toml'), Path(__file__).with_name('platform_providers.py'),
        *inventory.INPUTS, *kani.kani_install.INPUTS]
    before = {str(path.relative_to(ROOT)): kani.sha(path) for path in dict.fromkeys(sources)}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-minima-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged, selected = stage(output, suite)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'minima-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
        '--export-json', output / 'result.json']
    if suite in NEGATIVES:
        command += ['--harness', next(iter(SUITES[suite][1]))]
    receipt = run_receipt.write(ROOT, output, {**checkout, 'sources': before,
        'staged': staged, 'toolIdentity': tool_identity, 'command': list(map(str, command)),
        'selectedSourceSha256': [__import__('hashlib').sha256(part.encode()).hexdigest() for part in selected],
        'environment': {key: env[key] for key in ('RUSTFLAGS', 'CARGO_HOME', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')},
        'scope': 'native64; exact complete selected Root/Block bodies and typed metadata; '
                 'Nyxus allocator parameter modeled by Global; actual std Rc/RefCell/Vec operations; '
                 'live Nyxus allocation/retention and sole physical Memory are explicit predecessor contracts; '
                 'no physical domain, retention, arbitrary-history or VM theorem'})
    print('Minima ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run(list(map(str, command)), cwd=ROOT, env=env,
            stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    kani.require(before == {name: kani.sha(ROOT / name) for name in before}, 'Minima source changed')
    kani.kani_install.verify(tool_identity, kani.TEMP)
    for name in ('result.json', 'run.log'):
        kani.require(run_receipt.regular(output / name), 'Missing or symlinked Minima output: ' + name)
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, process.returncode)
    print(json.dumps({'suite': suite, 'status': 'EXPECTED_COUNTEREXAMPLE' if suite in NEGATIVES else 'PASS',
        'summary': summary, 'output': str(output)}, indent=2), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', *SUITES), nargs='?', default='all')
    parser.add_argument('--timeout', type=int, default=180)
    args = parser.parse_args()
    with (kani.TEMP / '.minima-owner-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        for suite in SUITES if args.suite == 'all' else (args.suite,):
            run(suite, args.timeout)


if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, KeyError, ValueError) as error:
        print('Minima proof refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
