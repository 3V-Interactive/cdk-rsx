#!/usr/bin/env python3
"""Actual recursive Store retirement over a supplied real typed-owner forest."""
from pathlib import Path
import argparse
import fcntl
import hashlib
import json
import subprocess
import sys
import tomllib
import uuid

import kani
import run_receipt
import store_children as lower
from provider_resource import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/store-retirement'
MANIFEST = Path(__file__).with_suffix('.toml')
STORE = lower.STORE
SDK = lower.SDK
SUITES = {
    'converted-leaf': ('converted_leaf.rs', 'actual_nonunit_child_conversion_replaces_pending_destructor'),
    'converted-leaf-negative': ('converted_leaf_negative.rs', 'negative_nonunit_child_keeps_old_pending_destructor'),
    'adoption-negative': ('adoption_negative.rs', 'negative_nonunit_parent_omission_is_not_pending'),
    'adoption': ('adoption.rs', 'actual_nonunit_parent_conversion_adopts_and_omits'),
    'step': ('positive.rs', 'actual_parent_retirement_step_enqueues_owned_descendant'),
    'drain': ('drain.rs', 'actual_leaf_pending_drain_preserves_other_typed_owners'),
    'drain-negative': ('drain_negative.rs', 'negative_leaf_pending_drain_uses_no_destructor'),
    'step-negative': ('negative.rs', 'negative_parent_retirement_loses_descendant'),
}
NEGATIVES = {'step-negative': 'NEGATIVE_CONTROL_STORE_RECURSIVE_RETIREMENT',
    'drain-negative': 'NEGATIVE_CONTROL_STORE_DESCENDANT_DRAIN',
    'adoption-negative': 'NEGATIVE_CONTROL_STORE_NONUNIT_OMISSION',
    'converted-leaf-negative': 'NEGATIVE_CONTROL_STORE_TARGET_DESTRUCTOR'}
# Leaf drain has exactly one owner then empty pop; default safety checks stay on.
LOOP_BOUNDS = lower.LOOP_BOUNDS.replace(':6', ':2').replace(':7', ':2') + ',_RNvMsb_NtCs92CoSSnyEbs_4main5scopeNtB5_7Context23selected_retire_pending.0:2'
SCOPE = ('native64 bounded actual Store pending-iteration decomposition, release, typed PhysicalCell '
    'destruction, ChildSlot drop and retiring over supplied four-cell root/parent/descendant/sibling ownership; '
    'step checks parent destruction and exact live descendant enqueue, does not drain descendant; '
    'separate actual one-owner pending-loop drain supplies a different three-cell initialized root/orphan/sibling '
    'forest and checks exact orphan destruction and old-binding refusal, not a shared trace or arbitrary '
    'identity-renaming theorem; real Global-backed allocation, reviewed six-entry live-extent observer, '
    'original typed pointers supply independent ownership, borrowed actual Context in ManuallyDrop, '
    'native TLS Active and empty actual FrameRecords; surviving root/sibling retained; no supplied-tree '
    'constructor/clear history, full two-generation finish loop, Context Drop/record finalization, '
    'arbitrary trees, Nyxus refinement, Wasm ABI or IC theorem; separate supplied three-cell actual '
    'nonunit parent conversion adopts one child and omits one, stops before pending drain, no combined '
    'nested child conversion history; separate actual create/nonunit-empty-children to unit-target detached '
    'conversion checks pending-destructor replacement and target drain, with one native Box neighbor')


def require(ok, message):
    kani.require(ok, 'Store retirement: ' + message)


def register():
    for suite, (_, name) in SUITES.items():
        kani.EXPECTED_HARNESSES['store-retirement-' + suite] = {'proofs::' + name}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['store-retirement-' + suite] = marker


def replace_once(source, old, new):
    require(source.count(old) == 1, 'source anchor changed: ' + old)
    return source.replace(old, new)


def context():
    source, fragments = lower.context()
    scope = (STORE / 'scope.rs').read_text()
    finish = complete_item(complete_item(scope, "impl<'i> Context<'i>"), '    fn finish(&self)')
    loop = complete_item(finish, '        loop {')
    fragments.append(loop)
    step = replace_once(loop, '        loop {', '    fn selected_pending_step(&self) -> bool {')
    step = replace_once(step, 'let Some(entry) = entry else { break };',
        'let Some(entry) = entry else { return false };')
    step = step[:-1] + '    true\n    }'
    anchor = 'include!(' + json.dumps(str(lower.lower.PROOFS / 'kani/carrier.rs')) + ');'
    adapter = "\nimpl<'i> Context<'i> {\n" + step + "\n}\ninclude!(" + json.dumps(str(PROOFS / 'kani/step.rs')) + ');'
    return replace_once(source, anchor, anchor + adapter), fragments


def sources():
    return list(dict.fromkeys([*lower.sources(), SDK / 'cdk-rsx-memory-abi/src/rooted.rs',
        *sorted(path for path in PROOFS.rglob('*') if path.is_file())]))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def staged(suite):
    source, fragments = context()
    source += '\ninclude!(' + json.dumps(str(lower.PROOFS / 'kani/support.rs')) + ');\n'
    source += '\ninclude!(' + json.dumps(str(PROOFS / 'kani/conversion_support.rs')) + ');\n'
    source += '#[cfg(kani)] mod proofs { use super::*; include!(' + json.dumps(str(PROOFS / 'kani' / SUITES[suite][0])) + '); }\nfn main() {}\n'
    return {'main.rs': source.encode()}, fragments


def stage(output, suite):
    files, fragments = staged(suite)
    for name, contents in files.items():
        (output / name).write_bytes(contents)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite):
    files, _ = staged(suite)
    require({path.name for path in output.glob('*.rs')} == set(files)
        and all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
        for name, contents in files.items()), 'exact selected source changed')


def body_files():
    files, _ = staged('step')
    files['main.rs'] = replace_once(files['main.rs'].decode(),
        '    unsafe { backend::destroy::<M>(old.pointer) };', '    // mutated: subtree destruction omitted').encode()
    return files


def expected_command(output, suite):
    command = list(map(str, [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json',
        '--harness', 'proofs::' + SUITES[suite][1]]))
    bounds = LOOP_BOUNDS
    if suite.startswith('converted-leaf'):
        name = SUITES[suite][1]
        find = ('_RINvXs2Q_NtNtCs8xvirJzNMvV_4core5slice4iterINtB7_7IterMutNtNtCs92CoSSnyEbs_4main5scope7PendingENtNtNtNtBb_4iter6traits8iterator8Iterator4findNCINvMs0_BV_NtBV_7Context7convertNtBX_4NodeNtBX_7NewLeafNvBX_12convert_nodeNCNCNvNtBX_6proofs'
            + str(len(name)) + name + '00Es6_0EBX_.0:2')
        bounds += ',' + find
    return command + ['--cbmc-args', '--unwindset', bounds]


ENV_KEYS = ('CARGO_HOME', 'CARGO_TARGET_DIR', 'CARGO_NET_OFFLINE', 'CARGO_BUILD_JOBS',
    'RUSTFLAGS', 'RUSTC', 'CARGO', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN', 'RUSTUP_AUTO_INSTALL',
    'KANI_HOME', 'XDG_CACHE_HOME', 'XDG_CONFIG_HOME', 'HOME', 'PATH', 'TMPDIR', 'LANG', 'LC_ALL',
    'LD_LIBRARY_PATH', 'LD_PRELOAD', 'LD_AUDIT', 'RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER',
    'CARGO_ENCODED_RUSTFLAGS', 'CARGO_BUILD_TARGET', 'PYTHONDONTWRITEBYTECODE')


def selected_environment():
    existing = kani.environment()
    env = {key: existing[key] for key in ENV_KEYS if key in existing}
    env.update(CARGO_HOME=str(kani.TEMP / 'store-retirement-kani-cargo-home'),
        RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)',
        CARGO_BUILD_JOBS='1', CARGO_NET_OFFLINE='true')
    return env


def recorded_environment():
    env = selected_environment()
    return {key: env.get(key) for key in ENV_KEYS}


def validate_report(report, suite, code, manifest):
    key = 'store-retirement-' + suite
    summary = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
        designated = [item for rows in required.values() for item in rows
            if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks']
            if check['status'] == 'Failure']
        require(len(designated) == len(failed) == 1 and
            kani.kani_obligations.check_identity(failed[0]) == designated[0], 'negative failed away from designated assertion')
    return summary


def directory(label):
    output = kani.TEMP / ('store-retirement-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def seal(output, record):
    require(not (output / 'completed.json').exists(), 'completion already exists')
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in output.iterdir() if path.is_file()}
    (output / 'completed.json').write_text(json.dumps({**record, 'artifacts': artifacts}, indent=2) + '\n')
    return kani.sha(output / 'completed.json')


def run(suite):
    register()
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    manifest = tomllib.loads(MANIFEST.read_text())
    key = 'store-retirement-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed during authentication')
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = selected_environment()
    command = expected_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments], 'scope': SCOPE,
        'suite': suite, 'command': command, 'manifest_sha256': kani.sha(MANIFEST),
        'environment': recorded_environment(), 'cwd': str(ROOT)})
    print('Store retirement', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'process.json').write_text(json.dumps({'command': command, 'child_exit_code': result.returncode}, indent=2) + '\n')
    receipt.verify()
    require(snapshot(paths) == before, 'input changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)
    require(all(run_receipt.regular(output / name) for name in ('result.json', 'run.log')), 'missing formal output')
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    digest = seal(output, {'kind': 'kani', 'child_exit_code': result.returncode, 'summary': summary,
        'status': kani.result_status(key)})
    print(json.dumps({'suite': suite, 'output': str(output), 'completion_sha256': digest,
        'child_exit_code': result.returncode, 'summary': summary, 'status': kani.result_status(key)}), flush=True)
    return output, digest


def body_control():
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    output = directory('destruction-body')
    files = body_files()
    for name, contents in files.items(): (output / name).write_bytes(contents)
    files = {name: kani.sha(output / name) for name in files}
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed before body admission')
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'control': 'resealed actual typed destruction'})
    try:
        verify_stage(output, 'step')
    except RuntimeError as error:
        require(str(error) == 'Store retirement: exact selected source changed', 'unrelated body rejection')
        receipt.verify()
        require(snapshot(paths) == before, 'body input changed')
        digest = seal(output, {'kind': 'body', 'suite': 'step', 'status': 'EXPECTED_SOURCE_REJECTION'})
        print('STORE_RETIREMENT_BODY_REJECTION', output, digest, flush=True)
        return output, digest
    raise RuntimeError('changed destruction body admitted')


def reconsume(output, expected_seal):
    output = Path(output)
    require(run_receipt.regular(output / 'completed.json') and kani.sha(output / 'completed.json') == expected_seal,
        'completion seal changed')
    record = json.loads((output / 'completed.json').read_text())
    expected_artifacts = {'main.rs', 'inputs.json'} if record['kind'] == 'body' else {
        'main.rs', 'inputs.json', 'run.log', 'result.json', 'process.json'}
    require(set(record['artifacts']) == expected_artifacts, 'artifact inventory changed')
    require(all(run_receipt.regular(output / name) and kani.sha(output / name) == value
        for name, value in record['artifacts'].items()), 'sealed artifact changed')
    inputs = json.loads((output / 'inputs.json').read_text())
    require(run_receipt.checkout(ROOT) == {key: inputs[key] for key in ('factory', 'sdk', 'factory_status', 'sdk_status')},
        'checkout changed')
    require(snapshot(sources()) == inputs['sources'], 'source changed')
    run_receipt.verify_staged(output, inputs['staged'])
    if record['kind'] == 'body':
        require(record['suite'] == 'step' and record['status'] == 'EXPECTED_SOURCE_REJECTION'
            and inputs['control'] == 'resealed actual typed destruction', 'body metadata changed')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
            for name, contents in body_files().items()), 'body is not exact designated destruction mutation')
        try:
            verify_stage(output, record['suite'])
        except RuntimeError as error:
            require(str(error) == 'Store retirement: exact selected source changed', 'wrong body rejection')
            return record
        raise RuntimeError('body control was admitted')
    require(record['kind'] == 'kani', 'unknown completion kind')
    register()
    key = 'store-retirement-' + inputs['suite']
    require(record['status'] == kani.result_status(key), 'result scope/status changed')
    _, fragments = staged(inputs['suite'])
    require(inputs['scope'] == SCOPE and inputs['manifest_sha256'] == kani.sha(MANIFEST)
        and inputs['sourceFragments'] == [hashlib.sha256(item.encode()).hexdigest() for item in fragments],
        'scope/fragment/manifest binding changed')
    require(inputs['command'] == expected_command(output, inputs['suite']) and inputs['cwd'] == str(ROOT),
        'recorded command/profile changed')
    require(inputs['environment'] == recorded_environment(), 'recorded environment/profile changed')
    verify_stage(output, inputs['suite'])
    kani.kani_install.verify(inputs['toolIdentity'], kani.TEMP)
    kani.validate_diagnostics((output / 'run.log').read_text())
    process = json.loads((output / 'process.json').read_text())
    require(process['command'] == inputs['command'] and process['child_exit_code'] == record['child_exit_code'],
        'actual process differs')
    summary = validate_report(json.loads((output / 'result.json').read_text()), inputs['suite'],
        record['child_exit_code'], tomllib.loads(MANIFEST.read_text()))
    require(summary == record['summary'], 'recorded summary differs from original report')
    return summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'body', 'audit', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.store-retirement.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'audit needs output and seal')
            print('STORE_RETIREMENT_AUDIT_PASS', reconsume(args.output, args.seal_sha256))
            return
        outputs = []
        if args.suite in ('all', 'body'): outputs.append(body_control())
        selected = [suite for suite in SUITES if not suite.endswith('-research')]
        for suite in selected if args.suite == 'all' else ((args.suite,) if args.suite in SUITES else ()):
            outputs.append(run(suite))
        print(json.dumps([{'output': str(path), 'seal_sha256': value} for path, value in outputs], indent=2))


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, subprocess.TimeoutExpired, BlockingIOError, ValueError, KeyError) as error:
        print('Store retirement refused:', error, file=sys.stderr)
        sys.exit(1)
