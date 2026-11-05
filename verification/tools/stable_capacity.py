#!/usr/bin/env python3
"""Source-linked StableCapacity contracts and qualified stable64 adapter checks."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import uuid

import kani
from platform_providers import item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/stable/kani'
POSITIVE = {'stable_capacity::proofs::' + name for name in (
    'constructor_contract', 'growth_contract', 'cache_client_uses_checked_contracts')}
SUITES = {
    'direct': ('direct.rs', {'stable_capacity::proofs::' + name for name in (
        'actual_constructor_full_domain', 'actual_growth_full_domain')}),
    'direct-negative': ('direct_negative.rs', {
        'stable_capacity::proofs::negative_failed_growth_has_requested_capacity'}),
    'contracts-experimental': ('capacity.rs', POSITIVE),
    'bad-consumer': ('bad_consumer.rs', {'stable_capacity::proofs::negative_bad_consumer'}),
    'bad-producer': ('bad_producer.rs', {'stable_capacity::proofs::negative_bad_producer'}),
    'adapter': ('adapter.rs', {'adapter::proofs::' + name for name in (
        'actual_adapter_exclusive_growth', 'actual_adapter_stale_lease_physical_growth_witness')}),
    'adapter-negative': ('adapter_negative.rs', {
        'adapter::proofs::negative_lease_failure_rolls_back_physical_growth'}),
}
NEGATIVES = {
    'direct-negative': 'NEGATIVE_CONTROL_STABLE_FAILED_GROWTH',
    'adapter-negative': 'NEGATIVE_CONTROL_STABLE_PHYSICAL_ROLLBACK',
    'bad-consumer': 'NEGATIVE_CONTROL_STABLE_FAILED_GROWTH',
}


def run(suite, timeout):
    tool_identity = kani.kani_install.capture(kani.TEMP)
    proof, expected = SUITES[suite]
    kani.kani_obligations.required('stable-' + suite, expected)
    sources = [kani.PLATFORM / 'stable_capacity.rs', PROOFS / proof,
               PROOFS / 'capacity.rs', PROOFS / 'model.rs', Path(__file__), Path(kani.__file__),
               Path(kani.__file__).with_suffix('.toml'), *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]
    sources = list(dict.fromkeys(sources))
    sources += [kani.PLATFORM / 'profile.rs']
    if suite.startswith('adapter'):
        sources += [kani.PLATFORM / 'wasm.rs', kani.PLATFORM / 'memory/error.rs',
                    PROOFS / 'adapter_support.rs', Path(__file__).with_name('platform_providers.py')]
    before = {str(p.relative_to(ROOT)): kani.sha(p) for p in sources}
    profile = (kani.PLATFORM / 'profile.rs').read_text()
    kani.require(profile.count('pub const WASM_PAGE: usize = 65536;') == 1,
                 'Page constant differs from proof contract')
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-stable-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    original = sources[0].read_bytes()
    tail = b'' if suite.startswith('adapter') else ('\n#[cfg(kani)] mod proofs { include!('
        + json.dumps(str(PROOFS / proof)) + '); }\n').encode()
    staged = output / 'stable_capacity.rs'
    staged.write_bytes(original + tail)
    main = output / 'main.rs'
    text = 'const WASM_PAGE: usize = 65_536;\nmod stable_capacity;\n'
    adapter = None
    if suite.startswith('adapter'):
        wasm = (kani.PLATFORM / 'wasm.rs').read_text()
        bodies = '\n'.join(item(wasm, signature) for signature in (
            'pub struct StableMemory {', 'impl StableMemory {', 'unsafe impl Memory for StableMemory {'))
        adapter = output / 'adapter.rs'
        adapter.write_text('include!(' + json.dumps(str(PROOFS / 'adapter_support.rs')) + ');\n'
                           + bodies + '\n#[cfg(kani)] mod proofs { use super::*; include!('
                           + json.dumps(str(PROOFS / proof)) + '); }\n')
        text += '#[path=' + json.dumps(str(kani.PLATFORM / 'memory/error.rs')) + '] mod error;\nmod adapter;\n'
    main.write_text(text + 'fn main() {}\n')
    inputs = {'factory': kani.git(ROOT, 'rev-parse', 'HEAD'),
              'sdk': kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
              'sdkStatus': kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
              'scope': 'native64, full u64 arithmetic, verbatim capacity source; not Wasm ABI or VM',
              'sources': before, 'toolIdentity': tool_identity, 'stagedSourceSha256': kani.sha(staged),
              'exactProductionPrefixBytes': len(original)}
    staged_hashes = {str(p): kani.sha(p) for p in (main, staged, adapter) if p is not None}
    inputs['staged'] = staged_hashes
    if suite.startswith('adapter'):
        inputs['scope'] += '; exact complete StableMemory impl under explicit scalar stable64 model'
    (output / 'inputs.json').write_text(json.dumps(inputs, indent=2) + '\n')
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'stable-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    result = output / 'result.json'
    argv = [kani.LAUNCHER / 'kani', main, '--target-dir', output / 'target',
            '-Z', 'unstable-options',
            '--harness-timeout', str(timeout) + 's', '--export-json', result]
    if suite in ('contracts-experimental', 'bad-producer', 'bad-consumer'):
        argv += ['-Z', 'function-contracts', '-Z', 'stubbing']
    if suite in ('bad-consumer', 'bad-producer'):
        argv += ['--harness', next(iter(expected))]
    print('Running stable ' + suite + '; local output: ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        proc = subprocess.run([str(arg) for arg in argv], cwd=ROOT, env=env,
                              stdout=log, stderr=subprocess.STDOUT)
    kani.require(before == {str(p.relative_to(ROOT)): kani.sha(p) for p in sources},
                 'Input changed during proof')
    kani.require(staged.read_bytes() == original + tail, 'Production source staging changed')
    kani.require(staged_hashes == {p: kani.sha(Path(p)) for p in staged_hashes}, 'Staged input changed')
    qualified = suite in ('direct', 'direct-negative', 'adapter', 'adapter-negative')
    if qualified:
        kani.require('not enough arguments, inserting non-deterministic value'
                     not in (output / 'run.log').read_text(), 'Unqualified backend argument warning')
    kani.require(result.is_file(), 'No report; inspect run.log')
    report = json.loads(result.read_text())
    key = 'stable-' + suite
    kani.EXPECTED_HARNESSES[key] = expected
    if suite in NEGATIVES:
        kani.NEGATIVE_CONTROLS[key] = NEGATIVES[suite]
    if suite == 'bad-producer':
        # Exact expression, function and source clause: unrelated failures cannot qualify.
        checks = [check for item in report['verification_results']['results'] for check in item['checks']]
        failures = [check for check in checks if check['status'] == 'Failure']
        check_bad_producer(failures)
        kani.NEGATIVE_CONTROLS[key] = BAD_PRODUCER_DESCRIPTION
    kani.kani_install.verify(tool_identity, kani.TEMP)
    summary = kani.validate_report(report, key, proc.returncode)
    print(json.dumps({'suite': key, 'qualified': qualified,
                      'status': 'EXPECTED_COUNTEREXAMPLE' if key in kani.NEGATIVE_CONTROLS else 'PASS',
                      'summary': summary, 'output': str(output)}, indent=2))
    return summary


BAD_PRODUCER_DESCRIPTION = '|result: &Observation| transition_matches(*result, old, request, response)'


def check_bad_producer(failures):
    proof = PROOFS / 'bad_producer.rs'
    clause = '#[kani::ensures(' + BAD_PRODUCER_DESCRIPTION + ')]'
    lines = proof.read_text().splitlines()
    kani.require(lines.count(clause) == 1, 'Negative producer clause changed')
    expected_line = str(lines.index(clause) + 1)
    kani.require(len(failures) == 1, 'Wrong producer must fail only its exact postcondition')
    failed = failures[0]
    kani.require(failed['category'] == 'assertion'
                 and failed['description'] == BAD_PRODUCER_DESCRIPTION
                 and failed['function'] == 'stable_capacity::proofs::wrong_growth::{closure#2}'
                 and Path(failed['location']['file']).resolve() == proof.resolve()
                 and failed['location']['line'] == expected_line,
                 'Wrong producer must fail exactly its checked postcondition')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=SUITES, nargs='?', default='direct')
    parser.add_argument('--timeout', type=int, default=180)
    options = parser.parse_args()
    with (kani.TEMP / '.stable-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        run(options.suite, options.timeout)


if __name__ == '__main__':
    main()
