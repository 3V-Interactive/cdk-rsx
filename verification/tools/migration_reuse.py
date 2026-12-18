#!/usr/bin/env python3
"""Research-only shared-storage join attempt and complementary checked witnesses."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, re, subprocess, sys, tomllib, uuid
import checkpoint_seal, kani, run_receipt, native_witness, proof_admission, recorded_process
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/migration-reuse'
BUILD = ROOT / 'cdk-rsx/crates/cdk-rsx-collections/src/hylix/map_build.rs'
MAP = BUILD.with_name('map.rs')
VECTOR = ROOT / 'verification/proofs/migration-values/tiny_vec.rs'
PIN = Path(__file__).with_suffix('.toml')
SUITES = {
    'mapper': {'map::build::reuse_step::actual_drain_and_mapper'},
    'mapper-negative': {'map::build::reuse_step::negative_mapper_does_not_reuse'},
    'release': {'map::build::reuse_step::actual_drain_releases_before_separator'},
    'release-negative': {'map::build::reuse_step::negative_drain_keeps_exhausted_leaf'},
    'attempt': {'map::build::reuse_step::actual_child_separator_mapper_resource_join'},
    'observer': {'map::build::reuse_step::byte_probe_before_cast_matches_native_width'},
    'negative': {'map::build::reuse_step::negative_no_reuse_with_unread_sibling'},
}
NEGATIVE = 'NEGATIVE_REUSE_NEVER_REUSES_RETIRED_SOURCE'
MAPPER_NEGATIVE = 'NEGATIVE_REUSE_MAPPER_MISSES_RELEASED_LEAF'
RELEASE_NEGATIVE = 'NEGATIVE_REUSE_DRAIN_KEEPS_EXHAUSTED_LEAF'
# Compiler-identity-bound loop ID for the sole loop in actual Drain<u8,Old>::next.
# A height-one source uses at most two pops followed by None: three iterations.
# The ordinary unwinding assertion remains enabled, so an insufficient bound fails.
DRAIN_LOOP = '_RNvMNtNtCs92CoSSnyEbs_4main3map5buildINtB2_5DrainhNtB6_3OldE4nextB6_.0'
RELEASE_SCOPE = ('native64; one actual Drain.next from a constructed five-row, height-one completed-child boundary; '
                 'exhausted left leaf returned once, exact separator and owner IDs, pending parent and unread right leaf; '
                 'checked six-slot owning image, compact three-byte codec and six-cell Vec, no production Arena, '
                 'prefix reachability, mapper, builder or reuse theorem; ordinary safety checks, globalunwind9/exactDrainloop3, harness90s')
SCOPE = ('native64; exact critical source/separator transition from a CONSTRUCTED completed-child boundary: '
         'five-row source, first target child already live, two source rows initially consumed; actual full Drain.next '
         'retires exhausted left leaf and yields separator; source-selected parent separator/callback, actual height/distribution; '
         'no execution/proof of the prior child build in this formal cut; '
         'five-row source, capacity3 and six physical typed slots inside one genuinely owning Global Box; '
         'checked returned-slot stack/fresh-bump allocation, source cursor leases/read-once/consume-before-release, '
         'forced retired-slot reuse by effectful separator mapper while root/right child remain live and unread, complete finite pending frame and exterior slot/Box frames; '
         'explicit compact three-byte row codec and six-cell Vec embeddings, no production byte codec/Block generation, '
         'Arena/provider refinement, physical nested owner, complete values migration, arbitrary count/history, general B13 discharge, '
         'total termination, Wasm or IC rollback theorem; ordinary safety checks, globalunwind9/exactDrainloop3, harness90s')
BASE = {'PATH': '/run/current-system/sw/bin:/usr/bin:/bin', 'LANG': 'C', 'LC_ALL': 'C',
        'TZ': 'UTC', 'RUSTUP_AUTO_INSTALL': '0', 'PYTHONDONTWRITEBYTECODE': '1',
        'GIT_CONFIG_NOSYSTEM': '1', 'GIT_CONFIG_GLOBAL': '/dev/null'}

def require(ok, message): kani.require(ok, 'Migration reuse: ' + message)
def digest(data): return hashlib.sha256(data).hexdigest()
def pin(): return tomllib.loads(PIN.read_text())

def source_items():
    cfg = pin()
    require(kani.sha(BUILD) == cfg['build_sha256'] and kani.sha(MAP) == cfg['map_sha256'],
            'production file changed')
    text = MAP.read_text()
    start = text.index('    const CAPACITY: usize =')
    end = text.index('    const NODE_SIZE:', start)
    parts = {'build': BUILD.read_text(), 'leaf': complete_item(text, 'fn leaf()'),
             'geometry': text[start:end],
             'constants': '\n'.join(line for line in text.splitlines()
                 if line.startswith(('const NODE_HEADER:', 'const TARGET_NODE:')))}
    original = parts['build']
    callback_start = original.index('        &mut || {') + len('        &mut || {')
    callback_end = original.index('        },', callback_start)
    parts['callback'] = original[callback_start:callback_end]
    method = complete_item(original, 'fn build<')
    iteration = complete_item(method, 'for (index, size) in sizes.into_iter().enumerate() {')
    parts['iteration'] = iteration[iteration.index('{') + 1:iteration.rindex('}')]
    parts['separator'] = complete_item(parts['iteration'], 'if index != 0 {')
    parts['distribution'] = next(line for line in method.splitlines() if 'let sizes = child_sizes(' in line)
    require({name: digest(value.encode()) for name, value in parts.items()} == cfg['fragments'],
            'complete production fragment changed')
    files = {str(p.relative_to(ROOT / 'verification/proofs')): kani.sha(p)
             for p in [*sorted(PROOFS.glob('*.rs')), VECTOR]}
    require(files == cfg['files'], 'authored source/vector pins changed')
    for p in [*PROOFS.glob('*.rs'), VECTOR]: proof_admission.audit_file(p)
    return parts

def sources(suite):
    require(suite in (*SUITES, 'native'), 'unknown suite')
    f = source_items()
    build = f['build']
    anchor = 'use super::{EncodedNode, Key, Map, Node, must};'
    require(build.count(anchor) == 1, 'production import anchor changed')
    build = build.replace(anchor, 'use crate::std;\n' + anchor)
    require(build.replace('use crate::std;\n' + anchor, anchor) == f['build'], 'import binding not reversible')
    if suite != 'native':
        substitutions = {'callback': [('must::<(K, V)>', 'must::<(u8, Old)>')],
            'iteration': [('build::<K, V>(height - 1, size, false, next)', 'build::<u8, New<1000>>(height - 1, size, false, &mut next)')],
            'distribution': [('Map::<K, V>', 'Map::<u8, New<1000>>')]}
        specialized = {k: f[k] for k in ('callback', 'iteration', 'separator', 'distribution')}
        for name, pairs in substitutions.items():
            for old, new in pairs:
                require(specialized[name].count(old) == 1, 'source-prefix substitution anchor changed')
                specialized[name] = specialized[name].replace(old, new)
            restored = specialized[name]
            for old, new in reversed(pairs): restored = restored.replace(new, old)
            require(restored == f[name], 'source-prefix substitution not reversible')
        kernel = (PROOFS / 'kernel.rs').read_text()
        for marker, name in [('VALUES_CALLBACK', 'callback'), ('SEPARATOR_PREFIX', 'separator'), ('DISTRIBUTION_STMT', 'distribution')]:
            require(kernel.count(marker) == 1, 'source-prefix marker changed')
            kernel = kernel.replace(marker, specialized[name])
        build += '\n#[cfg(kani)] mod reuse_step {\n' + kernel + '\ninclude!(' + json.dumps(str(PROOFS / 'cases.rs')) + ');\n}\n'
    code = '#![allow(dead_code,unused_imports,unexpected_cfgs,private_interfaces)]\n'
    code += '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 scope");\n'
    code += 'extern crate self as cdk_rsx_engine_hylix;\nextern crate std as real_std;\n'
    code += 'mod tiny {include!(' + json.dumps(str(VECTOR)) + ');}\n'
    code += 'mod std {pub mod vec {pub use crate::tiny::Vec;}}\n' + f['constants'] + '\n'
    code += 'include!(' + json.dumps(str(PROOFS / 'support.rs')) + ');\n'
    code += 'pub mod map {include!(' + json.dumps(str(PROOFS / 'map.rs')) + ');pub(super) mod build;}\n'
    code += 'impl<K,V> Node<K,V> {\n' + f['leaf'] + '\n}\n'
    code += 'impl<K:HylixValue,V:HylixValue> Map<K,V> {\n' + f['geometry'] + '\n}\n'
    code += 'mod claims {include!(' + json.dumps(str(PROOFS / 'claims.rs')) + ');}\n'
    if suite == 'native':
        code += '\nmod kani {pub fn any<T:Default>()->T {T::default()}}\nmod proofs {include!(' + json.dumps(str(PROOFS / 'join.rs')) + ');include!(' + json.dumps(str(PROOFS / 'native.rs')) + ');}\nfn main(){proofs::native_cases();println!("MIGRATION_REUSE_NATIVE_OK");}\n'
    else: code += '\nfn main(){}\n'
    return {'main.rs': code.encode(), 'map/build.rs': build.encode()}

def inputs():
    # Exact used helper closure; unrelated verification components are not inputs.
    helpers = [Path(__file__), PIN, Path(checkpoint_seal.__file__),
        Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
        *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS,
        *run_receipt.INPUTS, *native_witness.INPUTS, *recorded_process.INPUTS,
        Path(native_witness.creusot.__file__)]
    return list(dict.fromkeys([BUILD, MAP, VECTOR, *helpers, *sorted(PROOFS.glob('*.rs'))]))
def snapshot(): return {str(p.relative_to(ROOT)): kani.sha(p) for p in inputs()}
def directory(suite):
    path = kani.TEMP / ('migration-reuse-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + suite + '-' + uuid.uuid4().hex[:8])
    path.mkdir(); return path
def stage(out, suite):
    files = sources(suite)
    for name, data in files.items():
        p = out / name; p.parent.mkdir(parents=True, exist_ok=True); p.write_bytes(data)
    return {name: kani.sha(out / name) for name in files}
def verify_stage(out, suite):
    require(all(run_receipt.regular(out / n) and (out / n).read_bytes() == value for n, value in sources(suite).items()),
            'canonical complete stage differs')
def register():
    for suite, names in SUITES.items(): kani.EXPECTED_HARNESSES['migration-reuse-' + suite] = names
    kani.NEGATIVE_CONTROLS['migration-reuse-negative'] = NEGATIVE
    kani.NEGATIVE_CONTROLS['migration-reuse-release-negative'] = RELEASE_NEGATIVE
    kani.NEGATIVE_CONTROLS['migration-reuse-mapper-negative'] = MAPPER_NEGATIVE
def environment(out):
    selected = kani.environment()
    env = dict(BASE)
    for key in ('KANI_HOME', 'RUSTUP_HOME', 'RUSTC', 'CARGO', 'RUSTUP_TOOLCHAIN'):
        env[key] = selected[key]
    env.update(PATH=str(kani.KANI / 'toolchain/bin') + ':' + BASE['PATH'],
               CARGO_HOME=str(out / 'cargo-home'), CARGO_NET_OFFLINE='true',
               RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)')
    return env
def harness_timeout(suite):
    # The mapper continues past the drain and checks the temporary slot's
    # full reuse and retirement. Keep the joined attempt's separate cap.
    return '180s' if suite in ('mapper', 'mapper-negative') else '90s'

def command(out, suite):
    args = list(map(str, [kani.LAUNCHER / 'kani', out / 'main.rs', '--target-dir', out / 'target',
                         '-Z', 'unstable-options', '--harness-timeout', harness_timeout(suite),
                         '--exact', '--export-json', out / 'result.json']))
    for name in sorted(SUITES[suite]): args += ['--harness', name]
    return args + ['--cbmc-args', '--unwindset', DRAIN_LOOP + ':3']
def declaration(out, suite, identity, tool):
    scope = RELEASE_SCOPE if suite in ('release', 'release-negative') else SCOPE
    if suite in ('mapper', 'mapper-negative'):
        scope = ('native64, actual Drain.next on a constructed five-row height-one image, followed by '
                 'the fixture mapper sharing that image. Check temporary reuse of the exhausted leaf, '
                 'pending source, completed target child, conversion and retirement counts. Six typed '
                 'slots, three-byte codec, six-cell Vec. No production Arena, prior history, builder, '
                 f'exterior Box or IC claim. Ordinary checks, unwind 9 and Drain loop 3, harness {harness_timeout(suite)}.')
    return {**identity, 'sources': snapshot(), 'staged': {n: digest(v) for n, v in sources(suite).items()},
            'binaries': tool, 'suite': suite, 'scope': scope, 'command': command(out, suite),
            'environment': environment(out), 'cwd': str(ROOT), 'target': kani.PIN['target'],
            'inventory': {h: [x.check() for x in rows] for h, rows in
                kani.kani_obligations.required('migration-reuse-' + suite, SUITES[suite], manifest=pin()).items()}}
def validate(out, suite, code):
    require(type(code) is int and code in (0, 1), 'noncanonical process exit')
    kani.validate_diagnostics((out / 'run.log').read_text())
    return kani.validate_report(json.loads((out / 'result.json').read_text()),
                                'migration-reuse-' + suite, code, manifest=pin())
def capped_result(out, suite, code):
    require(suite in ('attempt', 'negative') and type(code) is int and code == 1,
            'unqualified cap must be a real nonzero joined-attempt exit')
    report = json.loads((out / 'result.json').read_text())
    names = SUITES[suite]
    require({r['pretty_name'] for r in report['harness_metadata']} == names,
            'capped harness inventory changed')
    errors = report['error_details']; results = report['verification_results']['results']
    require(len(errors) == len(results) == 1, 'capped result population changed')
    error, result = errors[0], results[0]
    require(error['harness_id'] in names and error['has_errors'] is True
        and error['error_type'] == 'unknown_failure' and error['exit_status'] == 'timeout'
        and result['harness_id'] in names and result['status'] == 'Failure'
        and type(result['duration_ms']) is int and result['duration_ms'] >= 90000,
        'failure is not the declared ordinary harness cap')
    summary = report['verification_results']['summary']
    require(all(type(summary[k]) is int and summary[k] == v for k,v in
        {'total_harnesses': 1, 'executed': 1, 'successful': 0, 'failed': 1}.items())
        and summary['status'] == 'completed' and not result.get('checks'),
        'capped report changed or supplied successful proof checks')
    return {'status': 'UNQUALIFIED_HARNESS_CAP', 'suite': suite, 'actual_exit': code,
        'scope': SCOPE, 'downstream_contract': False, 'harness_timeout_seconds': 90}

def qualification(out, suite, code):
    report = json.loads((out / 'result.json').read_text())
    if suite in ('attempt','negative') and any(e.get('exit_status') == 'timeout' for e in report['error_details']):
        return 'migration-reuse-unqualified', capped_result(out, suite, code)
    return 'migration-reuse', {'suite': suite, 'actual_exit': code, 'summary': validate(out, suite, code)}

def run(suite):
    register(); identity = run_receipt.checkout(ROOT); before = snapshot()
    source_items(); tool = kani.kani_install.capture(kani.TEMP); out = directory(suite); stage(out, suite)
    receipt = run_receipt.write(ROOT, out, declaration(out, suite, identity, tool))
    print('MIGRATION_REUSE_RUN', suite, out, flush=True)
    with (out / 'run.log').open('w') as log:
        child = subprocess.run(command(out, suite), cwd=ROOT, env=environment(out), stdout=log, stderr=subprocess.STDOUT)
    process = {'command': command(out, suite), 'cwd': str(ROOT), 'environment': environment(out), 'returncode': child.returncode}
    (out / 'process.json').write_text(json.dumps(process, indent=2) + '\n')
    receipt.verify(); verify_stage(out, suite)
    require(snapshot() == before and run_receipt.checkout(ROOT) == identity, 'source changed during execution')
    kani.kani_install.verify(tool, kani.TEMP); kind, result = qualification(out, suite, child.returncode)
    seal = checkpoint_seal.capture(out, kind=kind, qualification=result)
    print('MIGRATION_REUSE_RESULT', result, out, seal, flush=True); return out, seal
def body_control():
    identity = run_receipt.checkout(ROOT); before = snapshot(); out = directory('body-control'); files = stage(out, 'attempt')
    path = out / 'map/build.rs'; data = path.read_bytes(); old = b'storage.deallocate(finished.block)'
    require(data.count(old) == 1, 'source pop/release anchor changed')
    path.write_bytes(data.replace(old, b'storage.deallocate(Block::NULL)')); files['map/build.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, out, {**identity, 'sources': before, 'staged': files,
        'control': 'resealed omission of actual finished-source release', 'scope': SCOPE, 'binaries': {}})
    try: verify_stage(out, 'attempt')
    except RuntimeError as error: require(str(error) == 'Migration reuse: canonical complete stage differs', 'wrong control rejection')
    else: raise RuntimeError('Changed source release admitted')
    receipt.verify(); require(snapshot() == before, 'source control input changed')
    seal = checkpoint_seal.capture(out, kind='migration-reuse-body-control', qualification={'status': 'EXPECTED_SOURCE_REJECTION'})
    print('MIGRATION_REUSE_BODY_REJECTED', out, seal, flush=True); return out, seal
def audit(out, seal):
    identity = run_receipt.checkout(ROOT); data = json.loads((out / 'inputs.json').read_text()); register()
    if 'control' in data:
        record = checkpoint_seal.verify(out, seal, factory=identity['factory'], sdk=identity['sdk'], tools={})
        expected = sources('attempt'); expected['map/build.rs'] = expected['map/build.rs'].replace(b'storage.deallocate(finished.block)', b'storage.deallocate(Block::NULL)')
        require(data == {**identity, 'sources': snapshot(), 'staged': {n: digest(v) for n, v in expected.items()},
            'control': 'resealed omission of actual finished-source release', 'scope': SCOPE, 'binaries': {}}, 'source control declaration changed')
        require(all(run_receipt.regular(out / n) and (out / n).read_bytes() == b for n, b in expected.items()), 'source control mutation changed')
        require(record['kind'] == 'migration-reuse-body-control' and record['qualification'] == {'status': 'EXPECTED_SOURCE_REJECTION'}, 'source control summary changed')
    else:
        suite = data['suite']; tool = kani.kani_install.capture(kani.TEMP)
        record = checkpoint_seal.verify(out, seal, factory=identity['factory'], sdk=identity['sdk'], tools=tool)
        require(data == declaration(out, suite, identity, tool), 'canonical declaration changed'); verify_stage(out, suite)
        process = json.loads((out / 'process.json').read_text()); code = process['returncode']
        require(process == {'command': command(out, suite), 'cwd': str(ROOT), 'environment': environment(out), 'returncode': code}, 'process changed')
        kind, result = qualification(out, suite, code)
        require(record['kind'] == kind and record['qualification'] == result, 'qualification changed')
    checkpoint_seal.verify(out, seal, factory=identity['factory'], sdk=identity['sdk'], tools={} if 'control' in data else tool)
    print('MIGRATION_REUSE_AUDIT_ACCEPTED', record['kind'], out, flush=True)

NATIVE_SCOPE = ('finite native exact complete five-row values/Drain/recursive-build caller, '
    'five effectful mapper allocations in the shared six-slot owning image, capacities3and7, '
    'three scalar patterns per shape, real natural image/neighbor Box destruction; '
    'same explicit compact codec/vector/storage instance, not production Arena or a formal full-migration theorem')
def native_environment(compiler):
    return {'PATH': str(Path(compiler['path']).parent) + ':' + BASE['PATH'],
            'RUSTC': compiler['path'], 'RUSTUP_AUTO_INSTALL': '0', 'LANG': 'C', 'LC_ALL': 'C', 'TZ': 'UTC'}
def native_declaration(out, identity, compiler):
    args = [compiler['path'], '--edition=2024', '--target', kani.PIN['target'], str(out / 'main.rs'), '-o', str(out / 'witness')]
    return {**identity, 'sources': snapshot(), 'staged': {n: digest(b) for n, b in sources('native').items()},
        'binaries': compiler, 'suite': 'native', 'scope': NATIVE_SCOPE, 'environment': native_environment(compiler),
        'compile_command': args, 'run_command': [str(out / 'witness')], 'cwd': str(ROOT), 'cases': 6}
def native():
    identity = run_receipt.checkout(ROOT); before = snapshot(); compiler = native_witness.compiler_identity()
    out = directory('native'); stage(out, 'native'); data = native_declaration(out, identity, compiler)
    receipt = run_receipt.write(ROOT, out, data); print('MIGRATION_REUSE_NATIVE', out, flush=True)
    for name, args, cap in [('compile', data['compile_command'], 90), ('run', data['run_command'], 30)]:
        code = recorded_process.run(out, name, args, data['environment'], cap, description='Migration reuse native')
        recorded = recorded_process.verify(out, name, args, cap, data['environment'], description='Migration reuse native')
        receipt.verify(); verify_stage(out, 'native')
        require(type(code) is int and code == recorded == 0 and snapshot() == before
            and native_witness.compiler_identity() == compiler, 'native process/source/compiler changed or failed')
    require((out / 'run.stdout').read_bytes() == b'MIGRATION_REUSE_NATIVE_OK\n' and not (out / 'run.stderr').read_bytes(), 'native result population changed')
    seal = checkpoint_seal.capture(out, kind='migration-reuse-native', qualification={'cases': 6, 'exits': [0, 0]},
        external={compiler['path']: compiler['sha256']})
    print('MIGRATION_REUSE_NATIVE_PASS', out, seal, flush=True); return out, seal
def native_audit(out, seal):
    identity = run_receipt.checkout(ROOT); compiler = native_witness.compiler_identity()
    record = checkpoint_seal.verify(out, seal, factory=identity['factory'], sdk=identity['sdk'], tools=compiler)
    data = json.loads((out / 'inputs.json').read_text())
    require(data == native_declaration(out, identity, compiler), 'native canonical declaration changed'); verify_stage(out, 'native')
    for name, args, cap in [('compile', data['compile_command'], 90), ('run', data['run_command'], 30)]:
        code = recorded_process.verify(out, name, args, cap, data['environment'], description='Migration reuse native')
        require(type(code) is int and code == 0, 'native actual process exit changed')
    require((out / 'run.stdout').read_bytes() == b'MIGRATION_REUSE_NATIVE_OK\n' and not (out / 'run.stderr').read_bytes(), 'native observed outcome changed')
    require(record['kind'] == 'migration-reuse-native' and record['qualification'] == {'cases': 6, 'exits': [0, 0]}
        and record['external'] == {compiler['path']: compiler['sha256']}, 'native external closure/summary changed')
    print('MIGRATION_REUSE_NATIVE_AUDIT_PASS', out, flush=True)
def main():
    parser = argparse.ArgumentParser(description=__doc__); parser.add_argument('suite', choices=('all', 'audit', 'body-control', 'native', *SUITES))
    parser.add_argument('--output', type=Path); parser.add_argument('--seal-sha256'); args = parser.parse_args()
    with (kani.TEMP / '.migration-reuse.lock').open('a') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'audit requires original path/seal')
            data = json.loads((args.output / 'inputs.json').read_text())
            if data.get('suite') == 'native': native_audit(args.output, args.seal_sha256)
            else: audit(args.output, args.seal_sha256)
            return
        outputs = [run(s) for s in SUITES] if args.suite == 'all' else [] if args.suite in ('body-control', 'native') else [run(args.suite)]
        if args.suite in ('all', 'body-control'): outputs.append(body_control())
        if args.suite in ('all', 'native'): outputs.append(native())
        print(json.dumps([{'output': str(p), 'seal_sha256': s} for p, s in outputs], indent=2))
if __name__ == '__main__':
    try: main()
    except (RuntimeError, ValueError, KeyError, BlockingIOError, subprocess.CalledProcessError) as error:
        print('Migration reuse refused:', error, file=sys.stderr); sys.exit(1)
