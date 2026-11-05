#!/usr/bin/env python3
"""Check the corrected Kani representation matrix; never an SDK theorem."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import kani
import native_witness
import slab_release

SUITE = 'slab-release-representation-research'
PROOF = slab_release.PROOFS / 'slab_release_representation.rs'
EXPECTED = {'transient::proofs::' + name for name in (
    'typed_header_and_heap', 'byte_header_and_typed_heap', 'byte_header_and_heap',
    'false_property_typed_header_and_heap', 'false_property_byte_header_and_typed_heap',
    'false_property_byte_header_and_heap')}
EXPECTED_FAILURES = {
    'transient::proofs::false_property_typed_header_and_heap': 'FALSE_PROPERTY_TYPED_BIN_RETAINED',
    'transient::proofs::false_property_byte_header_and_typed_heap': 'FALSE_PROPERTY_MIXED_BIN_RETAINED',
    'transient::proofs::false_property_byte_header_and_heap': 'FALSE_PROPERTY_BYTE_BIN_RETAINED',
}
SENTINEL = 'SLAB_RELEASE_REPRESENTATIONS_NATIVE_PASS\n'


def validate(report, exit_code):
    """Accept only the documented diagnostic pattern; export no proof ticket."""
    kani.require(report['tools']['kani'] == kani.PIN['version']
        and report['tools']['rustc'] == kani.PIN['rustc_version']
        and report['tools']['cbmc'].startswith(kani.PIN['cbmc_version'] + ' ')
        and report['metadata']['target'] == kani.PIN['target'], 'Representation tool/target mismatch')
    summary = report['verification_results']['summary']
    kani.require(type(exit_code) is int and exit_code == 1
        and summary['status'] == 'completed' and summary['executed'] == 6
        and summary['total_harnesses'] == 6 and summary['successful'] == 3
        and summary['failed'] == 3, 'Changed or incomplete representation diagnostic')
    results = report['verification_results']['results']
    kani.require(len(results) == 6 and {r['harness_id'] for r in results} == EXPECTED,
                 'Representation harness population changed')
    obligations = kani.kani_obligations.required(SUITE, EXPECTED)
    failures = []
    for result in results:
        negative = result['harness_id'] in EXPECTED_FAILURES
        kani.require(result['status'] == ('Failure' if negative else 'Success'),
                     'Representation status changed')
        checks = result['checks']
        kani.kani_obligations.validate(checks, obligations[result['harness_id']],
                                       result['harness_id'], negative=negative)
        for check in checks:
            if check['category'] == 'cover':
                kani.require(check['status'] == 'Satisfied', 'Representation witness unreachable')
            else:
                kani.require(check['status'] in ('Success', 'Unreachable', 'Failure'),
                             'Unsupported representation result')
                if check['status'] == 'Failure':
                    failures.append((result['harness_id'], check))
    kani.require(len(failures) == 3 and {name for name, _ in failures} == set(EXPECTED_FAILURES)
        and all(check['category'] == 'assertion' and check['description'].strip('"') == EXPECTED_FAILURES[name]
                for name, check in failures),
        'Representation diagnostic failed somewhere else')


def native(output):
    """Run identical authored clients on production and Kani's native compilers."""
    product = (kani.PLATFORM / 'transient.rs').read_bytes()
    production = native_witness.compiler_identity()
    compilers = {'production': Path(production['path']),
                 'kani-native': (kani.KANI / 'toolchain/bin/rustc').resolve()}
    records = {}
    for name, compiler in compilers.items():
        directory = output / name
        directory.mkdir()
        env = native_witness.environment(compiler)
        identity = {'path': str(compiler), 'sha256': kani.sha(compiler)}
        version = subprocess.run([str(compiler), '--version'], env=env,
                                 capture_output=True, text=True, timeout=30)
        expected_version = production['version'] if name == 'production' else kani.PIN['rustc_version']
        kani.require(version.returncode == 0 and version.stdout.strip() == expected_version,
                     'Wrong native representation compiler')
        identity['version'] = version.stdout.strip()
        tail = ('\npub mod proofs { include!(' + json.dumps(str(PROOF)) + '); }\n').encode()
        (directory / 'transient.rs').write_bytes(product + tail)
        (directory / 'main.rs').write_text('extern crate core;\n#[path='
            + json.dumps(str(kani.PLATFORM / 'allocation.rs'))
            + '] mod allocation;\nmod transient;\nfn main() { transient::proofs::native_all(); }\n')
        staged = {p.name: kani.sha(p) for p in directory.iterdir() if p.is_file()}
        artifact = directory / 'native'
        with (directory / 'compile.stdout').open('w') as stdout, (directory / 'compile.stderr').open('w') as stderr:
            compiled = subprocess.run([str(compiler), '--edition=2024', '--target', kani.PIN['target'],
                '-Adead_code', '-Aunexpected_cfgs', str(directory / 'main.rs'), '-o', str(artifact)],
                cwd=kani.ROOT, env=env, stdout=stdout, stderr=stderr, timeout=120)
        kani.require(compiled.returncode == 0, 'Native representation compile failed')
        artifact_sha = native_witness.executable_hash(artifact)
        with (directory / 'run.stdout').open('w') as stdout, (directory / 'run.stderr').open('w') as stderr:
            ran = subprocess.run([str(artifact)], cwd=kani.ROOT, env=env,
                                 stdout=stdout, stderr=stderr, timeout=30)
        native_witness.executable_hash(artifact, artifact_sha)
        kani.require(ran.returncode == 0 and (directory / 'run.stdout').read_text() == SENTINEL,
                     'Native representation assertion differs')
        opposite = {}
        for mode, marker in (('false-typed', 'FALSE_PROPERTY_TYPED_BIN_RETAINED'),
                             ('false-mixed', 'FALSE_PROPERTY_MIXED_BIN_RETAINED'),
                             ('false-byte', 'FALSE_PROPERTY_BYTE_BIN_RETAINED')):
            native_witness.executable_hash(artifact, artifact_sha)
            with (directory / (mode + '.stdout')).open('w') as stdout, (directory / (mode + '.stderr')).open('w') as stderr:
                failed = subprocess.run([str(artifact), mode], cwd=kani.ROOT, env=env,
                                        stdout=stdout, stderr=stderr, timeout=30)
            native_witness.executable_hash(artifact, artifact_sha)
            kani.require(failed.returncode == 101 and marker in (directory / (mode + '.stderr')).read_text(),
                         'Native compiler did not reject the exact false retained-head property')
            opposite[mode] = failed.returncode
        kani.require(staged == {n: kani.sha(directory / n) for n in staged}
            and kani.sha(compiler) == identity['sha256'], 'Native representation input/compiler changed')
        records[name] = {'compiler': identity, 'compile_exit': compiled.returncode,
                         'run_exit': ran.returncode, 'false_property_exits': opposite,
                         'files': {p.name: kani.sha(p) for p in directory.iterdir() if p.is_file()}}
        kani.require(records[name]['files']['native'] == artifact_sha, 'Native executable changed')
    for name, record in records.items():
        directory = output / name
        native_witness.executable_hash(directory / 'native', record['files']['native'])
        kani.require(all((directory / n).is_file() and not (directory / n).is_symlink()
                         and kani.sha(directory / n) == digest for n, digest in record['files'].items()),
                     'Native representation artifacts changed')
        kani.require(kani.sha(Path(record['compiler']['path'])) == record['compiler']['sha256'],
                     'Native representation compiler changed')
    return records


def run(timeout):
    checkout = {name: kani.git(where, 'rev-parse', 'HEAD') for name, where in
                (('factory', kani.ROOT), ('sdk', kani.ROOT / 'cdk-rsx'))}
    kani.require(not kani.git(kani.ROOT, 'status', '--porcelain'),
                 'Representation comparison requires a clean factory')
    kani.require(not kani.git(kani.ROOT / 'cdk-rsx', 'status', '--porcelain'),
                 'Representation comparison requires a clean SDK')
    tool = kani.kani_install.capture(kani.TEMP)
    kani.kani_obligations.required(SUITE, EXPECTED)
    paths = [PROOF, Path(__file__), Path(slab_release.__file__), Path(slab_release.slab_release_fragment.__file__),
        kani.PLATFORM / 'transient.rs', kani.PLATFORM / 'allocation.rs', Path(kani.__file__),
        Path(native_witness.creusot.__file__),
        Path(kani.__file__).with_suffix('.toml'), *kani.kani_obligations.INPUTS,
        *kani.kani_install.INPUTS, *native_witness.INPUTS]
    before = {str(p.relative_to(kani.ROOT)): kani.sha(p) for p in paths}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-slab-release-representation-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    original, tail, fragment, staged = slab_release.stage(output, PROOF.name)
    identities = {**checkout,
                  'sources': before, 'toolIdentity': tool, 'staged': staged,
                  'status': 'EXPERIMENTAL_UNQUALIFIED', 'sourceFragment': fragment}
    (output / 'inputs.json').write_text(json.dumps(identities, indent=2) + '\n')
    metadata_sha = kani.sha(output / 'inputs.json')
    def verify():
        slab_release.verify_inputs(output, before, identities, metadata_sha, original, tail, tool)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'slab-release-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    print('Representation diagnostic (no SDK theorem): ' + str(output), flush=True)
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
            '--export-json', output / 'result.json', '--output-format', 'terse']
    with (output / 'run.log').open('w') as log:
        result = subprocess.run([str(x) for x in argv], cwd=kani.ROOT, env=env,
                                stdout=log, stderr=subprocess.STDOUT)
    verify()
    kani.require(all((output / n).is_file() and not (output / n).is_symlink()
                     for n in ('result.json', 'run.log')), 'Missing representation report/log')
    kani.validate_diagnostics((output / 'run.log').read_text())
    validate(json.loads((output / 'result.json').read_text()), result.returncode)
    recorded = {n: kani.sha(output / n) for n in ('result.json', 'run.log')}
    records = native(output)
    verify()
    kani.require(recorded == {n: kani.sha(output / n) for n in recorded}, 'Representation evidence changed')
    (output / 'native.json').write_text(json.dumps(records, indent=2) + '\n')
    print('EXPERIMENTAL_UNQUALIFIED: corrected Kani and both native compilers agree on '
          'three true and three independent false properties; all covers reachable; no SDK theorem', flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--timeout', type=int, default=90)
    args = parser.parse_args()
    try:
        with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            run(args.timeout)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Representation comparison refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
