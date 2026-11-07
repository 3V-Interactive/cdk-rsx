#!/usr/bin/env python3
"""Actual recursive Generated owners over a supplied real typed-owner forest."""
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
import native_witness
import stable_authority
from provider_resource import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/generated-owners'
MANIFEST = Path(__file__).with_suffix('.toml')
SDK=ROOT/'cdk-rsx/ver1/crates'
OWNERSHIP=SDK/'cdk-rsx-collections/src/hylix/ownership.rs'
DERIVE=SDK/'cdk-rsx-collections-derive/src/lib.rs'
SUITES={'loan':('loan.rs','actual_pending_owner_loan_survives_transfer_callback')}
NEGATIVES={}
SCOPES={'loan':('Native64 exact Hylix using/enter/Reset/WorkingFrame and ContextLoan plus selected unchanged '
    'Owners scope/pending/produce/__produce and Owned transfer/__transfer/Drop over one resource-free Plain byte; '
    'actual native TLS and caller-owned lawful zero-capacity Storage, no fabricated loan; actual count accessor '
    'observes control only and grants no resource permission; Global/std/compiler/verifier leaves; '
    'no emitted owning-record expansion, arbitrary fold, FieldwiseValue/physical storage refinement, Store '
    'frame/provider composition, panic/quarantine or IC rollback theorem; unwind4.')}


def scope_for(suite):return SCOPES[suite]


def require(ok, message):
    kani.require(ok, 'Generated owners: ' + message)


def register():
    for suite, (_, name) in SUITES.items():
        kani.EXPECTED_HARNESSES['generated-owners-' + suite] = {'proofs::' + name}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['generated-owners-' + suite] = marker


def replace_once(source, old, new):
    require(source.count(old) == 1, 'source anchor changed: ' + old)
    return source.replace(old, new)


def context():
    arena=(SDK/'cdk-rsx-engine-hylix/src/arena.rs').read_text()
    codec=(SDK/'cdk-rsx-engine-hylix/src/codec.rs').read_text()
    engine_context=(SDK/'cdk-rsx-engine-hylix/src/context.rs').read_text()
    error=(SDK/'cdk-rsx-platform/src/memory/error.rs').read_text()
    owned=OWNERSHIP.read_text();fragments=[]
    def take(text,anchor):
        item=complete_item(text,anchor);fragments.append(item);return item
    declarations=[take(error,'#[derive(Debug, Clone, PartialEq, Eq)]\npub enum MemoryError'),
        'pub use MemoryError as Error;pub type Result<T>=std::result::Result<T,Error>;',
        take(arena,'#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Block'),
        take(arena,'impl Block {'),take(arena,'pub trait Storage {'),
        take(codec,'pub trait Codec: Sized'),take(codec,"pub unsafe trait HylixValue: Codec + 'static"),
        take(codec,'pub unsafe trait FieldwiseValue: HylixValue')]
    copy=take((SDK/'cdk-rsx-engine-hylix/src/working_set.rs').read_text(),'pub(crate) fn copy_chunks(')
    declarations+=['mod working_set {use super::*;'+copy+'}']
    # Actual native provider TLS and loan lifetime; no supplied ContextLoan.
    declarations+=['mod context { '+engine_context+'\npub(crate) fn fixture_loans()->usize {LOANS.get()}\n}\npub use context::*;']
    fragments.append(engine_context)
    pieces=[take(owned,'pub struct Owners {'),take(owned,"pub struct Owned<'s, T: HylixValue> {"),
        take(owned,'pub fn scope<R>'),take(owned,'impl Drop for Owners {'),
        "struct Disposal<'a>(&'a mut Option<ContextLoan>);",take(owned,"impl Drop for Disposal<'_> {"),
        take(owned,"impl<T: HylixValue> Deref for Owned<'_, T> {"),
        take(owned,"impl<T: HylixValue> Drop for Owned<'_, T> {")]
    declaration="struct Disposal<'a>(&'a mut Option<ContextLoan>);"
    require(owned.count(declaration)==1,"Disposal declaration source changed")
    fragments.append(declaration)
    imp=complete_item(owned,"impl<'s, T: HylixValue> Owned<'s, T>")
    pieces += ["impl<'s,T:HylixValue> Owned<'s,T>{"+''.join(take(imp,a) for a in ('fn check(','pub(super) fn transfer<','pub unsafe fn __transfer<'))+'}']
    imp=complete_item(owned,'impl Owners {')
    pieces += ['impl Owners {'+''.join(take(imp,a) for a in ('fn check(','pub(super) fn owned<','pub(super) fn produce<','pub unsafe fn __produce<','fn pending<'))+'}']
    must=take((SDK/'cdk-rsx-collections/src/hylix/mod.rs').read_text(),'fn must<T>')
    declarations += [must,'mod ownership {use super::*;use core::ops::Deref;use std::thread::panicking as unwinding;'+ '\n'.join(pieces)+'}']
    return '#![allow(dead_code,unexpected_cfgs)]\n'+ '\n'.join(declarations),fragments


def sources():
    helpers=[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')]
    product=[OWNERSHIP,DERIVE,*[SDK/'cdk-rsx-engine-hylix/src'/name for name in ('arena.rs','codec.rs','context.rs','working_set.rs')],
        SDK/'cdk-rsx-platform/src/memory/error.rs',SDK/'cdk-rsx-collections/src/hylix/mod.rs',
        ROOT/'cdk-rsx/ver1/rust-toolchain.toml']
    return list(dict.fromkeys([*helpers,*product,*sorted(p for p in PROOFS.rglob('*') if p.is_file())]))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def staged(suite):
    source,fragments=context()
    source+='\ninclude!('+json.dumps(str(PROOFS/'kani/support.rs'))+');\n'
    source+='#[cfg(kani)] mod proofs {use super::*;include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');}\nfn main(){}\n'
    return {'main.rs':source.encode()},fragments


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
    files, _ = staged('loan')
    files['main.rs'] = replace_once(files['main.rs'].decode(),
        '        self.loan.as_ref().expect("temporary owner loan").check()', '        self.loan.as_ref().expect("temporary owner loan").check()').encode()
    return files


BASE_PATH='/run/current-system/sw/bin:/usr/bin:/bin'


def selected_environment(output):
    kani.environment()  # Readiness only; no ambient values are passed.
    tool=kani.KANI/'toolchain/bin'
    return {'PATH':str(tool)+':'+BASE_PATH,'LANG':'C','LC_ALL':'C','TZ':'UTC',
        'RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1',
        'RUSTUP_HOME':str(kani.TEMP/'rustup'),'RUSTUP_TOOLCHAIN':kani.PIN['rust_toolchain'],
        'KANI_HOME':str(kani.TEMP/kani.PIN['home_dir']),'RUSTC':str(tool/'rustc'),'CARGO':str(tool/'cargo'),
        'CARGO_HOME':str(kani.TEMP/'generated-owners-kani-cargo-home'),'CARGO_TARGET_DIR':str(output/'target'),
        'TMPDIR':str(output/'temp'),'CARGO_NET_OFFLINE':'true','CARGO_BUILD_JOBS':'1',
        'RUSTFLAGS':'--edition=2024 -A dead_code --check-cfg=cfg(test)'}


def expected_command(output,suite):
    return list(map(str,[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target',
        '-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json',
        '--harness','proofs::'+SUITES[suite][1]]))


def execution_profile(suite):return {'target':kani.PIN['target'],'harness_timeout':'90s','global_unwind':4}


def validate_report(report, suite, code, manifest):
    key = 'generated-owners-' + suite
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
    output = kani.TEMP / ('generated-owners-' + label + '-' + uuid.uuid4().hex[:8])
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
    key = 'generated-owners-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed during authentication')
    output = directory(suite)
    files, fragments = stage(output, suite)
    (output/'temp').mkdir()
    env = selected_environment(output)
    command = expected_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {**checkout, 'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments], 'scope': scope_for(suite),
        'suite':suite,'command':command,'manifest_sha256': kani.sha(MANIFEST),
        'environment':env.copy(),'execution_profile':execution_profile(suite),'cwd':str(ROOT)})
    print('Generated owners', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'process.json').write_text(json.dumps({'command':command,'cwd':str(ROOT),'child_exit_code':result.returncode}, indent=2) + '\n')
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
    receipt = run_receipt.write(ROOT, output, {**checkout, 'sources': before, 'staged': files, 'control': 'resealed actual typed destruction'})
    try:
        verify_stage(output, 'loan')
    except RuntimeError as error:
        require(str(error) == 'Generated owners: exact selected source changed', 'unrelated body rejection')
        receipt.verify()
        require(snapshot(paths) == before, 'body input changed')
        digest = seal(output, {'kind': 'body', 'suite':'loan', 'status': 'EXPECTED_SOURCE_REJECTION'})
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
        require(record['suite']=='loan' and record['status'] == 'EXPECTED_SOURCE_REJECTION'
            and inputs['control'] == 'resealed actual typed destruction', 'body metadata changed')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
            for name, contents in body_files().items()), 'body is not exact designated destruction mutation')
        try:
            verify_stage(output, record['suite'])
        except RuntimeError as error:
            require(str(error) == 'Generated owners: exact selected source changed', 'wrong body rejection')
            return record
        raise RuntimeError('body control was admitted')
    require(record['kind'] == 'kani', 'unknown completion kind')
    register()
    key = 'generated-owners-' + inputs['suite']
    require(record['status'] == kani.result_status(key), 'result scope/status changed')
    _, fragments = staged(inputs['suite'])
    require(inputs['scope'] == scope_for(inputs['suite']) and inputs['manifest_sha256'] == kani.sha(MANIFEST)
        and inputs['sourceFragments'] == [hashlib.sha256(item.encode()).hexdigest() for item in fragments],
        'scope/fragment/manifest binding changed')
    require(inputs['command']==expected_command(output,inputs['suite']) and inputs['cwd']==str(ROOT)
        and inputs['execution_profile']==execution_profile(inputs['suite']),
        'recorded command/profile changed')
    require(inputs['environment'] == selected_environment(output), 'recorded environment/profile changed')
    verify_stage(output, inputs['suite'])
    kani.kani_install.verify(inputs['toolIdentity'], kani.TEMP)
    kani.validate_diagnostics((output / 'run.log').read_text())
    process = json.loads((output / 'process.json').read_text())
    require(process['cwd']==str(ROOT) and process['command'] == inputs['command'] and process['child_exit_code'] == record['child_exit_code'],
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
    with (kani.TEMP / '.generated-owners.lock').open('w') as lease:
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
        print('Generated owners refused:', error, file=sys.stderr)
        sys.exit(1)
