#!/usr/bin/env python3
"""Install pinned Verus and check both mathematical page-authority proof suites."""
from pathlib import Path, PurePosixPath
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import platform
import re
import stat
import subprocess
import sys
import tomllib
import urllib.request
import uuid
import zipfile

import run_receipt

ROOT = Path(__file__).resolve().parents[2]
VERIFY = ROOT / 'verification'
TEMP = VERIFY / 'tmp'
INSTALL = TEMP / 'verus-install'
TOOL = INSTALL / 'verus-x86-linux'
BUNDLE = INSTALL / 'verus.zip'
PIN = tomllib.loads(Path(__file__).with_suffix('.toml').read_text())
PROOFS = VERIFY / 'proofs/page-pool/verus'
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/memory/page_pool.rs'
SUITES = {
    'words': ('word_lemmas.rs', 'word_lemmas', PIN['word_obligations'],
              ('pair_encoding_range', 'replicated_owner', 'masked_owner_update',
               'free_pair_bit', 'allocated_pair_bit', 'allocated_word_count',
               'owner_chunk_progress', 'free_word_iff_zero_pair', 'summary_bit_write',
               'owner_mask_geometry', 'allocated_popcount_prefix', 'nonzero_has_bit',
               'free_summary_bit_write', 'popcount_prefix', 'matching_count')),
    'authority': ('authority.rs', 'authority', PIN['authority_obligations'],
                  ('unique_cover', 'append_disjoint_run', 'remove_exact_run',
                   'fresh_control_partition', 'claim_preserves_control_coverage',
                   'release_preserves_control_coverage',
                   'recovery_preserves_partition_and_other_owners',
                   'recovery_preserves_control_coverage', 'covering_runs_overlap',
                   'owner_of_cover', 'free_interval_is_disjoint', 'recovered')),
}
MUTATIONS = {
    'words': ('ensures owner_pair(word, slot) <= 3,',
              'ensures owner_pair(word, slot) <= 2,', 'postcondition not satisfied'),
    'authority': ('    ensures overlaps(a, b),\n{}',
                  '    ensures overlaps(a, b),\n{ assert(false); }', 'assertion failed'),
}


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(repo, *args):
    return subprocess.check_output(['git', '-C', str(repo), *args], text=True).strip()


def environment(*, provision=False):
    home = TEMP / 'rustup'
    require(not home.is_symlink(),
            'Prepare a private proof Rustup home before invoking Verus')
    if provision:
        home.mkdir(parents=True, exist_ok=True)
    require(home.is_dir(), 'Missing private proof Rustup home')
    if not provision:
        require((home / 'toolchains' / PIN['rust_toolchain'] / 'bin/rustc').is_file(),
                'Required Verus toolchain is absent; do not allow implicit installation')
    env = dict(os.environ)
    for key in ('RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER', 'RUSTFLAGS',
                'CARGO_ENCODED_RUSTFLAGS', 'RUSTC', 'CARGO_BUILD_TARGET',
                'VERUS_Z3_PATH', 'VERUS_Z3_VERSION', 'LD_LIBRARY_PATH'):
        env.pop(key, None)
    env.update(RUSTUP_HOME=str(home), RUSTUP_TOOLCHAIN=PIN['rust_toolchain'],
               PYTHONDONTWRITEBYTECODE='1')
    return env


def parse_report(raw):
    def unique_object(pairs):
        value = {}
        for key, item in pairs:
            require(key not in value, 'Duplicate JSON result key: ' + key)
            value[key] = item
        return value

    def invalid_constant(item):
        raise RuntimeError('Invalid JSON constant: ' + item)

    try:
        value = json.loads(raw, object_pairs_hook=unique_object,
                           parse_constant=invalid_constant)
    except (ValueError, TypeError) as error:
        raise RuntimeError('Verifier did not produce one complete JSON report') from error
    require(isinstance(value, dict), 'Verifier report must be an object')
    return value


def validate_version(report):
    verus = report.get('verus')
    require(isinstance(verus, dict), 'Missing Verus tool identity')
    require(verus.get('profile') == 'release' and verus.get('version') == PIN['version']
            and verus.get('commit') == PIN['revision'], 'Unexpected Verus release')
    require(verus.get('platform') == {'os': 'linux', 'arch': 'x86_64'},
            'Unexpected Verus platform')
    require(verus.get('toolchain') == PIN['rust_toolchain']
            + ' (overridden by environment variable RUSTUP_TOOLCHAIN)',
            'Unexpected Verus Rust toolchain')


def validate_report(report, suite, exit_code, negative=False):
    require(isinstance(report, dict) and suite in SUITES, 'Invalid verification suite/report')
    validate_version(report)
    result = report.get('verification-results')
    require(isinstance(result, dict), 'Missing verification result')
    require(result.get('is-verifying-entire-crate') is True, 'Partial verification refused')
    require(result.get('encountered-vir-error') is False, 'Verifier frontend error')
    require(type(result.get('verified')) is int and type(result.get('errors')) is int,
            'Invalid obligation counts')
    expected = SUITES[suite][2]
    require(type(expected) is int and expected > 0, 'Invalid expected obligation count')
    require(type(negative) is bool, 'Invalid negative-control mode')
    require(type(exit_code) is int, 'Invalid process exit code')
    require(result.get('success') is (not negative)
            and result.get('encountered-error') is negative,
            'Unexpected verification outcome')
    require(exit_code == (1 if negative else 0)
            and result['verified'] == expected - (1 if negative else 0)
            and result['errors'] == (1 if negative else 0),
            'Missing obligations, unexpected failure, or incomplete verification')
    details = report.get('func-details')
    require(isinstance(details, dict), 'Missing per-function result details')
    crate = SUITES[suite][1]
    for name in SUITES[suite][3]:
        require(crate + '::' + name in details, 'Missing required proof: ' + name)
    for name, detail in details.items():
        require(isinstance(detail, dict) and isinstance(detail.get('failed_proof_notes'), list),
                'Malformed per-function result: ' + name)
        if not negative:
            require(not detail['failed_proof_notes'], 'Failed proof notes: ' + name)
    return result


def validate_negative_diagnostic(stderr, source, suite):
    diagnostic = MUTATIONS[suite][2]
    headers = re.findall(r'^error(?:\[[^\]]+\])?: (.+)$', stderr, re.MULTILINE)
    require(headers == [diagnostic, 'aborting due to 1 previous error'],
            'Negative control failed for an unexpected reason')
    location = re.search(r'^\s*--> (.+):(\d+):(\d+)\s*$', stderr, re.MULTILINE)
    require(location is not None and location[1] == str(source),
            'Negative failure does not identify its mutated source')
    marker = 'ensures owner_pair(word, slot) <= 2,' if suite == 'words' else '{ assert(false); }'
    require(marker in stderr, 'Negative failure does not identify its designated assertion')


def archive_members(bundle):
    require(sha(bundle) == PIN['bundle_sha256'], 'Verus release bundle hash mismatch')
    archive = zipfile.ZipFile(bundle)
    for member in archive.infolist():
        path = PurePosixPath(member.filename)
        require(not path.is_absolute() and '..' not in path.parts
                and path.parts and path.parts[0] == TOOL.name,
                'Unsafe Verus archive path')
        mode = member.external_attr >> 16
        require(stat.S_ISDIR(mode) if member.is_dir() else stat.S_ISREG(mode),
                'Unexpected Verus archive entry type')
    return archive


def validate_install():
    require(sys.platform == 'linux' and platform.machine() == 'x86_64',
            'This pin supports x86_64 Linux only')
    require(BUNDLE.is_file() and TOOL.is_dir(), 'Run verus.py setup first')
    with archive_members(BUNDLE) as archive:
        expected = set()
        for member in archive.infolist():
            if member.is_dir():
                continue
            installed = INSTALL / member.filename
            expected.add(installed)
            require(installed.is_file() and not installed.is_symlink()
                    and sha(installed) == hashlib.sha256(archive.read(member)).hexdigest(),
                    'Installed Verus file differs from pinned archive: ' + member.filename)
        require({p for p in TOOL.rglob('*') if p.is_file() or p.is_symlink()} == expected,
                'Unexpected installed Verus files')
    env = environment()
    proc = subprocess.run([str(TOOL / 'verus'), '--version', '--output-json'],
                          env=env, text=True, capture_output=True, check=True)
    validate_version(parse_report(proc.stdout))
    rust = subprocess.check_output(['rustup', 'run', PIN['rust_toolchain'], 'rustc', '--version'],
                                   env=env, text=True).strip()
    require(rust == PIN['rustc_version'], 'Unexpected proof Rust compiler')


def setup():
    require(sys.platform == 'linux' and platform.machine() == 'x86_64',
            'This pin supports x86_64 Linux only')
    INSTALL.mkdir(parents=True, exist_ok=True)
    if not BUNDLE.exists():
        partial = INSTALL / ('download-' + uuid.uuid4().hex + '.part')
        try:
            urllib.request.urlretrieve(PIN['bundle_url'], partial)
            require(sha(partial) == PIN['bundle_sha256'], 'Verus download hash mismatch')
            partial.replace(BUNDLE)
        finally:
            partial.unlink(missing_ok=True)
    with archive_members(BUNDLE) as archive:
        if not TOOL.exists():
            archive.extractall(INSTALL)
            for member in archive.infolist():
                (INSTALL / member.filename).chmod((member.external_attr >> 16) & 0o777)
    # Rustup authenticates its official distribution; no production override changes.
    subprocess.run(['rustup', 'toolchain', 'install', PIN['rust_toolchain'], '--profile', 'minimal'],
                   env=environment(provision=True), check=True)
    validate_install()
    print('Pinned Verus installed and authenticated; production compiler unchanged')


def mutate(source, suite):
    old, new, _ = MUTATIONS[suite]
    require(source.count(old) == 1, 'Negative-control source anchor changed: ' + suite)
    return source.replace(old, new)


def run(timeout):
    require(timeout > 0, 'Timeout must be positive')
    checkout = run_receipt.checkout(ROOT)
    paths = [PRODUCT, PROOFS / 'word_lemmas.rs', PROOFS / 'authority.rs',
             Path(__file__), Path(__file__).with_suffix('.toml'), Path(run_receipt.__file__)]
    before = {str(p.relative_to(ROOT)): sha(p) for p in paths}
    validate_install()
    require(checkout == run_receipt.checkout(ROOT), 'Checkout changed during tool authentication')
    require(before == {str(p.relative_to(ROOT)): sha(p) for p in paths},
            'Verification input changed during tool authentication')
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = TEMP / ('verus-' + stamp + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True, exist_ok=False)
    cases = []
    for suite, (filename, crate, _, _) in SUITES.items():
        original = (PROOFS / filename).read_text()
        for negative in (False, True):
            label = suite + ('-negative' if negative else '')
            directory = output / label
            directory.mkdir()
            source = directory / filename
            source.write_text(mutate(original, suite) if negative else original)
            args = [str(TOOL / 'verus'), str(source), '--crate-type', 'lib',
                    '--crate-name', crate, '--output-json', '--no-cheating',
                    '--num-threads', '4', '--log-dir', str(directory / 'solver-logs')]
            (directory / 'command.json').write_text(json.dumps(args, indent=2) + '\n')
            cases.append((label, suite, negative, directory, source, args))
    staged = {str(p.relative_to(output)): sha(p) for p in output.rglob('*') if p.is_file()}
    receipt = run_receipt.write(ROOT, output, {
        **checkout, 'sources': before, 'staged': staged,
        'verus_revision': PIN['revision'], 'bundle_sha256': PIN['bundle_sha256'],
        'scope': 'Mathematical proofs; source identity audit is not implementation correspondence',
    })

    def verify():
        receipt.verify()
        require(before == {str(p.relative_to(ROOT)): sha(p) for p in paths}, 'Verification input changed during run')
        validate_install()
        receipt.verify()
        require(before == {str(p.relative_to(ROOT)): sha(p) for p in paths}, 'Verification input changed during tool check')

    verify()
    print('Verus output: ' + str(output), flush=True)
    results = {}
    for label, suite, negative, directory, source, args in cases:
        verify()
        with (directory / 'result.json').open('w') as stdout, (directory / 'stderr.log').open('w') as stderr:
            proc = subprocess.run(args, cwd=ROOT, env=environment(),
                                  stdout=stdout, stderr=stderr, timeout=timeout)
        verify()
        require(all(run_receipt.regular(directory / name) for name in ('result.json', 'stderr.log')),
                'Missing or symlinked Verus output')
        report = parse_report((directory / 'result.json').read_text())
        results[label] = validate_report(report, suite, proc.returncode, negative)
        if negative:
            validate_negative_diagnostic((directory / 'stderr.log').read_text(), source, suite)
        print(label + ': ' + ('EXPECTED_REJECTION' if negative else 'PASS')
              + ' (' + str(results[label]['verified']) + ' verified)', flush=True)
    verify()
    (output / 'summary.json').write_text(json.dumps(results, indent=2) + '\n')
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['setup', 'run'])
    parser.add_argument('--timeout', type=int, default=180,
                        help='per-process timeout in seconds (default: 180)')
    options = parser.parse_args()
    TEMP.mkdir(exist_ok=True)
    with (TEMP / '.verus-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        setup() if options.action == 'setup' else run(options.timeout)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, OSError, subprocess.SubprocessError, zipfile.BadZipFile) as error:
        print('Verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
