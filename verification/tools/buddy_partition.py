#!/usr/bin/env python3
"""Qualify buddy source steps and a separate conditional partition-induction model."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import os
import re
import subprocess
import uuid

import buddy_induction
import kani
import verus

ROOT = kani.ROOT
PROOF = ROOT / 'verification/proofs/allocator/verus/buddy_partition.rs'
PROOFS = (
    'live_push_count', 'live_remove_count', 'live_member_positive', 'two_live_members_count',
    'unique_live_cover', 'live_excludes_reserved', 'live_spans_do_not_overlap',
    'initial_partition', 'acquire_preserves_partition', 'begin_release_preserves_partition',
    'coalesce_preserves_partition', 'finish_release_preserves_partition',
    'step_preserves_partition', 'finite_history_partition', 'merge_chain_bound',
    'nonempty_history_exists',
)
EXPECTED_OBLIGATIONS = len(PROOFS) + 1  # recursive live_at also checks termination
NEGATIVE = '''
pub proof fn negative_reserved_alias() {
    let bad = State {
        free: Seq::new(256, |p: int| if p < 2 { 0nat } else { 1nat }),
        live: seq![Span { first: 0, cells: 1 }], pending: None,
    };
    let negative_control_buddy_reserved_alias = partition(bad);
    assert(negative_control_buddy_reserved_alias);
}
'''


def audit_source(source):
    kani.require(tuple(re.findall(r'^pub proof fn (\w+)\(', source, re.MULTILINE)) == PROOFS,
                 'Partition proof inventory changed')
    kani.require(not re.search(r'\b(?:assume|admit)\s*\(|external_body|\btrusted\b', source),
                 'Unchecked partition assumption/body is not allowed')
    kani.require(source.endswith('\n}\n'), 'Partition macro boundary changed')


def validate_report(report, exit_code, negative):
    verus.validate_version(report)
    result = report.get('verification-results', {})
    kani.require(result.get('is-verifying-entire-crate') is True
                 and result.get('encountered-vir-error') is False,
                 'Partial/incomplete partition verification')
    kani.require(type(result.get('verified')) is int and type(result.get('errors')) is int,
                 'Invalid partition result counters')
    kani.require(exit_code == (1 if negative else 0)
                 and result.get('success') is (not negative)
                 and result.get('encountered-error') is negative
                 and result['verified'] == EXPECTED_OBLIGATIONS
                 and result['errors'] == (1 if negative else 0),
                 'Unexpected partition result or missing obligations')
    details = report.get('func-details')
    expected = set(PROOFS) | {'live_at'} | ({'negative_reserved_alias'} if negative else set())
    kani.require(isinstance(details, dict) and all('buddy_partition::' + name in details for name in expected),
                 'Missing partition theorem identity')
    for name, detail in details.items():
        kani.require(isinstance(detail, dict) and isinstance(detail.get('failed_proof_notes'), list),
                     'Malformed partition function result')
        if not negative:
            kani.require(not detail['failed_proof_notes'], 'Failed partition proof notes')
    return result


def validate_negative(stderr, source):
    headers = re.findall(r'^error(?:\[[^\]]+\])?: (.+)$', stderr, re.MULTILINE)
    kani.require(headers == ['assertion failed', 'aborting due to 1 previous error'],
                 'Partition negative failed for an unrelated reason')
    expected_line = str(source.read_text().splitlines().index('    assert(negative_control_buddy_reserved_alias);') + 1)
    locations = re.findall(r'^\s*--> (.+):(\d+):(\d+)\s*$', stderr, re.MULTILINE)
    kani.require(locations and Path(locations[0][0]).resolve() == source.resolve()
                 and locations[0][1] == expected_line
                 and 'assert(negative_control_buddy_reserved_alias)' in stderr,
                 'Partition negative did not identify the exact reserved-alias assertion')


def run(timeout):
    # The wrapper may otherwise provision a missing Rust pin implicitly. Require
    # a private home with existing read-only distribution links before invoking it.
    home = kani.TEMP / 'rustup'
    kani.require(home.is_dir() and not home.is_symlink(), 'Partition verifier needs a private Rustup home')
    kani.require((home / 'toolchains' / verus.PIN['rust_toolchain'] / 'bin/rustc').is_file(),
                 'Required existing Verus Rust distribution is missing; do not auto-install')
    os.environ['RUSTUP_HOME'] = str(home)
    verus.validate_install()
    source = PROOF.read_text()
    audit_source(source)
    paths = [PROOF, Path(__file__), Path(buddy_induction.__file__),
             Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
             Path(verus.__file__), Path(verus.__file__).with_suffix('.toml'),
             kani.PLATFORM / 'transient.rs', kani.PLATFORM / 'allocation.rs',
             buddy_induction.PROOFS / 'buddy_iteration.rs',
             buddy_induction.PROOFS / 'buddy_iteration_negative.rs',
             buddy_induction.PROOFS / 'buddy_support.rs',
             buddy_induction.PROOFS.parent / 'shared/coverage.rs',
             Path(__file__).with_name('buddy_fragments.py'), *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]
    before = {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}
    factory = kani.git(ROOT, 'rev-parse', 'HEAD')
    sdk = kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')
    sdk_status = kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain')
    # These remain separate results. No axiom imports the source producer's
    # theorem into the mathematical model or vice versa.
    producer = [buddy_induction.run('buddy-iteration', 90),
                buddy_induction.run('buddy-iteration-negative', 30)]
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-buddy-partition-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    producer_hashes = {str(Path(record['output']) / name): digest
                       for record in producer for name, digest in {
                           'inputs.json': record['inputs_sha256'], 'result.json': record['result_sha256'],
                           'run.log': record['log_sha256'], **record['staged_sha256']}.items()}
    kani.require(all(Path(path).is_file() and not Path(path).is_symlink()
                     and kani.sha(Path(path)) == digest for path, digest in producer_hashes.items()),
                 'Source-step metadata/staged/report files changed before model proof')
    kani.require(before == {str(p.relative_to(ROOT)): kani.sha(p) for p in paths},
                 'Partition/source producer inputs changed')
    metadata = {'factory': factory, 'sdk': sdk, 'sdkStatus': sdk_status,
                'sources': before, 'requiredProofs': list(PROOFS),
                'sourceStepRuns': [record['output'] for record in producer],
                'sourceStepHashes': producer_hashes,
                'scope': 'conditional mathematical partition/history model; NOT actual whole-method or resource refinement'}
    (output / 'inputs.json').write_text(json.dumps(metadata, indent=2) + '\n')
    env = verus.environment()
    env['RUSTUP_HOME'] = str(home)
    print('Partition model: ' + str(output), flush=True)
    for negative in (False, True):
        directory = output / ('negative' if negative else 'positive')
        directory.mkdir()
        staged = directory / 'buddy_partition.rs'
        text = source[:-3] + NEGATIVE + '\n}\n' if negative else source
        staged.write_text(text)
        digest = kani.sha(staged)
        argv = [verus.TOOL / 'verus', staged, '--crate-type', 'lib', '--crate-name', 'buddy_partition',
                '--output-json', '--no-cheating', '--num-threads', '4',
                '--log-dir', directory / 'solver-logs']
        with (directory / 'result.json').open('w') as out, (directory / 'stderr.log').open('w') as err:
            process = subprocess.run([str(x) for x in argv], cwd=ROOT, env=env,
                                     stdout=out, stderr=err, timeout=timeout)
        kani.require(kani.sha(staged) == digest, 'Partition staged source changed')
        kani.require(before == {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}, 'Partition inputs changed')
        kani.require(all(Path(path).is_file() and not Path(path).is_symlink()
                         and kani.sha(Path(path)) == digest for path, digest in producer_hashes.items()),
                     'Completed source-step metadata/staged/report changed during model proof')
        kani.require(sdk == kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')
                     and sdk_status == kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
                     'SDK identity changed during combined qualification')
        stderr = (directory / 'stderr.log').read_text()
        kani.require('required rust toolchain' not in stderr, 'Verus runtime was not admitted')
        result = validate_report(verus.parse_report((directory / 'result.json').read_text()),
                                 process.returncode, negative)
        if negative:
            validate_negative(stderr, staged)
        print(('EXPECTED_REJECTION' if negative else 'MODEL_PASS') + ': ' + json.dumps(result), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--timeout', type=int, default=90)
    options = parser.parse_args()
    with (kani.TEMP / '.buddy-induction.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        run(options.timeout)


if __name__ == '__main__':
    main()
