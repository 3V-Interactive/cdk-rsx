#!/usr/bin/env python3
"""Preserve lowering stages of the unqualified six-client LINK comparison."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import re
import shlex
import subprocess
import sys
import uuid

import kani
import native_witness
import run_receipt
import slab_release
import slab_release_representation as comparison


def files(directory):
    kani.require(directory.is_dir() and not directory.is_symlink(), 'Invalid lowering directory')
    result = {}
    for path in sorted(directory.rglob('*')):
        kani.require(not path.is_symlink(), 'Changed lowering artifact: symlink ' + str(path))
        if path.is_file():
            result[str(path.relative_to(directory))] = kani.sha(path)
    return result


def verify_files(directory, expected):
    kani.require(files(directory) == expected, 'Changed lowering artifact inventory or content')


def source_paths():
    return list(dict.fromkeys([
        Path(__file__), Path(run_receipt.__file__), Path(comparison.__file__),
        comparison.PROOF, Path(slab_release.__file__),
        Path(slab_release.slab_release_fragment.__file__),
        kani.PLATFORM / 'transient.rs', kani.PLATFORM / 'allocation.rs',
        Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
        Path(native_witness.creusot.__file__), *native_witness.INPUTS,
        Path(__file__).with_name('cbmc-nested-offset.patch'),
        *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]))


def arguments(output, timeout):
    # All normal safety/reachability checks remain enabled. These flags only
    # retain code-generation/debug stages; no alternate memory model is used.
    return [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
            '--export-json', output / 'result.json', '--output-format', 'terse',
            '--keep-temps', '--gen-c', '--verbose', '--jobs', '1']


def candidate_checks(report, harness, exit_code):
    """Keep raw CBMC reachability/cover inversions explicit in this diagnostic."""
    kani.require(isinstance(report, list) and not any(item.get('messageType') in ('ERROR', 'WARNING')
                 for item in report), 'Candidate backend diagnostic or invalid report')
    batches = [item['result'] for item in report if 'result' in item]
    kani.require(len(batches) == 1 and batches[0], 'Missing candidate properties')
    raw = batches[0]
    kani.require(len({check['property'] for check in raw}) == len(raw), 'Duplicate candidate property')
    kani.require(all(check['status'] in ('SUCCESS', 'FAILURE', 'NOT_REACHABLE') for check in raw),
                 'Incomplete candidate property')
    # Kani encodes covers and assertion reachability as deliberately false
    # assertions. Their FAILURE means reachable; it is not a failed safety check.
    reach = {}
    for check in raw:
        if re.search(r'\.reachability_check\.[0-9]+$', check['property']):
            identity = check['description']
            kani.require(re.fullmatch(r'KANI_CHECK_ID_[A-Za-z0-9_.:]+', identity)
                         and identity not in reach, 'Invalid or duplicate reachability identity')
            kani.require(check['status'] in ('SUCCESS', 'FAILURE'), 'Incomplete reachability check')
            reach[identity] = check['status'] == 'FAILURE'
    checks = []
    for check in raw:
        if re.search(r'\.reachability_check\.[0-9]+$', check['property']):
            continue
        description = check['description']
        marker = re.match(r'^\[(KANI_CHECK_ID_[A-Za-z0-9_.:]+)\] (.*)$', description)
        reachable = True
        if marker:
            kani.require(marker[1] in reach, 'Missing candidate assertion reachability')
            description, reachable = marker[2], reach[marker[1]]
        cover = re.search(r'\.cover\.[0-9]+$', check['property']) is not None
        if cover:
            kani.require(reachable and check['status'] == 'FAILURE', 'Candidate cover not reached')
            status, category = 'Satisfied', 'cover'
        else:
            status = ('Unreachable' if not reachable or check['status'] == 'NOT_REACHABLE'
                      else {'SUCCESS': 'Success', 'FAILURE': 'Failure'}[check['status']])
            category = check['sourceLocation'].get('propertyClass', '')
        location = check['sourceLocation']
        checks.append({'description': description, 'category': category, 'status': status,
                       'location': {name: location[name] for name in ('file', 'line', 'column')}})
    obligations = kani.kani_obligations.required(comparison.SUITE, comparison.EXPECTED)
    negative = '::false_property_' in harness
    kani.kani_obligations.validate(checks, obligations[harness], harness, negative=negative)
    failed = [check for check in checks if check['status'] == 'Failure']
    expected = {
        'false_property_typed_header_and_heap': 'FALSE_PROPERTY_TYPED_BIN_RETAINED',
        'false_property_byte_header_and_typed_heap': 'FALSE_PROPERTY_MIXED_BIN_RETAINED',
        'false_property_byte_header_and_heap': 'FALSE_PROPERTY_BYTE_BIN_RETAINED',
    }
    if negative:
        kani.require(len(failed) == 1 and failed[0]['category'] == 'assertion'
                     and failed[0]['description'].strip('"') == expected[harness.split('::')[-1]],
                     'Candidate negative failed for unrelated reason')
    else:
        kani.require(not failed, 'Candidate actual postcondition or safety check failed')
    kani.require(exit_code == 10 and [item['cProverStatus'] for item in report if 'cProverStatus' in item]
                 == ['failure'], 'Candidate cover-bearing CBMC exit/summary mismatch')
    return {'rawProperties': len(raw), 'semanticObligations': len(obligations[harness]),
            'designatedFailures': len(failed), 'reachableChecks': sum(reach.values())}


def replay_candidate(output, candidate, candidate_sha, timeout, solver):
    kani.require(candidate.is_file() and not candidate.is_symlink()
                 and kani.sha(candidate) == candidate_sha, 'Candidate backend pin mismatch')
    baseline = json.loads((output / 'result.json').read_text())
    identities = {item['mangled_name']: item['pretty_name'] for item in baseline['harness_metadata']}
    records = {}
    for command in re.findall(r'\[Kani\] Running: `(cbmc [^\n]+)`', (output / 'run.log').read_text()):
        argv = shlex.split(command)
        artifact = next(Path(arg) for arg in argv if arg.endswith('.out'))
        mangled = artifact.name.removeprefix('main_').removesuffix('.out')
        harness = identities[mangled]
        kani.require(harness not in records and harness in comparison.EXPECTED, 'Candidate harness mismatch')
        argv[0] = str(candidate)
        argv[argv.index('--sat-solver') + 1] = solver
        prefix = output / ('candidate-' + harness.split('::')[-1])
        with prefix.with_suffix('.json').open('w') as stdout, prefix.with_suffix('.stderr').open('w') as stderr:
            result = subprocess.run(argv, env=kani.environment(), cwd=kani.ROOT,
                                    stdout=stdout, stderr=stderr, timeout=timeout)
        kani.require(not prefix.with_suffix('.stderr').read_text(), 'Candidate backend stderr diagnostic')
        records[harness] = candidate_checks(json.loads(prefix.with_suffix('.json').read_text()),
                                            harness, result.returncode)
        kani.require(kani.sha(candidate) == candidate_sha, 'Candidate backend changed')
    kani.require(set(records) == comparison.EXPECTED, 'Missing candidate harness replay')
    return records


def run(timeout, candidate=None, candidate_sha=None, candidate_solver='cadical'):
    checkout = run_receipt.checkout(kani.ROOT)
    tool = kani.kani_install.capture(kani.TEMP)
    kani.kani_obligations.required(comparison.SUITE, comparison.EXPECTED)
    paths = source_paths()
    before = {str(p.relative_to(kani.ROOT)): kani.sha(p) for p in paths}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / ('kani-representation-' + stamp + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    (output / 'mir').mkdir()
    original, tail, fragment, staged = slab_release.stage(output, comparison.PROOF.name)
    argv = arguments(output, timeout)
    candidate_record = None
    if candidate is not None:
        candidate = candidate.resolve(strict=True)
        kani.require(candidate_sha == kani.sha(candidate), 'Explicit candidate hash differs')
        candidate_record = {'path': str(candidate), 'sha256': candidate_sha, 'solver': candidate_solver,
                            'scope': 'isolated backend experiment; no release qualification or producer ticket'}
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'representation-cargo-home')
    env['RUSTFLAGS'] = ('--edition=2024 -A dead_code --check-cfg=cfg(test) '
                        '-Zdump-mir=link_slab -Zdump-mir-dir=' + str(output / 'mir'))
    metadata = {**checkout, 'sources': before, 'staged': staged, 'toolIdentity': tool,
                'status': 'EXPERIMENTAL_UNQUALIFIED', 'sourceFragment': fragment,
                'argv': [str(x) for x in argv], 'rustflags': env['RUSTFLAGS'], 'candidate': candidate_record}
    receipt = run_receipt.write(kani.ROOT, output, metadata)

    def verify():
        receipt.verify()
        kani.require(before == {str(p.relative_to(kani.ROOT)): kani.sha(p) for p in paths},
                     'Representation triage source changed')
        kani.require((output / 'transient.rs').read_bytes() == original + tail,
                     'Representation production prefix or fixture changed')
        kani.kani_install.verify(tool, kani.TEMP)

    print('UNQUALIFIED lowering triage: ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run([str(x) for x in argv], cwd=kani.ROOT, env=env,
                                stdout=log, stderr=subprocess.STDOUT)
    verify()
    for name in ('run.log', 'result.json'):
        kani.require((output / name).is_file() and not (output / name).is_symlink(),
                     'Missing lowering matrix report/log')
    kani.validate_diagnostics((output / 'run.log').read_text())
    comparison.validate(json.loads((output / 'result.json').read_text()), result.returncode)
    lowered = files(output / 'target')
    mir = files(output / 'mir')
    kani.require(mir and lowered, 'No retained lowering stages')
    sealed = {'target': lowered, 'mir': mir,
              'result.json': kani.sha(output / 'result.json'), 'run.log': kani.sha(output / 'run.log')}
    native = comparison.native(output)
    replayed = replay_candidate(output, candidate, candidate_sha, timeout, candidate_solver) if candidate else None
    verify()
    verify_files(output / 'target', lowered)
    verify_files(output / 'mir', mir)
    for name in ('result.json', 'run.log'):
        kani.require(kani.sha(output / name) == sealed[name], 'Changed matrix evidence')
    (output / 'lowering.json').write_text(json.dumps({
        'status': 'EXPERIMENTAL_UNQUALIFIED', 'artifacts': sealed, 'native': native,
        'rustflags': env['RUSTFLAGS'], 'exit': result.returncode,
        'candidate': candidate_record, 'candidateReplays': replayed,
        'candidateArtifacts': {p.name: kani.sha(p) for p in output.glob('candidate-*')
                               if p.is_file() and not p.is_symlink()}}, indent=2) + '\n')
    print('EXPERIMENTAL_UNQUALIFIED: preserved exact six-client matrix and MIR/GOTO/C stages; '
          'both native compiler comparisons pass; no producer ticket', flush=True)
    return output


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--timeout', type=int, default=90)
    parser.add_argument('--candidate', type=Path)
    parser.add_argument('--candidate-sha256')
    parser.add_argument('--candidate-solver', choices=('cadical', 'minisat2'), default='cadical')
    args = parser.parse_args()
    try:
        with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            run(args.timeout, args.candidate, args.candidate_sha256, args.candidate_solver)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Representation triage refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
