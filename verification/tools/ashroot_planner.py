#!/usr/bin/env python3
"""Bounded actual Ashroot planner checks; no engine or collection-owner theorem."""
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
import equality_bridge
from platform_providers import item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/ashroot/kani'
MANIFEST = PROOFS / 'obligations.toml'
SUITES = {'probe': ('probe.rs', {'proofs::probe::actual_cycle_probe'})}
NEGATIVES = {}


def declaration(source, signature):
    body = item(source, signature)
    start = source.index(signature)
    attribute = source.rfind('#[derive(', 0, start)
    kani.require(attribute >= 0 and source[attribute:start].count('\n') == 1,
                 'Declaration needs exactly its original derive: ' + signature)
    return source[attribute:start] + body


def context(source):
    # Only an unused foreign Error payload needs a type-context model. No branch,
    # collection, allocation or whole-planner behavior is substituted.
    alias = 'pub type Result<T> = core::result::Result<T, Error>;'
    kani.require(source.count(alias) == 1, 'Result alias changed')
    return ('mod cdk_rsx_store { #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Error {} }\n'
            + alias + '\n' + '\n'.join(declaration(source, signature) for signature in (
                'pub enum Error {', 'pub enum DeleteRule {',
                'pub struct Limits {', 'pub struct RowId<K> {')) + '\n')


def stage(output, suite):
    original = (ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs').read_bytes()
    (output / 'planner.rs').write_bytes(original)
    (output / 'context.rs').write_text(context((ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs').read_text()))
    (output / 'main.rs').write_text('include!("context.rs");\nmod planner;\n'
        '#[cfg(kani)] mod proofs { include!(' + json.dumps(str(PROOFS / 'support.rs')) + ');\n'
        'mod ' + suite.replace('-', '_') + ' { include!('
        + json.dumps(str(PROOFS / SUITES[suite][0])) + '); } }\nfn main() {}\n')
    return {name: kani.sha(output / name) for name in ('main.rs', 'context.rs', 'planner.rs')}


def obligations(suite):
    return inventory.required(suite, SUITES[suite][1],
        manifest=tomllib.loads(MANIFEST.read_text()), proof_root=PROOFS)


def validate_report(report, suite, exit_code):
    kani.require(report['tools']['kani'] == kani.PIN['version']
        and report['tools']['rustc'] == kani.PIN['rustc_version']
        and report['tools']['cbmc'].startswith(kani.PIN['cbmc_version'] + ' ')
        and report['metadata']['target'] == kani.PIN['target'], 'Unexpected planner tool/target')
    required = obligations(suite)
    section = report['verification_results']
    summary, results = section['summary'], section['results']
    count = len(required)
    kani.require(summary['status'] == 'completed'
        and summary['executed'] == count and summary['total_harnesses'] == count,
        'Incomplete planner summary')
    kani.require(isinstance(results, list) and len(results) == count
        and {result['harness_id'] for result in results} == set(required),
        'Missing, duplicate or extra planner harness')
    negative = suite in NEGATIVES
    failures = []
    for result in results:
        kani.require(result['status'] == ('Failure' if negative else 'Success'),
                     'Planner harness did not complete as expected')
        checks = result['checks']
        kani.require(isinstance(checks, list) and checks, 'Planner harness lacks checks')
        inventory.validate(checks, required[result['harness_id']], result['harness_id'], negative=negative)
        for check in checks:
            if check['category'] == 'cover':
                kani.require(check['status'] == 'Satisfied', 'Planner witness not reachable')
            else:
                kani.require(check['status'] in ('Success', 'Unreachable', 'Failure') if negative
                    else check['status'] in ('Success', 'Unreachable'), 'Unexpected planner safety status')
            if check['status'] == 'Failure':
                failures.append(check)
    if negative:
        kani.require(exit_code == 1 and summary['successful'] == 0 and summary['failed'] == count
            and len(failures) == 1 and failures[0]['category'] == 'assertion'
            and failures[0]['description'].strip('"') == NEGATIVES[suite],
            'Planner control must fail only its designated assertion')
    else:
        kani.require(exit_code == 0 and summary['successful'] == count and summary['failed'] == 0,
                     'Planner verification did not pass')
    return summary


def run(suite, timeout):
    obligations(suite)
    identities = run_receipt.checkout(ROOT)
    identity = kani.kani_install.capture(kani.TEMP)
    sources = [ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs', ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs',
        *sorted(PROOFS.glob('*')), Path(__file__), *run_receipt.INPUTS,
        Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
        Path(__file__).with_name('platform_providers.py'),
        *inventory.INPUTS, *kani.kani_install.INPUTS]
    before = {str(path.relative_to(ROOT)): kani.sha(path) for path in dict.fromkeys(sources)}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-ashroot-planner-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged = stage(output, suite)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'ashroot-planner-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
        '--export-json', output / 'result.json']
    if suite in NEGATIVES:
        command += ['--harness', next(iter(SUITES[suite][1]))]
    receipt = run_receipt.write(ROOT, output, {**identities, 'sources': before,
        'staged': staged, 'toolIdentity': identity, 'command': list(map(str, command)),
        'environment': {key: env[key] for key in ('RUSTFLAGS', 'CARGO_HOME', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')},
        'scope': 'native64; actual complete typed Vec/BTreeSet planner; finite immutable owned Graph; '
                 'unused foreign Error payload type-context model; std/Kani collection semantics; '
                 'same database gate through later commit required; no engine ownership, VM or commit theorem'})
    print('Ashroot planner ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run(list(map(str, command)), cwd=ROOT, env=env,
            stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    kani.require(before == {name: kani.sha(ROOT / name) for name in before}, 'Planner input changed')
    kani.kani_install.verify(identity, kani.TEMP)
    kani.require((output / 'planner.rs').read_bytes() == (ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs').read_bytes(),
                 'Planner is not exact actual source')
    for name in ('result.json', 'run.log'):
        kani.require(run_receipt.regular(output / name), 'Missing or symlinked planner output: ' + name)
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, process.returncode)
    print(json.dumps({'suite': suite, 'status': 'EXPECTED_COUNTEREXAMPLE' if suite in NEGATIVES else 'PASS',
        'summary': summary, 'output': str(output)}, indent=2), flush=True)
    return output


NATIVE_POSITIVES = {
    'native::' + name for name in (
        'cascade_masks_complete_closure', 'grouped_nullifications_and_deleted_filter',
        'exact_row_edge_byte_budgets', 'roots_count_before_identity_deduplication',
        'immediate_restrict_including_deleted_identity',
        'error_precedence_zero_roots_edges_presence_and_restrict',
        'callback_refusal_survives_swallowed_callback_and_graph_error',
        'exact_presence_contract_missing_parent_and_child')}
NATIVE_NEGATIVES = {
    'missed-cascade': ('negative_missed_cascade', 'NEGATIVE_CONTROL_ASHROOT_MISSED_CASCADE'),
    'duplicate-row': ('negative_duplicate_deleted_row', 'NEGATIVE_CONTROL_ASHROOT_DUPLICATE_ROW'),
    'nullify-deleted': ('negative_nullify_deleted', 'NEGATIVE_CONTROL_ASHROOT_NULLIFY_DELETED'),
    'final-bytes': ('negative_final_length_byte_budget', 'NEGATIVE_CONTROL_ASHROOT_FINAL_BYTES_ONLY'),
    'refusal': ('negative_graph_error_overrides_refusal', 'NEGATIVE_CONTROL_ASHROOT_REFUSAL_OVERWRITTEN'),
}


def native_stage(output):
    (output / 'planner.rs').write_bytes((ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs').read_bytes())
    (output / 'context.rs').write_text(context((ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs').read_text()))
    (output / 'main.rs').write_text('include!("context.rs");\nmod planner;\n'
        '#[cfg(test)] mod native { include!(' + json.dumps(str(PROOFS / 'support.rs'))
        + '); include!(' + json.dumps(str(PROOFS / 'native.rs')) + '); }\n')
    return {name: kani.sha(output / name) for name in ('main.rs', 'context.rs', 'planner.rs')}


def validate_native(log, returncode, control=None):
    observed = re.findall(r'^test (native::[a-z_]+) \.\.\. (ok|FAILED)$', log, re.M)
    expected = NATIVE_POSITIVES if control is None else {'native::' + NATIVE_NEGATIVES[control][0]}
    kani.require(len(observed) == len(expected) and {name for name, _ in observed} == expected,
                 'Missing, extra or duplicate native planner test')
    if control is None:
        kani.require(returncode == 0 and all(status == 'ok' for _, status in observed),
                     'Native planner positive failed')
        kani.validate_diagnostics(log)
    else:
        message = NATIVE_NEGATIVES[control][1]
        kani.require(returncode == 101 and all(status == 'FAILED' for _, status in observed)
            and log.count(message) == 1 and len(re.findall(r"panicked at", log)) == 1,
            'Native planner control must fail only its designated assertion')
        # Permit only this expected assertion panic; all other fatal diagnostics
        # still fail admission, including compiler errors and signal failures.
        cleaned = '\n'.join(line for line in log.splitlines()
                            if 'panicked at' not in line and message not in line)
        kani.validate_diagnostics(cleaned)
    return {'tests': len(observed), 'status': 'PASS_NATIVE' if control is None else 'EXPECTED_NATIVE_COUNTEREXAMPLE'}


def native_run(control=None):
    run_receipt.checkout(ROOT)
    compiler = equality_bridge.production_compiler()
    env = kani.environment()
    env['RUSTC'] = str(compiler)
    version = subprocess.check_output([str(compiler), '--version'], env=env, text=True).strip()
    kani.require(version == equality_bridge.VERSIONS['production'], 'Unexpected production compiler')
    compiler_sha = kani.sha(compiler)
    sources = [ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs', ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs',
        *sorted(PROOFS.glob('*')), Path(__file__), *run_receipt.INPUTS,
        Path(equality_bridge.__file__), Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
        Path(__file__).with_name('platform_providers.py')]
    before = {str(path.relative_to(ROOT)): kani.sha(path) for path in dict.fromkeys(sources)}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-ashroot-native-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged = native_stage(output)
    binary = output / 'planner-tests'
    command = [compiler, '--edition=2024', '--target', kani.PIN['target'], '--test',
        '-A', 'dead_code', '--check-cfg=cfg(kani)', output / 'main.rs', '-o', binary]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged,
        'compiler': {'path': str(compiler), 'version': version, 'sha256': compiler_sha},
        'command': list(map(str, command)), 'control': control,
        'scope': 'production-compiler native actual complete planner fixtures; not formal full-planner proof; '
                 'complete finite immutable Graph; std collection/allocator and lawful u8 order premises; no commit or engine theorem'})
    print('Ashroot native ' + (control or 'positive') + ': ' + str(output), flush=True)
    compiled = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, text=True,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (output / 'compile.log').write_text(compiled.stdout)
    kani.require(compiled.returncode == 0, 'Native planner compile failed: ' + str(output / 'compile.log'))
    kani.validate_diagnostics(compiled.stdout)
    binary_sha = kani.sha(binary)
    listed = subprocess.run([str(binary), '--list', '--format', 'terse'], cwd=output, env=env,
        text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    names = {line[:-6] for line in listed.stdout.splitlines() if line.endswith(': test')}
    all_names = NATIVE_POSITIVES | {'native::' + item[0] for item in NATIVE_NEGATIVES.values()}
    kani.require(listed.returncode == 0 and names == all_names
        and len([line for line in listed.stdout.splitlines() if line.endswith(': test')]) == len(all_names),
        'Native planner binary test inventory changed')
    selected = ['--skip', 'negative_'] if control is None else ['--exact', 'native::' + NATIVE_NEGATIVES[control][0]]
    process = subprocess.run([str(binary), '--test-threads=1', *selected], cwd=output, env=env,
        text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (output / 'run.log').write_text(process.stdout)
    receipt.verify()
    kani.require(before == {name: kani.sha(ROOT / name) for name in before}, 'Native planner source changed')
    kani.require(kani.sha(compiler) == compiler_sha and kani.sha(binary) == binary_sha,
                 'Native compiler or test binary changed')
    summary = validate_native(process.stdout, process.returncode, control)
    print(json.dumps({**summary, 'output': str(output)}, indent=2), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('probe', 'native', 'native-controls', 'native-all', *NATIVE_NEGATIVES),
                        nargs='?', default='native-all')
    parser.add_argument('--timeout', type=int, default=180)
    args = parser.parse_args()
    kani.TEMP.mkdir(exist_ok=True)
    with (kani.TEMP / '.ashroot-planner-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'probe':
            run('probe', args.timeout)
        else:
            if args.suite in ('native', 'native-all'):
                native_run()
            if args.suite in ('native-controls', 'native-all'):
                for control in NATIVE_NEGATIVES:
                    native_run(control)
            elif args.suite in NATIVE_NEGATIVES:
                native_run(args.suite)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, KeyError, ValueError) as error:
        print('Ashroot planner proof refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
