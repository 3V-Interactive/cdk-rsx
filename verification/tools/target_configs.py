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
from platform_providers import item

ROOT = kani.ROOT
PLATFORM = kani.PLATFORM
PROOFS = ROOT / 'verification/proofs/platform'
VALIDATION = ROOT / 'verification/proofs/page-pool/creusot/validation.rs'
DEPENDENCY = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-page-profile'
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
    return [PLATFORM / name for name in ('wasm.rs', 'memory.rs', 'profile.rs', 'memory/page_pool.rs')]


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
            ROOT / 'cdk-rsx/ver1/Cargo.toml', Path(__file__),
            Path(__file__).with_name('target_header.mjs'),
            Path(__file__).with_name('platform_providers.py'),
            Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
            PROOFS / 'kani/target_width.rs', PROOFS / 'kani/target_width_negative.rs',
            PROOFS / 'targets/header.rs', *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]


def output_dir(label):
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    return kani.TEMP / 'runs' / (stamp + '-targets-' + label + '-' + uuid.uuid4().hex[:8])


def run_kani(negative=False, timeout=90):
    suite = 'target-width-negative' if negative else 'target-width'
    kani.EXPECTED_HARNESSES.update(EXPECTED)
    kani.NEGATIVE_CONTROLS['target-width-negative'] = 'NEGATIVE_CONTROL_HEADER_WIDTH_LOSSLESS'
    kani.kani_obligations.required(suite, EXPECTED[suite])
    tool_identity = kani.kani_install.capture(kani.TEMP)
    kani.require(not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Target-width SDK must be clean')
    before = snapshot(all_inputs())
    output = output_dir(suite)
    original, suffix = stage(output, negative)
    staged = {path.name: kani.sha(path) for path in output.iterdir() if path.is_file()}
    (output / 'inputs.json').write_text(json.dumps({
        'factory': kani.git(ROOT, 'rev-parse', 'HEAD'), 'sdk': kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
        'sdkStatus': kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
        'sources': before, 'staged': staged, 'toolIdentity': tool_identity,
        'scope': 'native64 actual query/configs and explicit u32 scalar cast model; not a Wasm proof',
    }, indent=2) + '\n')
    env = kani.environment()
    env.update(CARGO_HOME=str(kani.TEMP / 'platform-cargo-home'), CARGO_TARGET_DIR=str(output / 'target'))
    args = [kani.LAUNCHER / 'cargo-kani', '--manifest-path', output / 'Cargo.toml',
            '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
            '--export-json', output / 'result.json', '--jobs', '3', '--output-format', 'terse']
    print('Target-width Kani: ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(arg) for arg in args], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    kani.require(snapshot(all_inputs()) == before, 'Target-width sources changed')
    kani.require(staged == {name: kani.sha(output / name) for name in staged}, 'Target-width staged inputs changed')
    kani.require((output / 'page_pool.rs').read_bytes() == original + suffix, 'Production source prefix changed')
    kani.kani_install.verify(tool_identity, kani.TEMP)
    kani.require((output / 'result.json').is_file(), 'No complete target-width report; inspect ' + str(output / 'run.log'))
    summary = kani.validate_run(output, suite, process.returncode)
    print(json.dumps({'status': kani.result_status(suite), 'suite': suite, 'summary': summary}))


def compiler_environment():
    env = dict(os.environ)
    for name in ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTC_WRAPPER',
                 'RUSTC_WORKSPACE_WRAPPER', 'RRT_PIC_SERVER_URL', 'RRT_PIC_STATE_DIR'):
        env.pop(name, None)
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


def compile_wasm64(output, rustc, env):
    # Use the existing product compiler and existing cached dependencies only.
    # This builds a private core, not a new tool installation or shared sysroot.
    cargo = rustc.parent / 'cargo'
    home = kani.TEMP / 'target-cargo-home'
    library = rustc.parent.parent / 'lib/rustlib/src/rust/library'
    kani.require(cargo.is_file() and home.is_dir() and (library / 'Cargo.lock').is_file(),
                 'Wasm64 check requires existing pinned Cargo/rust-src and a private populated Cargo home')
    identity = {'cargoSha256': kani.sha(cargo.resolve()), 'rustLibrarySha256': standard_library_hash(library)}
    core_env = dict(env)
    core_env.update(RUSTC=str(rustc), CARGO_HOME=str(home),
        CARGO_TARGET_DIR=str(kani.TEMP / 'target-config-wasm64-cache'),
        CARGO_UNSTABLE_CHECKSUM_FRESHNESS='true', CARGO_BUILD_FINGERPRINT='content')
    with (output / 'wasm64.log').open('w') as log:
        result = compile_command([cargo, 'generate-lockfile', '--manifest-path', output / 'Cargo.toml', '--offline'],
                                 log, core_env, output)
        kani.require(result.returncode == 0, 'Offline Wasm64 lockfile generation failed; inspect wasm64.log')
        lock_hash = kani.sha(output / 'Cargo.lock')
        for profile in (False, True):
            flags = ['--features', 'page-profile'] if profile else []
            result = compile_command([cargo, 'build', '--manifest-path', output / 'Cargo.toml',
                '--target', 'wasm64-unknown-unknown', '-Zbuild-std=core', '--locked', '--offline', *flags],
                log, core_env, output)
            kani.require(result.returncode == 0, 'Wasm64 const compilation failed; inspect wasm64.log')
    kani.require(identity == {'cargoSha256': kani.sha(cargo.resolve()),
        'rustLibrarySha256': standard_library_hash(library)}, 'Wasm64 tool/standard-library sources changed')
    kani.require(kani.sha(output / 'Cargo.lock') == lock_hash, 'Wasm64 dependency lockfile changed')
    return {**identity, 'dependencyLockSha256': lock_hash}


def run_targets(rustc, pocket_ic=None, wasm64=False):
    kani.require(not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Target/config SDK must be clean')
    before = snapshot(all_inputs())
    output = output_dir('compiled')
    stage(output)
    staged = {path.name: kani.sha(path) for path in output.iterdir() if path.is_file()}
    env = compiler_environment()
    version = subprocess.check_output([str(rustc), '--version'], env=env, text=True).strip()
    kani.require(version == equality_bridge.VERSIONS['production'], 'Wrong production compiler')
    compiler_hash = kani.sha(rustc.resolve())
    metadata = {'factory': kani.git(ROOT, 'rev-parse', 'HEAD'),
        'sdk': kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
        'sdkStatus': kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
        'sources': before, 'staged': staged, 'rustc': version, 'rustcSha256': compiler_hash,
        'scope': 'actual const compilation and header witnesses; no general target/VM proof'}
    (output / 'inputs.json').write_text(json.dumps(metadata, indent=2) + '\n')
    common = [rustc, '--edition=2024', '-Cpanic=abort', '-Copt-level=2']
    with (output / 'run.log').open('w') as log:
        for target in ('x86_64-unknown-linux-gnu', 'wasm32-unknown-unknown'):
            folder = output / target
            folder.mkdir()
            dependency = folder / 'libcdk_rsx_page_profile.rlib'
            result = compile_command([*common, '--crate-name', 'cdk_rsx_page_profile', '--crate-type=rlib',
                '--target', target, DEPENDENCY / 'src/lib.rs', '-o', dependency], log, env, output)
            kani.require(result.returncode == 0, 'Page-profile target compile failed; inspect run.log')
            link = ['--extern', 'cdk_rsx_page_profile=' + str(dependency)]
            for profile in (False, True):
                flags = ['--cfg', 'feature="page-profile"'] if profile else []
                result = compile_command([*common, '--crate-name', 'config_admission', '--crate-type=lib',
                    '--emit=metadata', '--target', target, *flags, output / 'lib.rs', *link,
                    '-o', folder / ('profile.rmeta' if profile else 'default.rmeta')], log, env, output)
                kani.require(result.returncode == 0, 'Source-known config compile failed; inspect run.log')
            if target.startswith('x86_64'):
                for name, bad in MALFORMED.items():
                    source = output / (name + '.rs')
                    source.write_text((output / 'lib.rs').read_text()
                        + '\nconst _: () = assert!(config_well_formed(' + bad + '), "NEGATIVE_CONFIG_ADMISSION");\n')
                    with (output / (name + '.log')).open('w') as negative_log:
                        result = compile_command([*common, '--crate-name', 'bad_config', '--crate-type=lib',
                            '--emit=metadata', '--target', target, source, *link, '-o', folder / 'bad.rmeta'],
                            negative_log, env, output)
                    validate_config_rejection((output / (name + '.log')).read_text(), result.returncode)
                result = compile_command([*common, '--target', target, output / 'runtime.rs', *link,
                    '-o', folder / 'header'], log, env, output)
                kani.require(result.returncode == 0, 'Native witness compile failed; inspect run.log')
                response = subprocess.check_output([str(folder / 'header')], text=True, env=env).strip()
                kani.require(response == '[64, 1, 1, 1, 0, 1]', 'Unexpected native header witness: ' + response)
                print('EXECUTED_NATIVE64_HEADER_WITNESS: ' + response, flush=True)
            elif pocket_ic:
                result = compile_command([*common, '--crate-type=cdylib', '--target', target,
                    output / 'runtime.rs', *link, '-o', folder / 'header.wasm'], log, env, output)
                kani.require(result.returncode == 0, 'Wasm32 witness compile failed; inspect run.log')
                node = shutil.which('node')
                kani.require(node is not None, 'Node is needed for the target witness')
                helpers = [ROOT / 'tests/pocketic' / name for name in ('session.mjs', 'strict-tick.mjs', 'package-lock.json')]
                helper_hashes = snapshot(helpers)
                binary_hash = kani.sha(pocket_ic.resolve())
                # Exec preserves the generic helper's server PID/cleanup. Retain
                # stderr outside its disposable state directory, even on a
                # create-instance failure before a session can be returned.
                launcher = output / 'pocketic-launcher'
                launcher.write_text('#!/bin/sh\nexec ' + shlex.quote(str(pocket_ic.resolve()))
                    + ' "$@" 2>' + shlex.quote(str(output / 'pocketic-server.log')) + '\n')
                launcher.chmod(0o755)
                # PocketIC creates AF_UNIX sockets below its state path. Nested
                # worktree/output paths exceed SUN_LEN, so own a short-lived,
                # uniquely created /tmp directory and remove it after shutdown.
                with tempfile.TemporaryDirectory(prefix='rsx-targets-') as state:
                    host = subprocess.run([node, str(Path(__file__).with_name('target_header.mjs')),
                        str(launcher), str(folder / 'header.wasm'), state],
                        cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
                (output / 'pocketic.log').write_text(host.stdout)
                kani.require(host.returncode == 0, 'Wasm32 execution failed; inspect pocketic.log and pocketic-server.log')
                kani.require(snapshot(helpers) == helper_hashes and kani.sha(pocket_ic.resolve()) == binary_hash,
                             'PocketIC execution inputs changed')
                print(host.stdout.strip(), flush=True)
                metadata.update(pocketIcSha256=binary_hash, hostSources=helper_hashes,
                                hostLauncherSha256=kani.sha(launcher),
                                hostNode=subprocess.check_output([node, '--version'], text=True).strip())
    if wasm64:
        metadata['wasm64CoreBuild'] = compile_wasm64(output, rustc, env)
    kani.require(snapshot(all_inputs()) == before and kani.sha(rustc.resolve()) == compiler_hash,
                 'Target source/compiler changed')
    kani.require(staged == {name: kani.sha(output / name) for name in staged}, 'Target staging changed')
    (output / 'inputs.json').write_text(json.dumps(metadata, indent=2) + '\n')
    print(json.dumps({'status': 'TARGET_CHECKS_PASSED', 'output': str(output),
        'executedWasm32': pocket_ic is not None, 'compiledWasm64': wasm64,
        'configFeatures': ['default', 'page-profile'],
        'scope': metadata['scope']}), flush=True)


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
