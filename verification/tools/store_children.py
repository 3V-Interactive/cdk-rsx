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
import store_conversion as lower
from provider_resource import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/store-children'
MANIFEST = Path(__file__).with_suffix('.toml')
STORE = lower.STORE
SDK = lower.SDK
SUITES = {
    'ownership': ('positive.rs', 'actual_created_root_binds_both_actual_child_fields'),
    'observer': ('positive.rs', 'actual_global_observer_refuses_wrong_and_retired_ranges'),
    'retirement': ('positive.rs', 'actual_created_orphan_retires_once_despite_returned_error'),
    'replace-research': ('positive.rs', 'actual_replacement_preserves_supplied_tree_and_pending'),
    'attach': ('positive.rs', 'actual_attach_preserves_supplied_tree_and_pending'),
    'take': ('positive.rs', 'actual_take_preserves_supplied_tree_and_pending'),
    'clear': ('positive.rs', 'actual_clear_preserves_supplied_subtree_and_sibling'),
    'refusal': ('positive.rs', 'actual_cycle_and_wrong_owner_refuse_before_publication'),
    'pending-negative': ('negative.rs', 'negative_attached_child_remains_pending'),
    'take-negative': ('negative.rs', 'negative_taken_child_remains_in_field'),
}
NEGATIVES = {'pending-negative': 'NEGATIVE_CONTROL_STORE_CHILD_PENDING',
    'take-negative': 'NEGATIVE_CONTROL_STORE_CHILD_FIELD'}
# Source-fixed loop identities under the pinned proof compiler. A smaller bound
# retains CBMC's unwinding assertions: any longer admitted path must fail.
RETAIN_LOOP = '_RINvMs_NtCs6xMQmN1AWUs_5alloc3vecINtB5_3VecNtNtCs92CoSSnyEbs_4main5scope7PendingE10retain_mutNCINvB2_6retainNCINvMs0_BH_NtBH_7Context6attachNtBJ_4NodeEs0_0E0EBJ_'
LOOP_BOUNDS = ','.join((*(RETAIN_LOOP + '.' + str(index) + ':6' for index in (0, 1)),
    '_RINvMs0_NtCs92CoSSnyEbs_4main5scopeNtB6_7Context6attachNtB8_4NodeEB8_.0:7',
    '_RINvXs2J_NtNtCs8xvirJzNMvV_4core5slice4iterINtB7_4IterNtNtCs92CoSSnyEbs_4main5scope7PendingENtNtNtNtBb_4iter6traits8iterator8Iterator3anyNCINvMs0_BS_NtBS_7Context6attachNtBU_4NodeE0EBU_.0:6',
    '_RINvXs2J_NtNtCs8xvirJzNMvV_4core5slice4iterINtB7_4IterNtNtCs92CoSSnyEbs_4main5scope7PendingENtNtNtNtBb_4iter6traits8iterator8Iterator4foldjNCINvNtNtB1y_8adapters3map8map_foldRBQ_jjNCINvNvXs1_NtB2k_6filterINtB33_6FilterppEB1s_5count8to_usizeB2M_NCNvMsd_BS_NtBS_7Context15fixture_pending0E0NCINvXsK_NtB1w_5accumjNtB4L_3Sum3sumINtB2i_3MapBF_B2S_EE0E0EBU_.0:6'))
SCOPE = ('native64 bounded actual retained-directory Store, Context/Active and ChildSlot ownership; '
    'actual Scope create/make_root/attach/detach/bind; actual module_children expansion; '
    'lane-local Allocator forwards Global allocation/deallocation and checks live numeric extents '
    'in six fixed observer slots; real typed cells supply ownership independently; '
    'actual one-root construction and separate modular transitions over supplied initialized four-cell '
    'root/child/grandchild/sibling forest, four-slot directory buffer, supplied initial field/parent/pending '
    'state and a fixture-issued move-only ticket branded to that actual Context; original typed pointers '
    'supply observation permissions independently of directory numbers; actual borrowed Context, '
    'actual Active enter/drop and no-loans fence; transitions stop before pending drain; '
    'one empty-group orphan retirement separately uses the actual pending prefix with loop bound2; '
    'empty actual FrameRecords, native TLS and fixed concrete Node data; no Nyxus allocator/containment refinement, '
    'full Context Drop/frame completion, arbitrary trees/history, Hylix bytes, Wasm/IC or ABI theorem')


def require(ok, message):
    kani.require(ok, 'Store children: ' + message)


def register():
    for suite, (_, name) in SUITES.items():
        kani.EXPECTED_HARNESSES['store-children-' + suite] = {'proofs::' + name}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['store-children-' + suite] = marker


def replace_once(source, old, new):
    require(source.count(old) == 1, 'source anchor changed: ' + old)
    return source.replace(old, new)


def context():
    source, fragments = lower.context()
    source = replace_once(source, 'alloc::Global as Nyxus,', '')
    old = 'mod cdk_rsx_engine_nyxus { pub fn contains(_: std::ops::Range<usize>) -> bool { panic!("physical containment outside supplied conversion seam") } }'
    source = replace_once(source, old, 'include!(' + json.dumps(str(PROOFS / 'kani/allocator.rs')) + ');')
    source = replace_once(source, json.dumps(str(lower.PROOFS / 'kani/backend_carrier.rs')),
        json.dumps(str(PROOFS / 'kani/backend.rs')))
    anchor = 'include!(' + json.dumps(str(lower.PROOFS / 'kani/carrier.rs')) + ');'
    source = replace_once(source, anchor, anchor + '\ninclude!(' + json.dumps(str(PROOFS / 'kani/observations.rs')) + ');')
    children = (STORE / 'children.rs').read_text()
    selected = []
    for signature in ('fn bind(', 'fn owner(', '#[repr(C)]\npub struct ChildSlot<M:',
        'impl<M: ModuleMemory> Default for ChildSlot<M>',
        'unsafe impl<M: ModuleMemory> cdk_rsx_memory_abi::CatalogSlot for ChildSlot<M>',
        'unsafe impl<M: ModuleMemory> ModuleChildren for ChildSlot<M>',
        'impl<M: ModuleMemory> ChildSlot<M>', 'impl<M: ModuleMemory> Drop for ChildSlot<M>'):
        selected.append(complete_item(children, signature))
    fragments += selected
    source += '\nmod child_slots { use super::*;\n' + '\n'.join(selected)
    source += '\ninclude!(' + json.dumps(str(PROOFS / 'kani/slot_observations.rs')) + ');\n}\nuse child_slots::ChildSlot;\n'
    rooted = (SDK / 'cdk-rsx-memory-abi/src/rooted.rs').read_text()
    slot = complete_item(rooted, "pub unsafe trait CatalogSlot: 'static")
    group = complete_item(rooted, "pub unsafe trait CatalogGroup: 'static")
    macro = complete_item((STORE / 'lib.rs').read_text(), '#[macro_export]\nmacro_rules! module_children')
    fragments += [slot, group, macro]
    source += '\nmod cdk_rsx_memory_abi { ' + slot + ' }\nmod __private { ' + group + ' }\n' + macro + '\n'
    return source, fragments


def sources():
    return list(dict.fromkeys([*lower.sources(), SDK / 'cdk-rsx-memory-abi/src/rooted.rs',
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
    files, _ = staged('ownership')
    files['main.rs'] = replace_once(files['main.rs'].decode(),
        '            s.parent = owner;', '            s.parent = Identity::NONE;').encode()
    return files


def expected_command(output, suite):
    command = list(map(str, [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json',
        '--harness', 'proofs::' + SUITES[suite][1]]))
    bounds = LOOP_BOUNDS
    if suite == 'retirement':
        bounds += ',_RNvMsb_NtCs92CoSSnyEbs_4main5scopeNtB5_7Context23selected_retire_pending.0:2'
    return command + ['--cbmc-args', '--unwindset', bounds]


def recorded_environment():
    return {'CARGO_HOME': str(kani.TEMP / 'store-children-kani-cargo-home'),
        'RUSTFLAGS': '--edition=2024 -A dead_code --check-cfg=cfg(test)',
        'RUSTUP_HOME': str(kani.TEMP / 'rustup'), 'RUSTUP_TOOLCHAIN': kani.PIN['rust_toolchain'],
        'RUSTUP_AUTO_INSTALL': '0', 'CARGO_BUILD_JOBS': '1'}


def validate_report(report, suite, code, manifest):
    key = 'store-children-' + suite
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
    output = kani.TEMP / ('store-children-' + label + '-' + uuid.uuid4().hex[:8])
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
    key = 'store-children-' + suite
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
    print('Store children', suite, output, flush=True)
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
    output = directory('parent-body')
    files = body_files()
    for name, contents in files.items(): (output / name).write_bytes(contents)
    files = {name: kani.sha(output / name) for name in files}
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed before body admission')
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'control': 'resealed actual parent update'})
    try:
        verify_stage(output, 'ownership')
    except RuntimeError as error:
        require(str(error) == 'Store children: exact selected source changed', 'unrelated body rejection')
        receipt.verify()
        require(snapshot(paths) == before, 'body input changed')
        digest = seal(output, {'kind': 'body', 'suite': 'ownership', 'status': 'EXPECTED_SOURCE_REJECTION'})
        print('STORE_CHILDREN_BODY_REJECTION', output, digest, flush=True)
        return output, digest
    raise RuntimeError('changed parent body admitted')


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
        require(record['suite'] == 'ownership' and record['status'] == 'EXPECTED_SOURCE_REJECTION'
            and inputs['control'] == 'resealed actual parent update', 'body metadata changed')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
            for name, contents in body_files().items()), 'body is not exact designated parent mutation')
        try:
            verify_stage(output, record['suite'])
        except RuntimeError as error:
            require(str(error) == 'Store children: exact selected source changed', 'wrong body rejection')
            return record
        raise RuntimeError('body control was admitted')
    require(record['kind'] == 'kani', 'unknown completion kind')
    register()
    key = 'store-children-' + inputs['suite']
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
    with (kani.TEMP / '.store-children.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'audit needs output and seal')
            print('STORE_CHILDREN_AUDIT_PASS', reconsume(args.output, args.seal_sha256))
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
        print('Store children refused:', error, file=sys.stderr)
        sys.exit(1)
