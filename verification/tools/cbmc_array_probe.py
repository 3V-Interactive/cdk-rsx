#!/usr/bin/env python3
"""Diagnose nested-array writes; never issue an allocator producer ticket."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import shutil
import subprocess
import uuid

import kani
import native_witness
import run_receipt

SOURCE = kani.ROOT / 'verification/proofs/allocator/native/narrow_array_write.c'
WIDTHS = {'u8': 'unsigned char', 'u16': 'unsigned short',
          'u32': 'unsigned int', 'u64': 'unsigned long long'}
SAFETY = ['--bounds-check', '--pointer-check', '--pointer-overflow-check',
          '--signed-overflow-check', '--unsigned-overflow-check',
          '--div-by-zero-check', '--unwinding-assertions', '--object-bits', '16']


def properties(raw, code, expected):
    report = json.loads(raw)
    kani.require(isinstance(report, list), 'Array probe lacks a CBMC message list')
    kani.require(not any(item.get('messageType') == 'ERROR' for item in report),
                 'Array probe has a compiler/backend error')
    batches = [item['result'] for item in report if 'result' in item]
    kani.require(len(batches) == 1 and batches[0], 'Array probe lacks complete properties')
    checks = batches[0]
    kani.require(len({item['property'] for item in checks}) == len(checks),
                 'Duplicate array probe property')
    kani.require(all(item['status'] in ('SUCCESS', 'FAILURE', 'NOT_REACHABLE')
                     for item in checks), 'Incomplete array probe property')
    mains = [item for item in checks if item.get('description') == expected]
    kani.require(len(mains) == 1 and mains[0]['status'] in ('SUCCESS', 'FAILURE'),
                 'Missing or unreachable designated array assertion')
    failed = [item for item in checks if item['status'] == 'FAILURE']
    kani.require((code == 0 and not failed) or
                 (code == 10 and failed == mains), 'Unrelated array probe failure')
    statuses = [item['cProverStatus'] for item in report if 'cProverStatus' in item]
    kani.require(statuses == ['success' if code == 0 else 'failure'],
                 'Array probe exit/summary mismatch')
    return {'checks': len(checks), 'assertion': mains[0]['status'], 'exit': code}


def classification(correct, incorrect):
    pair = correct['assertion'], incorrect['assertion']
    kani.require(pair in (('SUCCESS', 'FAILURE'), ('FAILURE', 'SUCCESS')),
                 'Array probe lacks an independent true/false distinction')
    return 'correct' if pair[0] == 'SUCCESS' else 'incorrect-retained-old'


def run(candidate=None, candidate_sha=None, expect_fixed=False):
    run_receipt.checkout(kani.ROOT)
    tool = kani.kani_install.capture(kani.TEMP)
    binary = (candidate or kani.KANI / 'bin/cbmc').resolve(strict=True)
    kani.require(run_receipt.regular(binary), 'Invalid diagnostic CBMC binary')
    digest = kani.sha(binary)
    if candidate:
        kani.require(candidate_sha == digest, 'Candidate CBMC hash differs from explicit pin')
    paths = [SOURCE, Path(__file__), Path(run_receipt.__file__), Path(kani.__file__),
             Path(kani.__file__).with_suffix('.toml'), Path(native_witness.creusot.__file__),
             *native_witness.INPUTS, *kani.kani_install.INPUTS]
    before = {str(path.relative_to(kani.ROOT)): kani.sha(path) for path in dict.fromkeys(paths)}
    env = kani.environment()
    compiler = Path(shutil.which('cc', path=env['PATH'])).resolve(strict=True)
    compiler_digest = kani.sha(compiler)
    version = subprocess.check_output([str(binary), '--version'], env=env, text=True).strip()
    native_version = subprocess.check_output([str(compiler), '--version'], env=env, text=True)
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / ('cbmc-array-' + stamp + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    source = output / SOURCE.name
    source.write_bytes(SOURCE.read_bytes())
    receipt = run_receipt.write(kani.ROOT, output, {'sources': before,
        'staged': {source.name: kani.sha(source)}, 'toolIdentity': tool,
        'cbmc': {'path': str(binary), 'sha256': digest, 'version': version},
        'nativeCompiler': {'path': str(compiler), 'sha256': compiler_digest, 'version': native_version},
        'safetyArguments': SAFETY, 'candidate': bool(candidate), 'expectFixed': expect_fixed,
        'scope': 'defined C nested-array diagnostic and finite native execution; '
                 'not an allocator theorem, Kani qualification, or whole verifier soundness result'})

    def unchanged():
        receipt.verify()
        kani.require(before == {str(path.relative_to(kani.ROOT)): kani.sha(path) for path in paths},
                     'Array probe source changed')
        kani.require(kani.sha(binary) == digest and kani.sha(compiler) == compiler_digest,
                     'Array probe compiler changed')
        kani.kani_install.verify(tool, kani.TEMP)

    print('UNQUALIFIED array diagnostic: ' + str(output), flush=True)
    records = {}
    for layout in ('flat', 'record', 'bare'):
        for width, row_type in WIDTHS.items():
            for columns in (3, 77):
                for byte_address in (False, True):
                    label = f'{layout}-{width}-{columns}-' + ('byte' if byte_address else 'typed')
                    folder = output / label
                    folder.mkdir()
                    defines = ['-DROW_TYPE=' + row_type, '-DCOLUMNS=' + str(columns)]
                    if layout != 'flat':
                        defines.append('-D' + ('RECORD_ARRAY' if layout == 'record' else 'BARE_ARRAY'))
                    if byte_address:
                        defines.append('-DBYTE_ADDRESS')
                    results = {}
                    for entry, assertion in (('correct', 'NARROW_ROW_WRITE'),
                                             ('incorrect', 'NARROW_ROW_RETAINED_OLD')):
                        command = [str(binary), str(source), *defines, '--function', entry,
                                   *SAFETY, '--json-ui']
                        with (folder / (entry + '.json')).open('w') as stdout, \
                             (folder / (entry + '.stderr')).open('w') as stderr:
                            result = subprocess.run(command, env=env, cwd=output,
                                stdout=stdout, stderr=stderr, timeout=60)
                        results[entry] = properties((folder / (entry + '.json')).read_text(),
                                                   result.returncode, assertion)
                        executable = folder / ('native-' + entry)
                        command = [str(compiler), str(source), *defines, '-DNATIVE',
                                   '-std=c11', '-Wall', '-Wextra', '-Werror', '-o', str(executable)]
                        if entry == 'incorrect':
                            command.append('-DFALSE_POST')
                        built = subprocess.run(command, env=env, text=True, capture_output=True, timeout=60)
                        kani.require(built.returncode == 0 and not built.stderr,
                                     'Native array witness did not compile cleanly')
                        executable_hash = native_witness.executable_hash(executable)
                        ran = subprocess.run([str(executable)], env=env, text=True,
                                             capture_output=True, timeout=10)
                        native_witness.executable_hash(executable, executable_hash)
                        (folder / (entry + '.native.json')).write_text(json.dumps({
                            'compile': built.returncode, 'exit': ran.returncode,
                            'stdout': ran.stdout, 'stderr': ran.stderr, 'binary_sha256': executable_hash}))
                        kani.require(not ran.stdout and
                            (ran.returncode, ran.stderr) == ((0, '') if entry == 'correct'
                                else (101, 'NARROW_ROW_RETAINED_OLD\n')),
                            'Native array control failed for an unrelated reason')
                    results['classification'] = classification(results['correct'], results['incorrect'])
                    records[label] = results
                    unchanged()
    if expect_fixed:
        kani.require(all(record['classification'] == 'correct' for record in records.values()),
                     'Candidate still misrepresents an array write')
    else:
        kani.require(records['flat-u8-77-typed']['classification'] == 'incorrect-retained-old'
                     and records['flat-u32-77-typed']['classification'] == 'correct',
                     'Pinned diagnostic behavior changed; investigate before updating expectations')
    unchanged()
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in output.rglob('*')
                 if path.is_file()}
    (output / 'diagnostic.json').write_text(json.dumps({'status': 'EXPERIMENTAL_UNQUALIFIED',
        'matrix': records, 'artifacts': artifacts}, indent=2) + '\n')
    print('EXPERIMENTAL_UNQUALIFIED: array/native diagnostic complete; no producer ticket', flush=True)
    return output


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--candidate', type=Path)
    parser.add_argument('--candidate-sha256')
    parser.add_argument('--expect-fixed', action='store_true')
    args = parser.parse_args()
    with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        run(args.candidate, args.candidate_sha256, args.expect_fixed)
