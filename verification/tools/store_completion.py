#!/usr/bin/env python3
"""Actual Store decoded-record cache over one explicit lawful byte owner."""
from pathlib import Path
import argparse
import fcntl
import hashlib
import json
import re
import subprocess
import sys
import tomllib
import uuid
import kani
import run_receipt
import store_conversion as lower
from provider_resource import complete_item
ROOT = kani.ROOT
SDK = lower.SDK
STORE = lower.STORE
PROOFS = ROOT / 'verification/proofs/store-completion'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {'natural-research': ('positive.rs', 'actual_single_snapshot_natural_context_cleanup'), 'destructor': ('drop.rs', 'actual_nonempty_context_destructor'), 'query-research': ('query.rs', 'actual_public_query_natural_cleanup'), 'dual': ('dual.rs', 'actual_dual_erased_owner_cleanup'), 'single-query-research': ('single.rs', 'actual_single_public_query_cleanup'), 'borrowed-query-research': ('borrowed.rs', 'actual_borrowed_provider_query_cleanup'), 'anchor-research': ('anchor.rs', 'actual_seeded_vtable_public_query_cleanup'), 'vtable-research': ('single.rs', 'actual_single_public_query_cleanup'), 'read-context': ('read_context.rs', 'actual_read_context_natural_completion')}
NEGATIVES = {}
SCOPE = ('native64 exact retained-directory Store projection, Global allocator, native Store and provider TLS, '
    'actual Context finish, Active exit and natural Context/Store/directory destruction; concrete inert-Drop Row; '
    'no native Core/BTreeMap, general module tree, Nyxus allocator, Wasm ABI or IC theorem. ')
SCOPES = {'natural-research': 'One supplied decoded clean Row and valid distinct record identity; complete actual execute_write '
    'and FrameRecords.finish with natural owning cleanup; no provider required or entered, no miss decode/public guards; unwind4.'}

SCOPES['destructor'] = 'One actual nonempty Context natural destructor without calling finish; supplied decoded clean Row, actual owning Box/Vec/RefCell and retained directory destruction, no Active entry or provider; unwind4.'
SCOPES['query-research'] = 'Actual public Store.read, retained Hylix provider dispatch, complete using_read/enter/Reset/WorkingFrame, complete execute_read/Active and natural nonempty Context destruction; one supplied initialized decoded clean Row, successful and ordinary Err query then empty second frame, provider destruction; unwind4.'
SCOPES['dual'] = 'Actual attached Box<dyn Storage> and nonempty Context Box<dyn BufferedValue> natural cleanup without entering Store/provider TLS or finish; unwind4.'
SCOPES['single-query-research'] = 'One complete actual public query with attached provider and one supplied decoded clean snapshot; ordinary result, Store/provider TLS exit and natural owning cleanup; unwind4.'
SCOPES['borrowed-query-research'] = 'Complete actual engine using_read and Store execute_read with caller-owned Image provider, one supplied decoded clean snapshot, ordinary result, actual TLS exit and natural owning cleanup; Store.hylix_read provider owner bridge excluded; unwind4.'
SCOPES['anchor-research'] = SCOPES['single-query-research'] + ' Additional independent actual erased Buffered<Row> create/drop seeds the exact destructor call graph; experimental only.'
SCOPES['vtable-research'] = SCOPES['single-query-research'] + ' Conservative no-restrict-vtable diagnostic, unqualified even if successful.'
SCOPES['read-context'] = 'Complete actual execute_read/Active and natural nonempty Context destruction with supplied decoded clean Row; no provider or public Store provider dispatch, no finish; unwind4.'

def scope_for(suite):
    return SCOPE + SCOPES[suite]



def context():
    import store_records
    source, fragments = store_records.context()
    source = replace_once(source, 'include!(' + json.dumps(str(store_records.PROOFS/'kani/scope.rs')) + ');',
        'include!(' + json.dumps(str(PROOFS/'kani/scope.rs')) + ');')
    source = replace_once(source, 'pub use context::{using,using_read,with_storage,with_storage_read,check_no_loans};', 'pub use context::{using,using_read,with_storage,with_storage_read,check_no_loans,context_id};')
    backend_source = (STORE/'backend.rs').read_text()
    items = [complete_item(backend_source, anchor) for anchor in (
        'pub fn with_hylix<S:', 'fn hylix(&self)', 'fn hylix_read<R>', 'pub fn read<R>')]
    fragments += items
    method = items[1]
    method = replace_once(method, '        #[cfg(not(target_family = "wasm"))]\n        {\n            &self.core.hylix\n        }\n', '')
    method = replace_once(method, '        #[cfg(target_family = "wasm")]\n', '')
    backend_module = complete_item(source, 'mod backend {')
    backend_module_new = backend_module[:-1] + '\nimpl Store {\n' + '\n'.join([items[0],method,*items[2:]]) + '\n}\n}'
    source = replace_once(source, backend_module, backend_module_new)
    source = replace_once(source, 'use scope::{Access,Scope,Upgrade,Detached};', 'use scope::{Access,Scope,ReadScope,Upgrade,Detached};')
    return source, fragments


def sources():
    import store_records
    return list(dict.fromkeys([*store_records.sources(),
        *sorted(path for path in PROOFS.rglob('*') if path.is_file())]))


def staged(suite):
    source, fragments = context()
    tail = '\n#[cfg(kani)] mod proofs {use super::*; use cdk_rsx_engine_hylix::{Error as EngineError,Result as EngineResult};\n'
    for file in ('storage.rs','support.rs',SUITES[suite][0]):
        tail += 'include!(' + json.dumps(str(PROOFS/'kani'/file)) + ');\n'
    tail += '}\n'
    old = complete_item(source, 'mod hylix {')
    new = old[:-1] + tail + '}\n'
    source = replace_once(source, old, new)
    source += '\nfn main() {}\n'
    return {'main.rs': source.encode()}, fragments


def body_files():
    files, _ = staged('destructor')
    files['main.rs'] = replace_once(files['main.rs'].decode(),
        '                entry.value.flush(entry.block)?;', '                // mutation: cache flush omitted').encode()
    return files


def expected_command(output, suite):
    command = list(map(str, [kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target',
        '-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json',
        '--harness','hylix::proofs::'+SUITES[suite][1]]))
    if suite == 'vtable-research': command += ['--no-restrict-vtable']
    return command


def body_control():
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    output = directory('flush-body')
    files = body_files()
    for name, contents in files.items(): (output/name).write_bytes(contents)
    files = {name:kani.sha(output/name) for name in files}
    require(run_receipt.checkout(ROOT)==checkout,'checkout changed before body admission')
    receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':files,'control':'resealed actual cache flush'})
    try:
        verify_stage(output,'destructor')
    except RuntimeError as error:
        require(str(error)=='Store completion: exact selected source changed','unrelated body rejection')
        receipt.verify()
        require(snapshot(paths)==before,'body input changed')
        digest=seal(output,{'kind':'body','suite':'destructor','status':'EXPECTED_SOURCE_REJECTION'})
        print('STORE_RECORDS_BODY_REJECTION',output,digest,flush=True)
        return output,digest
    raise RuntimeError('changed cache flush body admitted')


def require(ok, message):
    kani.require(ok, 'Store completion: ' + message)

def register():
    for suite, (_, name) in SUITES.items():
        kani.EXPECTED_HARNESSES['store-completion-' + suite] = {'hylix::proofs::' + name}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['store-completion-' + suite] = marker

def replace_once(source, old, new):
    require(source.count(old) == 1, 'source anchor changed: ' + old)
    return source.replace(old, new)

def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}

def stage(output, suite):
    files, fragments = staged(suite)
    for name, contents in files.items():
        (output / name).write_bytes(contents)
    return {name: kani.sha(output / name) for name in files}, fragments

def verify_stage(output, suite):
    files, _ = staged(suite)
    require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
        for name, contents in files.items()), 'exact selected source changed')

def validate_report(report, suite, code, manifest):
    key = 'store-completion-' + suite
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
    output = kani.TEMP / ('store-completion-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output

def seal(output, record):
    require(not (output / 'completed.json').exists(), 'completion already exists')
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in output.iterdir() if path.is_file()}
    (output / 'completed.json').write_text(json.dumps({**record, 'artifacts': artifacts}, indent=2) + '\n')
    return kani.sha(output / 'completed.json')

def recorded_environment():
    return {'CARGO_HOME': str(kani.TEMP / 'store-completion-kani-cargo-home'),
        'RUSTFLAGS': '--edition=2024 -A dead_code --check-cfg=cfg(test)',
        'RUSTUP_HOME': str(kani.TEMP / 'rustup'), 'RUSTUP_TOOLCHAIN': kani.PIN['rust_toolchain'],
        'RUSTUP_AUTO_INSTALL': '0', 'CARGO_BUILD_JOBS': '1'}

def run(suite):
    register()
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    manifest = tomllib.loads(MANIFEST.read_text())
    key = 'store-completion-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed during authentication')
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = kani.environment()
    env.update(recorded_environment())
    command = expected_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments], 'scope': scope_for(suite),
        'suite': suite, 'command': command, 'manifest_sha256': kani.sha(MANIFEST),
        'environment': {name: env[name] for name in recorded_environment()}})
    print('Store completion', suite, output, flush=True)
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
        require(record['suite'] == 'destructor' and record['status'] == 'EXPECTED_SOURCE_REJECTION'
            and inputs['control'] == 'resealed actual cache flush', 'body metadata changed')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
            for name, contents in body_files().items()), 'body is not exact designated cache-flush mutation')
        try:
            verify_stage(output, record['suite'])
        except RuntimeError as error:
            require(str(error) == 'Store completion: exact selected source changed', 'wrong body rejection')
            return record
        raise RuntimeError('body control was admitted')
    require(record['kind'] == 'kani', 'unknown completion kind')
    register()
    key = 'store-completion-' + inputs['suite']
    require(record['status'] == kani.result_status(key), 'result scope/status changed')
    _, fragments = staged(inputs['suite'])
    require(inputs['scope'] == scope_for(inputs['suite']) and inputs['manifest_sha256'] == kani.sha(MANIFEST)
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

def native_source():
    source, fragments = context()
    original = (PROOFS/'kani/single.rs').read_text()
    prefix = '#[kani::proof]\n#[kani::unwind(4)]\n'
    require(original.count(prefix) == 1, 'native proof attributes changed')
    selected = replace_once(original, prefix, '')
    selected = replace_once(selected, 'fn actual_single_public_query_cleanup()',
        'fn actual_single_public_query_cleanup(scalar: u8, ordinary_error: bool)')
    for line in ('    let scalar: u8 = kani::any();\n', '    let ordinary_error: bool = kani::any();\n'):
        selected = replace_once(selected, line, '')
    selected, count = re.subn(r'(?m)^(\s*)kani::cover!\((.*), "[^"]*"\);$', r'\1let _ = \2;', selected)
    require(count == 2 and 'kani::' not in selected, 'native cover erasure changed')
    module = '\npub(crate) mod native { use super::*; use cdk_rsx_engine_hylix::{Error as EngineError,Result as EngineResult};\n'
    for file in ('storage.rs','support.rs'):
        module += 'include!(' + json.dumps(str(PROOFS/'kani'/file)) + ');\n'
    module += selected
    module += '''
pub(crate) fn run() {
    let mode = std::env::args().nth(1).unwrap();
    let scalar: u8 = std::env::args().nth(2).unwrap().parse().unwrap();
    let ordinary_error: bool = std::env::args().nth(3).unwrap().parse().unwrap();
    match mode.as_str() {
        "single" => actual_single_public_query_cleanup(scalar, ordinary_error),
        "double" => { query_completion(scalar, ordinary_error); },
        _ => panic!("unknown native mode"),
    }
    println!("STORE_COMPLETION_NATIVE_OK");
}
}
'''
    old = complete_item(source, 'mod hylix {')
    source = replace_once(source, old, old[:-1] + module + '}\n')
    source += '\nfn main() { hylix::native::run(); }\n'
    return source, fragments


def native_command(output, compiler):
    return [compiler['path'], '--edition=2024', '--target', kani.PIN['target'], '-Cpanic=unwind',
        str(output/'main.rs'), '-o', str(output/'witness')]


def native_fixed(env):
    keys = ('RUSTC','RUSTFLAGS','RUSTUP_TOOLCHAIN','RUSTUP_HOME','RUSTUP_AUTO_INSTALL','CARGO_HOME',
        'CARGO_TARGET_DIR','TMPDIR','CARGO_NET_OFFLINE','PATH')
    return {name:env[name] for name in keys if name in env}


def native():
    checkout = run_receipt.checkout(ROOT)
    paths, before = sources(), snapshot(sources())
    output = directory('native')
    (output/'temp').mkdir()
    compiler = lower.native_witness.compiler_identity()
    env, imports = lower.stable_authority.native_environment(output, Path(compiler['path']))
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed during native authentication')
    source, fragments = native_source()
    (output/'main.rs').write_text(source)
    command = native_command(output,compiler)
    receipt = run_receipt.write(ROOT,output,{'sources':before,'staged':{'main.rs':kani.sha(output/'main.rs')},
        'compiler':compiler,'environment':native_fixed(env),'imports':imports,'command':command,'cwd':str(ROOT),
        'sourceFragments':[hashlib.sha256(item.encode()).hexdigest() for item in fragments],
        'scope':'Finite pinned production-compiler native exact selected retained Store public query caller; single and two successive nonempty/empty queries, values0/1/255 and ordinary Err/success. No formal, Nyxus/Wasm or IC theorem.'})
    print('Store completion native',output,flush=True)
    with (output/'compile.stdout').open('w') as stdout,(output/'compile.stderr').open('w') as stderr:
        built = subprocess.run(command,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=120)
    cases = []
    process = {'compile_command':command,'cwd':str(ROOT),'compile_exit_code':built.returncode,'cases':cases}
    (output/'process.json').write_text(json.dumps(process,indent=2)+'\n')
    receipt.verify()
    require(snapshot(paths)==before,'native source changed')
    require(built.returncode==0,'native exact-source compilation failed')
    binary_sha = lower.native_witness.executable_hash(output/'witness')
    for mode in ('single','double'):
        for value in (0,1,255):
            for ordinary_error in (False,True):
                name = mode+'-'+str(value)+'-'+str(ordinary_error).lower()
                argv = [str(output/'witness'),mode,str(value),str(ordinary_error).lower()]
                with (output/(name+'.stdout')).open('w') as stdout,(output/(name+'.stderr')).open('w') as stderr:
                    ran = subprocess.run(argv,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=30)
                cases.append({'name':name,'command':argv,'cwd':str(ROOT),'child_exit_code':ran.returncode})
                (output/'process.json').write_text(json.dumps(process,indent=2)+'\n')
                require(ran.returncode==0 and (output/(name+'.stdout')).read_text()=='STORE_COMPLETION_NATIVE_OK\n'
                    and not (output/(name+'.stderr')).read_text(),'native exact-source case failed: '+name)
    receipt.verify()
    require(snapshot(paths)==before and (output/'main.rs').read_text()==native_source()[0],'native inputs changed')
    require(lower.native_witness.compiler_identity()==compiler,'native compiler changed')
    lower.native_witness.executable_hash(output/'witness',binary_sha)
    digest = seal(output,{'kind':'native','binary_sha256':binary_sha,'compiler':compiler,'process':process})
    print('STORE_COMPLETION_NATIVE_PASS',output,digest,flush=True)
    return output,digest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'body', 'audit', 'native', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.store-completion.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'audit needs output and seal')
            print('STORE_RECORDS_AUDIT_PASS', reconsume(args.output, args.seal_sha256))
            return
        outputs = []
        if args.suite == 'native':
            native()
            return
        if args.suite in ('all', 'body'): outputs.append(body_control())
        selected = [suite for suite in SUITES if not suite.endswith('-research')]
        for suite in selected if args.suite == 'all' else ((args.suite,) if args.suite in SUITES else ()):
            outputs.append(run(suite))
        print(json.dumps([{'output': str(path), 'seal_sha256': value} for path, value in outputs], indent=2))

if __name__ == '__main__':
    try:
        main()
    except (RuntimeError,subprocess.CalledProcessError,subprocess.TimeoutExpired,BlockingIOError,ValueError,KeyError) as error:
        print('Store completion refused:',error,file=sys.stderr)
        sys.exit(1)
