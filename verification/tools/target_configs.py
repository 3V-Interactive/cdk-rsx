#!/usr/bin/env python3
"""Check actual pool configurations and keep target execution separate from proofs."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import re
import shutil
import shlex
import subprocess
import sys
import tempfile
import uuid

import equality_bridge
import kani
import native_witness
import run_receipt
from platform_providers import item

ROOT = kani.ROOT
PLATFORM = kani.PLATFORM
PROOFS = ROOT / 'verification/proofs/platform'
VALIDATION = ROOT / 'verification/proofs/page-pool/creusot/validation.rs'
DEPENDENCY = ROOT / 'cdk-rsx/crates/cdk-rsx-page-profile'
EXPECTED = {
    'target-width': {'page_pool::proofs::' + name for name in (
        'actual_native_committed_word', 'scalar_u64_width_projection', 'actual_builtin_configs_admitted')},
    'target-width-negative': {'page_pool::proofs::negative_header_width_always_lossless'},
}
MALFORMED = {
    'zero-reserved': 'Config { reserved_pages: 0, ..NATIVE_CONFIG }',
    'reserved-over-limit': 'Config { reserved_pages: NATIVE_CONFIG.max_pages + 1, ..NATIVE_CONFIG }',
    'over-table-capacity': 'Config { max_pages: page_pool::MAX_PAGES + 1, ..NATIVE_CONFIG }',
    'protected-overlap': 'Config { protected: Some(Run { start: 0, count: 1 }), ..NATIVE_CONFIG }',
    'protected-empty': 'Config { protected: Some(Run { start: 1, count: 0 }), ..NATIVE_CONFIG }',
    'protected-end': 'Config { protected: Some(Run { start: NATIVE_CONFIG.max_pages, count: 1 }), ..NATIVE_CONFIG }',
    'protected-overflow': 'Config { protected: Some(Run { start: usize::MAX, count: 2 }), ..NATIVE_CONFIG }',
}


def predicate_source(source):
    selected = item(source, 'pub(super) fn config_well_formed(')
    match = re.fullmatch(r'pub\(super\) fn config_well_formed\(config: Config\) -> bool \{\s*pearlite! \{(.*)\}\s*\}',
                         selected, re.S)
    kani.require(match is not None, 'Unreviewed config precondition syntax')
    # Every term in this particular logical precondition is executable Rust.
    # Preserve its expression bytes; do not learn a new predicate from results.
    return 'const fn config_well_formed(config: Config) -> bool {' + match[1] + '}\n'


def context_source():
    wasm = (PLATFORM / 'wasm.rs').read_text()
    memory = (PLATFORM / 'memory.rs').read_text()
    native = item(memory, 'fn native_pool_config() -> page_pool::Config')
    native_body = native[native.index('{'):]
    return ('use page_pool::{Config, Run};\nuse page_pool::MAX_PAGES;\n'
            'use profile::{CONTROL_BASE, WASM_PAGE};\n'
            + item(wasm, 'const POOL_CONFIG: Config') + ';\n'
            + native + '\nconst NATIVE_CONFIG: Config = ' + native_body + ';\n'
            + predicate_source(VALIDATION.read_text())
            + 'const _: () = {\n'
              'assert!(config_well_formed(NATIVE_CONFIG));\n'
              'assert!(config_well_formed(POOL_CONFIG));\n'
            + ''.join('assert!(!config_well_formed(' + bad + '));\n' for bad in MALFORMED.values())
            + '};\n')


def inputs():
    return [PLATFORM.parent / 'Cargo.toml', PLATFORM / 'wasm.rs', PLATFORM / 'memory.rs',
            PLATFORM / 'profile.rs', PLATFORM / 'memory/page_pool.rs']


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def stage(output, negative=False):
    output.mkdir(parents=True, exist_ok=False)
    original = (PLATFORM / 'memory/page_pool.rs').read_bytes()
    proof = PROOFS / 'kani' / ('target_width_negative.rs' if negative else 'target_width.rs')
    suffix = ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(proof)) + '); }\n').encode()
    (output / 'page_pool.rs').write_bytes(original + suffix)
    common = ('#[path=' + json.dumps(str(PLATFORM / 'profile.rs')) + '] mod profile;\n'
              'mod page_pool;\n' + context_source())
    (output / 'lib.rs').write_text('#![cfg_attr(not(kani),no_std)]\n'
        '#![allow(dead_code,unexpected_cfgs)]\n' + common)
    (output / 'Cargo.toml').write_text(
        '[package]\nname="target-config-proof"\nversion="0.0.0"\nedition="2024"\n'
        '[workspace]\n[features]\npage-profile=[]\n[lib]\npath="lib.rs"\n[dependencies]\n'
        'cdk-rsx-page-profile={path=' + json.dumps(str(DEPENDENCY)) + '}\n')
    memory = (PLATFORM / 'memory.rs').read_text()
    declaration = "struct VecBacking<'a>(&'a mut Vec<u8>);"
    kani.require(memory.count(declaration) == 1, 'Native backing declaration changed')
    actual_vec = declaration + '\n' + item(memory, "unsafe impl page_pool::Backing for VecBacking<'_>")
    runtime = ('#![allow(dead_code,unexpected_cfgs)]\n' + common + actual_vec
        + '\n#[path=' + json.dumps(str(PROOFS / 'targets/header.rs')) + '] mod header;\n'
          '#[cfg(not(target_arch="wasm32"))] fn main() { println!("{:?}", header::report()); }\n'
          '#[cfg(target_arch="wasm32")] #[link(wasm_import_module="ic0")] unsafe extern "C" {\n'
          'fn msg_reply_data_append(src: usize, size: usize); fn msg_reply(); }\n'
          '#[cfg(target_arch="wasm32")] #[unsafe(export_name="canister_query check")]\n'
          'pub extern "C" fn check() { let bytes=header::report(); unsafe {\n'
          'msg_reply_data_append(bytes.as_ptr() as usize, bytes.len()); msg_reply(); } }\n')
    (output / 'runtime.rs').write_text(runtime)
    return original, suffix


def all_inputs():
    return [*inputs(), VALIDATION, DEPENDENCY / 'Cargo.toml', DEPENDENCY / 'src/lib.rs',
            ROOT / 'cdk-rsx/Cargo.toml', Path(__file__),
            Path(__file__).with_name('target_header.mjs'),
            Path(__file__).with_name('platform_providers.py'),
            Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
            PROOFS / 'kani/target_width.rs', PROOFS / 'kani/target_width_negative.rs',
            PROOFS / 'targets/header.rs', *run_receipt.INPUTS, Path(native_witness.creusot.__file__),
            *native_witness.INPUTS, *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS,
            *[ROOT / 'tests/pocketic' / name for name in ('session.mjs', 'strict-tick.mjs', 'package-lock.json')]]


def output_dir(label):
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    return kani.TEMP / 'runs' / (stamp + '-targets-' + label + '-' + uuid.uuid4().hex[:8])


def validate_kani_run(output, suite, code):
    summary = kani.validate_run(output, suite, code)
    if suite == 'target-width-negative':
        report = json.loads((output / 'result.json').read_text())
        required = kani.kani_obligations.required(suite, EXPECTED[suite])
        marker = kani.kani_obligations.normalized(json.dumps(kani.NEGATIVE_CONTROLS[suite]))
        designated = [item for items in required.values() for item in items
            if item.category == 'assertion' and item.description == marker]
        failed = [check for result in report['verification_results']['results']
            for check in result['checks'] if check['status'] == 'Failure']
        kani.require(len(designated) == 1 and kani.kani_obligations.check_identity(failed[0]) == designated[0],
            'Target-width negative failed away from its designated source assertion')
    return summary


def run_kani(negative=False, timeout=90):
    checkout = run_receipt.checkout(ROOT)
    suite = 'target-width-negative' if negative else 'target-width'
    kani.EXPECTED_HARNESSES.update(EXPECTED)
    kani.NEGATIVE_CONTROLS['target-width-negative'] = 'NEGATIVE_CONTROL_HEADER_WIDTH_LOSSLESS'
    kani.kani_obligations.required(suite, EXPECTED[suite])
    before = snapshot(all_inputs())
    tool_identity = kani.kani_install.capture(kani.TEMP)
    kani.require(checkout == run_receipt.checkout(ROOT), 'Checkout changed during tool authentication')
    kani.require(snapshot(all_inputs()) == before, 'Target-width sources changed during authentication')
    output = output_dir(suite)
    original, suffix = stage(output, negative)
    staged = {path.name: kani.sha(path) for path in output.iterdir() if path.is_file()}
    receipt = run_receipt.write(ROOT, output, {
        **checkout, 'sources': before, 'staged': staged, 'toolIdentity': tool_identity,
        'scope': 'native64 actual query/configs and explicit u32 scalar cast model; not a Wasm proof',
    })

    def verify():
        receipt.verify()
        kani.require(snapshot(all_inputs()) == before, 'Target-width sources changed')
        kani.require((output / 'page_pool.rs').read_bytes() == original + suffix, 'Production source prefix changed')
        kani.kani_install.verify(tool_identity, kani.TEMP)
        receipt.verify()

    env = kani.environment()
    env.update(CARGO_HOME=str(kani.TEMP / 'platform-cargo-home'), CARGO_TARGET_DIR=str(output / 'target'))
    args = [kani.LAUNCHER / 'cargo-kani', '--manifest-path', output / 'Cargo.toml',
            '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
            '--export-json', output / 'result.json', '--jobs', '3', '--output-format', 'terse']
    print('Target-width Kani: ' + str(output), flush=True)
    verify()
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(arg) for arg in args], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    verify()
    kani.require(all(run_receipt.regular(output / name) for name in ('result.json', 'run.log')),
                 'Missing or symlinked target-width report/log')
    summary = validate_kani_run(output, suite, process.returncode)
    print(json.dumps({'status': kani.result_status(suite), 'suite': suite, 'summary': summary,
                      'output': str(output)}))
    return output


def compiler_environment():
    env = dict(os.environ)
    for name in ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTC_WRAPPER',
                 'RUSTC_WORKSPACE_WRAPPER', 'RRT_PIC_SERVER_URL', 'RRT_PIC_STATE_DIR',
                 'LD_PRELOAD', 'LD_AUDIT', 'NODE_OPTIONS', 'NODE_PATH',
                 'NODE_COMPILE_CACHE', 'NODE_V8_COVERAGE'):
        env.pop(name, None)
    env['RUSTUP_AUTO_INSTALL'] = '0'
    return env


def compile_command(args, log, env, cwd):
    return subprocess.run([str(arg) for arg in args], cwd=cwd, env=env,
                          stdout=log, stderr=subprocess.STDOUT)


def validate_config_rejection(log, returncode):
    log = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', log)
    headers = re.findall(r'^error(?:\[[^\]]+\])?: .+$', log, re.M)
    primary = [line for line in headers if not re.fullmatch(
        r'error: aborting due to 1 previous error(?:; [1-9][0-9]* warnings? emitted)?', line)]
    substantive = [re.sub(r'^error(?:\[[^\]]+\])?: ', '', line) for line in primary]
    kani.require(type(returncode) is int and returncode == 1
                 and substantive == ['evaluation panicked: NEGATIVE_CONFIG_ADMISSION'],
                 'Malformed config failed for an unrelated reason: ' + repr(headers))
    # Only the exact admitted primary/summary population may bypass the generic screen.
    kani.validate_diagnostics('\n'.join(line for line in log.splitlines() if line not in headers))


def standard_library_hash(root):
    digest = hashlib.sha256()
    for path in sorted(root.rglob('*')):
        if path.is_file():
            digest.update(path.relative_to(root).as_posix().encode() + b'\0')
            digest.update(bytes.fromhex(kani.sha(path)))
    return digest.hexdigest()


def compiler_identity(rustc, env):
    path = rustc.resolve(strict=True)
    digest = native_witness.executable_hash(path)
    version = subprocess.check_output([str(path), '--version'], env=env, text=True).strip()
    kani.require(version == equality_bridge.VERSIONS['production'], 'Wrong production compiler')
    native_witness.executable_hash(path, digest)
    kani.require(rustc.resolve(strict=True) == path, 'Target compiler selection changed')
    return {'path': str(path), 'version': version, 'sha256': digest}


def dependency_hash(root):
    root = root.resolve(strict=True)
    digest = hashlib.sha256()
    for path in sorted(root.rglob('*')):
        if path.is_symlink():
            kani.require(path.resolve(strict=True).is_relative_to(root), 'Dependency link leaves its tree')
            digest.update(path.relative_to(root).as_posix().encode() + b'\0link\0')
            digest.update(os.readlink(path).encode() + b'\0')
        if path.is_file():
            digest.update(path.relative_to(root).as_posix().encode() + b'\0')
            digest.update(bytes.fromhex(kani.sha(path)))
    return digest.hexdigest()


def wasm64_inputs(rustc):
    cargo = rustc.parent / 'cargo'
    library = rustc.parent.parent / 'lib/rustlib/src/rust/library'
    kani.require(cargo.is_file() and (kani.TEMP / 'target-cargo-home').is_dir()
                 and (library / 'Cargo.lock').is_file(),
                 'Wasm64 check requires existing pinned Cargo/rust-src and a private populated Cargo home')
    return {'cargoPath': str(cargo.resolve(strict=True)),
            'cargoSha256': native_witness.executable_hash(cargo.resolve(strict=True)),
            'rustLibrarySha256': standard_library_hash(library)}


def wasm64_environment(rustc, env):
    return dict(env, RUSTC=str(rustc), CARGO_HOME=str(kani.TEMP / 'target-cargo-home'),
        CARGO_TARGET_DIR=str(kani.TEMP / 'target-config-wasm64-cache'),
        CARGO_UNSTABLE_CHECKSUM_FRESHNESS='true', CARGO_BUILD_FINGERPRINT='content')


def compile_wasm64(output, rustc, env, identity, verify):
    # The private core is built offline from already provisioned sources/cache.
    # Cargo.lock is prepared and sealed before this compilation phase.
    with (output / 'wasm64.log').open('w') as log:
        for profile in (False, True):
            verify()
            flags = ['--features', 'page-profile'] if profile else []
            result = compile_command([identity['cargoPath'], 'build', '--manifest-path', output / 'Cargo.toml',
                '--target', 'wasm64-unknown-unknown', '-Zbuild-std=core', '--locked', '--offline', *flags],
                log, wasm64_environment(rustc, env), output)
            verify()
            kani.require(result.returncode == 0, 'Wasm64 const compilation failed; inspect wasm64.log')


def run_targets(rustc, pocket_ic=None, wasm64=False):
    checkout = run_receipt.checkout(ROOT)
    before = snapshot(all_inputs())
    host_env = compiler_environment()
    env = dict(host_env)
    env.pop('LD_LIBRARY_PATH', None)

    def verify_sources():
        kani.require(checkout == run_receipt.checkout(ROOT), 'Target checkout changed')
        kani.require(snapshot(all_inputs()) == before, 'Target source changed')

    compiler = compiler_identity(rustc, env)
    verify_sources()
    rustc_argument = rustc
    rustc = Path(compiler['path'])
    core = wasm64_inputs(rustc) if wasm64 else None
    host_inputs = None
    if pocket_ic is not None:
        node_path = shutil.which('node', path=env.get('PATH'))
        kani.require(node_path is not None, 'Node is needed for the target witness')
        node = Path(node_path).resolve(strict=True)
        pic = pocket_ic.resolve(strict=True)
        dependencies = (ROOT / 'tests/pocketic/node_modules').resolve(strict=True)
        host_inputs = {'node': {'path': str(node), 'sha256': native_witness.executable_hash(node),
            'version': subprocess.check_output([str(node), '--version'], env=env, text=True).strip()},
            'pocketIc': {'path': str(pic), 'sha256': native_witness.executable_hash(pic)},
            'nodeModules': {'path': str(dependencies), 'sha256': dependency_hash(dependencies)},
            'loaderLibraryPath': host_env.get('LD_LIBRARY_PATH')}
        verify_sources()
    output = output_dir('compiled')
    stage(output)
    for name, bad in MALFORMED.items():
        (output / (name + '.rs')).write_text((output / 'lib.rs').read_text()
            + '\nconst _: () = assert!(config_well_formed(' + bad + '), "NEGATIVE_CONFIG_ADMISSION");\n')
    if host_inputs:
        launcher = output / 'pocketic-launcher'
        launcher.write_text('#!/bin/sh\nexec ' + shlex.quote(str(pic))
            + ' "$@" 2>' + shlex.quote(str(output / 'pocketic-server.log')) + '\n')
        launcher.chmod(0o755)
    staged = {str(path.relative_to(output)): kani.sha(path) for path in output.rglob('*') if path.is_file()}
    if core:
        # Lockfile generation is preparation, not a compiled-target result. Bind
        # the existing stage and source/tool identity around that action too.
        run_receipt.verify_staged(output, staged)
        with (output / 'wasm64-prepare.log').open('w') as log:
            result = compile_command([core['cargoPath'], 'generate-lockfile', '--manifest-path',
                output / 'Cargo.toml', '--offline'], log, wasm64_environment(rustc, env), output)
        verify_sources()
        run_receipt.verify_staged(output, staged)
        kani.require(compiler_identity(rustc_argument, env) == compiler
            and wasm64_inputs(rustc) == core, 'Wasm64 preparation tools changed')
        kani.require(result.returncode == 0 and run_receipt.regular(output / 'Cargo.lock'),
                     'Offline Wasm64 lockfile preparation failed')
        staged['Cargo.lock'] = kani.sha(output / 'Cargo.lock')
    receipt = run_receipt.write(ROOT, output, {**checkout, 'sources': before, 'staged': staged,
        'compiler': compiler, 'wasm64Inputs': core, 'hostInputs': host_inputs,
        'scope': 'actual const compilation and header witnesses; no general target/VM proof'})
    artifacts = {}

    def seal(path, executable=False):
        kani.require(run_receipt.regular(path), 'Missing or substituted target artifact')
        digest = native_witness.executable_hash(path) if executable else kani.sha(path)
        artifacts[str(path.relative_to(output))] = {'sha256': digest, 'executable': executable}

    def verify():
        receipt.verify()
        verify_sources()
        kani.require(compiler_identity(rustc_argument, env) == compiler, 'Target compiler changed')
        if core:
            kani.require(wasm64_inputs(rustc) == core, 'Wasm64 tool/standard-library sources changed')
        if host_inputs:
            kani.require(pocket_ic.resolve(strict=True) == pic
                and native_witness.executable_hash(pic) == host_inputs['pocketIc']['sha256']
                and native_witness.executable_hash(node) == host_inputs['node']['sha256'], 'Target host tool changed')
            kani.require((ROOT / 'tests/pocketic/node_modules').resolve(strict=True) == dependencies
                and dependency_hash(dependencies) == host_inputs['nodeModules']['sha256'], 'Target dependencies changed')
        for name, identity in artifacts.items():
            path = output / name
            kani.require(run_receipt.regular(path) and kani.sha(path) == identity['sha256'], 'Target artifact changed')
            if identity['executable']:
                native_witness.executable_hash(path, identity['sha256'])
        receipt.verify()

    def compile_checked(args, log):
        verify()
        result = compile_command(args, log, env, output)
        verify()
        return result

    observations = {}
    common = [rustc, '--edition=2024', '-Cpanic=abort', '-Copt-level=2']
    print('Target/config output: ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        for target in ('x86_64-unknown-linux-gnu', 'wasm32-unknown-unknown'):
            folder = output / target
            folder.mkdir()
            dependency = folder / 'libcdk_rsx_page_profile.rlib'
            result = compile_checked([*common, '--crate-name', 'cdk_rsx_page_profile', '--crate-type=rlib',
                '--target', target, DEPENDENCY / 'src/lib.rs', '-o', dependency], log)
            kani.require(result.returncode == 0, 'Page-profile target compile failed; inspect run.log')
            seal(dependency)
            link = ['--extern', 'cdk_rsx_page_profile=' + str(dependency)]
            for profile in (False, True):
                flags = ['--cfg', 'feature="page-profile"'] if profile else []
                result = compile_checked([*common, '--crate-name', 'config_admission', '--crate-type=lib',
                    '--emit=metadata', '--target', target, *flags, output / 'lib.rs', *link,
                    '-o', folder / ('profile.rmeta' if profile else 'default.rmeta')], log)
                kani.require(result.returncode == 0, 'Source-known config compile failed; inspect run.log')
            if target.startswith('x86_64'):
                for name in MALFORMED:
                    with (output / (name + '.log')).open('w') as negative_log:
                        result = compile_checked([*common, '--crate-name', 'bad_config', '--crate-type=lib',
                            '--emit=metadata', '--target', target, output / (name + '.rs'), *link,
                            '-o', folder / 'bad.rmeta'], negative_log)
                    validate_config_rejection((output / (name + '.log')).read_text(), result.returncode)
                artifact = folder / 'header'
                result = compile_checked([*common, '--target', target, output / 'runtime.rs', *link,
                    '-o', artifact], log)
                kani.require(result.returncode == 0, 'Native witness compile failed; inspect run.log')
                seal(artifact, True)
                verify()
                response = subprocess.check_output([str(artifact)], text=True, env=env).strip()
                verify()
                kani.require(response == '[64, 1, 1, 1, 0, 1]', 'Unexpected native header witness: ' + response)
                observations['nativeResponse'] = response
                print('EXECUTED_NATIVE64_HEADER_WITNESS: ' + response, flush=True)
            elif host_inputs:
                artifact = folder / 'header.wasm'
                result = compile_checked([*common, '--crate-type=cdylib', '--target', target,
                    output / 'runtime.rs', *link, '-o', artifact], log)
                kani.require(result.returncode == 0, 'Wasm32 witness compile failed; inspect run.log')
                seal(artifact)
                verify()
                with tempfile.TemporaryDirectory(prefix='rsx-targets-', dir='/tmp') as state:
                    host = subprocess.run([str(node), str(Path(__file__).with_name('target_header.mjs')),
                        str(launcher), str(artifact), state], cwd=ROOT, env=host_env,
                        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
                (output / 'pocketic.log').write_text(host.stdout)
                verify()
                kani.require(host.returncode == 0, 'Wasm32 execution failed; inspect pocketic.log and pocketic-server.log')
                records = [json.loads(line) for line in host.stdout.splitlines() if line.startswith('{')]
                kani.require(records == [{'status': 'EXECUTED_WASM32_HEADER_WITNESS',
                    'response': [32, 1, 1, 0, 1, 1]}], 'Changed or missing Wasm32 header outcome')
                kani.validate_diagnostics(host.stdout)
                observations['wasm32Response'] = records[0]
                print(host.stdout.strip(), flush=True)
    if core:
        compile_wasm64(output, rustc, env, core, verify)
        observations['wasm64CoreBuild'] = {**core, 'dependencyLockSha256': kani.sha(output / 'Cargo.lock')}
    verify()
    (output / 'observations.json').write_text(json.dumps({'artifacts': artifacts, **observations}, indent=2) + '\n')
    print(json.dumps({'status': 'TARGET_CHECKS_PASSED', 'output': str(output),
        'executedWasm32': pocket_ic is not None, 'compiledWasm64': wasm64,
        'configFeatures': ['default', 'page-profile'],
        'scope': 'actual const compilation and header witnesses; no general target/VM proof'}), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('all', 'proofs', 'targets'), nargs='?', default='all')
    parser.add_argument('--rustc', type=Path, default=equality_bridge.production_compiler())
    parser.add_argument('--pocket-ic', type=Path)
    parser.add_argument('--wasm64', action='store_true', help='compile the const checks with a private source-built core')
    args = parser.parse_args()
    kani.TEMP.mkdir(exist_ok=True)
    with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.action in ('all', 'proofs'):
            run_kani()
            run_kani(True)
        if args.action in ('all', 'targets'):
            kani.require(args.rustc.is_file(), 'Existing pinned compiler required; no setup is performed')
            kani.require(args.pocket_ic is None or args.pocket_ic.is_file(), 'PocketIC binary does not exist')
            run_targets(args.rustc, args.pocket_ic, args.wasm64)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Target/config verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
