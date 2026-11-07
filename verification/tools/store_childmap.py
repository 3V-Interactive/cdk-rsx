#!/usr/bin/env python3
"""Source-bound actual ChildSlot ownership under a native allocation observer."""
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
PROOFS = ROOT / 'verification/proofs/store-childmap'
MANIFEST = Path(__file__).with_suffix('.toml')
STORE = lower.STORE
SDK = lower.SDK
SUITES = {
    'take': ('positive.rs', 'actual_take_first_moves_owning_key_and_detaches_exact_child'),
    'clear': ('positive.rs', 'actual_bounded_clear_detaches_exact_prefix_and_frames_sibling'),
    'borrow': ('positive.rs', 'actual_borrow_refusal_preserves_populated_child_map'),
    'pending-negative': ('negative.rs', 'negative_cleared_child_remains_attached'),
    'key-negative': ('negative.rs', 'negative_returned_key_is_retired_before_caller_drop'),
}
NEGATIVES = {'pending-negative': 'NEGATIVE_CONTROL_CHILDMAP_CLEARED_ATTACHED',
    'key-negative': 'NEGATIVE_CONTROL_CHILDMAP_RETURNED_KEY_RETIRED'}
SCOPE = ('bounded native64 actual ChildMap take_first/clear with actual RefCell/BTreeMap and retained-directory '
    'Context.detach, supplied initialized four-cell parent/two-child/sibling forest, two owning key payload Boxes; '
    'complete actual validation/detach/pending enrollment and actual Active/no-loans fence; '
    'Global allocator plus live numeric containment observer, original typed cell/key pointers supply ownership; '
    'no constructor history, pending drain, Context natural Drop/provider completion, arbitrary map cardinality/history, '
    'Nyxus allocator/physical provider, Wasm/IC or Rust alias theorem')


def require(ok, message):
    kani.require(ok, 'Store ChildMap: ' + message)


def register():
    for suite, (_, name) in SUITES.items():
        kani.EXPECTED_HARNESSES['store-childmap-' + suite] = {'proofs::' + name}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['store-childmap-' + suite] = marker


def replace_once(source, old, new):
    require(source.count(old) == 1, 'source anchor changed: ' + old)
    return source.replace(old, new)


def context():
    source, fragments = lower.context()
    source = replace_once(source, '#![feature(allocator_api)]', '#![feature(allocator_api,btreemap_alloc)]')
    children = (STORE / 'children.rs').read_text()
    anchors = ('#[repr(C)]\npub struct ChildMap<K:',
        'impl<K: NyxusData + Ord, M: ModuleMemory> Default for ChildMap<K, M>',
        'unsafe impl<K: NyxusData + Ord, M: ModuleMemory> ModuleChildren for ChildMap<K, M>',
        'impl<K: NyxusData + Ord, M: ModuleMemory> ChildMap<K, M>',
        'impl<K: NyxusData + Ord, M: ModuleMemory> Drop for ChildMap<K, M>')
    selected = [complete_item(children, anchor) for anchor in anchors]
    fragments += selected
    source += '\nmod child_maps { use super::*;use std::collections::BTreeMap;\n'
    source += complete_item(children,'fn bind(')+'\n'+complete_item(children,'fn owner(')+'\n'
    source += '\n'.join(selected)+'\ninclude!('+json.dumps(str(PROOFS/'kani/map.rs'))+');\n}\nuse child_maps::ChildMap;\n'
    return source, fragments


def sources():
    return list(dict.fromkeys([Path(__file__), MANIFEST, *lower.sources(), SDK / 'cdk-rsx-memory-abi/src/rooted.rs',
        *sorted(path for path in PROOFS.rglob('*') if path.is_file())]))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def staged(suite):
    source, fragments = context()
    source += '\ninclude!(' + json.dumps(str(PROOFS / 'kani/support.rs')) + ');\n'
    source += '#[cfg(kani)] mod proofs { use super::*; include!(' + json.dumps(str(PROOFS / 'kani' / SUITES[suite][0])) + '); }\nfn main() {}\n'
    return {'main.rs': source.encode()}, fragments


def stage(output, suite):
    files, fragments = staged(suite)
    for name, contents in files.items():
        (output / name).write_bytes(contents)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite):
    files, _ = staged(suite)
    require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
        for name, contents in files.items()), 'exact selected source changed')


def body_files():
    files, _ = staged('take')
    files['main.rs'] = replace_once(files['main.rs'].decode(),
        '        let child = scope.cx.detach::<M>(parent, id)?;\n        Ok(Some((key, child)))',
        '        let child = scope.cx.detach::<M>(parent, id)?;\n        drop(key); panic!("omitted owning key result")').encode()
    return files


def expected_command(output, suite):
    command = list(map(str, [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json',
        '--harness', 'proofs::' + SUITES[suite][1]]))
    return command+['--cbmc-args','--unwindset', ','.join((
        '_RNvCs92CoSSnyEbs_4main16observe_allocate.0:7',
        '_RNvCs92CoSSnyEbs_4main18observe_deallocate.0:7',
        '_RNvNtCs92CoSSnyEbs_4main20cdk_rsx_engine_nyxus8contains.0:7'))]



def recorded_environment():
    return {'CARGO_HOME': str(kani.TEMP / 'store-childmap-kani-cargo-home'),
        'RUSTFLAGS': '--edition=2024 -A dead_code --check-cfg=cfg(test)',
        'RUSTUP_HOME': str(kani.TEMP / 'rustup'), 'RUSTUP_TOOLCHAIN': kani.PIN['rust_toolchain'],
        'RUSTUP_AUTO_INSTALL': '0', 'CARGO_BUILD_JOBS': '1'}


def validate_report(report, suite, code, manifest):
    key = 'store-childmap-' + suite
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
    output = kani.TEMP / ('store-childmap-' + label + '-' + uuid.uuid4().hex[:8])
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
    key = 'store-childmap-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed during authentication')
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = kani.environment()
    env.update(recorded_environment())
    command = expected_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments], 'scope': SCOPE,
        'suite': suite, 'command': command, 'manifest_sha256': kani.sha(MANIFEST),
        'environment': {name: env[name] for name in recorded_environment()}})
    print('Store ChildMap', suite, output, flush=True)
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
    output = directory('key-body')
    files = body_files()
    for name, contents in files.items(): (output / name).write_bytes(contents)
    files = {name: kani.sha(output / name) for name in files}
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed before body admission')
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'control': 'resealed actual returned-key publication'})
    try:
        verify_stage(output, 'take')
    except RuntimeError as error:
        require(str(error) == 'Store ChildMap: exact selected source changed', 'unrelated body rejection')
        receipt.verify()
        require(snapshot(paths) == before, 'body input changed')
        digest = seal(output, {'kind': 'body', 'suite': 'take', 'status': 'EXPECTED_SOURCE_REJECTION'})
        print('STORE_CHILDMAP_BODY_REJECTION', output, digest, flush=True)
        return output, digest
    raise RuntimeError('changed returned-key body admitted')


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
        require(record['suite'] == 'take' and record['status'] == 'EXPECTED_SOURCE_REJECTION'
            and inputs['control'] == 'resealed actual returned-key publication', 'body metadata changed')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
            for name, contents in body_files().items()), 'body is not exact designated parent mutation')
        try:
            verify_stage(output, record['suite'])
        except RuntimeError as error:
            require(str(error) == 'Store ChildMap: exact selected source changed', 'wrong body rejection')
            return record
        raise RuntimeError('body control was admitted')
    require(record['kind'] == 'kani', 'unknown completion kind')
    register()
    key = 'store-childmap-' + inputs['suite']
    require(record['status'] == kani.result_status(key), 'result scope/status changed')
    _, fragments = staged(inputs['suite'])
    require(inputs['scope'] == SCOPE and inputs['manifest_sha256'] == kani.sha(MANIFEST)
        and inputs['sourceFragments'] == [hashlib.sha256(item.encode()).hexdigest() for item in fragments],
        'scope/fragment/manifest binding changed')
    require(inputs['command'] == expected_command(output, inputs['suite']), 'recorded command/profile changed')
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
    with (kani.TEMP / '.store-childmap.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'audit needs output and seal')
            print('STORE_CHILDMAP_AUDIT_PASS', reconsume(args.output, args.seal_sha256))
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
        print('Store ChildMap refused:', error, file=sys.stderr)
        sys.exit(1)
