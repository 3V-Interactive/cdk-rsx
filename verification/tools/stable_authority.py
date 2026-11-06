#!/usr/bin/env python3
"""Actual Minima stable-provider lease operations with one supplied native owner."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tomllib
import uuid

import kani
import minima_owner
import native_witness
import run_receipt
from provider_resource import complete_item

ROOT = kani.ROOT
PRODUCT = minima_owner.PRODUCT
PROOFS = ROOT / 'verification/proofs/stable-authority'
MANIFEST = Path(__file__).with_suffix('.toml')
MEMORY = kani.PLATFORM / 'memory.rs'
REGION = kani.PLATFORM / 'memory/region.rs'
NATIVE = PROOFS / 'native'
SUITES = {
    'leases': ('leases.rs', {'proofs::leases::' + name for name in (
        'actual_view_drop_reacquire_returns_same_owned_provider',
        'actual_live_view_refuses_return_and_pins_provider',
        'actual_arena_drop_leaves_view_as_sole_provider_owner')}),
    'early-negative': ('negative.rs', {'proofs::early_negative::negative_live_view_allows_early_provider_return'}),
    'duplicate-negative': ('negative.rs', {'proofs::duplicate_negative::negative_actual_second_virtual_lease_is_rejected'}),
}
NEGATIVES = {
    'early-negative': 'NEGATIVE_CONTROL_STABLE_EARLY_RETURN',
    'duplicate-negative': 'Hylix virtual memory already leased',
}
LEASE_ASSERTION = '        assert!(\n            !self.shared.linear_leased.replace(true),\n            "Hylix virtual memory already leased"\n        );'
SCOPE = ('native64; complete actual selected Arena::hylix_memory/into_memory and ProviderLease/HylixMemory Drop bodies; '
         'supplied single move-only 16-byte Box authority and typed metadata; Nyxus parameter modeled by Global; '
         'std Rc/Cell/RefCell/compiler models are trusted; no Arena format, IC stable-world, page partition, '
         'arbitrary lifecycle or whole-engine theorem')


def key(suite): return 'stable-authority-' + suite


def register():
    for suite, (_, names) in SUITES.items(): kani.EXPECTED_HARNESSES[key(suite)] = names
    for suite, marker in NEGATIVES.items(): kani.NEGATIVE_CONTROLS[key(suite)] = marker


def inputs(native=False):
    paths = [PRODUCT, minima_owner.LIB, MEMORY, REGION, kani.PLATFORM / 'memory/error.rs',
        MANIFEST, Path(__file__), Path(minima_owner.__file__), Path(run_receipt.__file__),
        Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
        *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS,
        ROOT / 'verification/tools/provider_resource.py', ROOT / 'verification/tools/platform_providers.py',
        *native_witness.INPUTS, *sorted((PROOFS / 'kani').glob('*.rs'))]
    if native:
        paths += [path for path in NATIVE.iterdir() if path.is_file()]
        paths += [ROOT / 'tools/env.sh', ROOT / 'cdk-rsx/ver1/tools/env.sh']
        names = subprocess.check_output(['git', '-C', str(ROOT / 'cdk-rsx'), 'ls-files', 'ver1'], text=True).splitlines()
        paths += [ROOT / 'cdk-rsx' / name for name in names if name.endswith(('.rs', '.toml', '.lock'))]
    return list(dict.fromkeys(paths))


def snapshot(paths): return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def context():
    source = PRODUCT.read_text()
    prefix, fragments = minima_owner.source_context(source, minima_owner.LIB.read_text())
    tuple_declaration = 'struct ProviderLease(Root);'
    kani.require(source.splitlines().count(tuple_declaration) == 1, 'ProviderLease declaration changed')
    selected = [complete_item(source, signature) for signature in (
        'struct Shared<M: Memory>', 'impl Drop for ProviderLease',
        'pub struct Arena<M: Memory>', 'pub struct HylixMemory<M: Memory>',
        'impl<M: Memory> Drop for HylixMemory<M>')]
    selected.insert(1, tuple_declaration)
    arena = complete_item(source, 'impl<M: Memory> Arena<M>')
    methods = [complete_item(arena, signature) for signature in (
        'pub fn hylix_memory(', 'pub fn into_memory(')]
    kani.require(methods[0].count(LEASE_ASSERTION) == 1, 'Stable authority admission assertion changed')
    fragments += selected + methods
    return (prefix + '\nmod memory; use memory::Memory;\n' + '\n'.join(selected)
        + '\nimpl<M: Memory> Arena<M> {\n' + '\n'.join(methods) + '\n}\n'), fragments


def staged_sources(suite):
    prefix, fragments = context()
    memory = ('pub use crate::error::{MemoryError, MemoryResult};\n'
        'use crate::error::{MemoryError as Error, MemoryResult as Result};\n'
        'mod region; pub use region::{RetainedBounds, RetainedRegion, RetainedRegionMut};\n'
        + complete_item(MEMORY.read_text(), 'pub unsafe trait Memory {') + '\n')
    filename, _ = SUITES[suite]
    tail = ('\n#[cfg(kani)] mod proofs { use super::*; include!('
        + json.dumps(str(PROOFS / 'kani/support.rs')) + ');\nmod ' + suite.replace('-', '_')
        + ' { include!(' + json.dumps(str(PROOFS / 'kani' / filename)) + '); } }\nfn main(){}\n')
    return {'main.rs': (prefix + tail).encode(), 'memory.rs': memory.encode(),
        'memory/region.rs': REGION.read_bytes(), 'error.rs': (kani.PLATFORM / 'memory/error.rs').read_bytes()}, fragments


def stage(output, suite):
    files, fragments = staged_sources(suite)
    for name, content in files.items():
        path = output / name
        path.parent.mkdir(exist_ok=True, parents=True)
        path.write_bytes(content)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite):
    files, _ = staged_sources(suite)
    kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == content
                     for name, content in files.items()), 'Stable authority exact selected source changed')


def output_dir(label):
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / ('stable-authority-' + stamp + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def validate(output, suite, code, manifest):
    summary = kani.validate_run(output, key(suite), code, manifest=manifest)
    if suite == 'duplicate-negative':
        report = json.loads((output / 'result.json').read_text())
        failed = [check for result in report['verification_results']['results']
            for check in result['checks'] if check['status'] == 'Failure']
        source = (output / 'main.rs').read_text()
        start = source.index(LEASE_ASSERTION)
        location = failed[0].get('location', {})
        kani.require(Path(location.get('file', '')).resolve() == (output / 'main.rs').resolve()
            and str(location.get('line')) == str(source.count('\n', 0, start) + 1)
            and str(location.get('column')) == '9',
            'Duplicate lease control did not fail at the actual admission assertion')
    elif suite == 'early-negative':
        report = json.loads((output / 'result.json').read_text())
        required = kani.kani_obligations.required(key(suite), SUITES[suite][1], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
        designated = [item for items in required.values() for item in items
            if item.category == 'assertion' and item.description == marker]
        failed = [check for result in report['verification_results']['results']
            for check in result['checks'] if check['status'] == 'Failure']
        kani.require(len(designated) == 1 and kani.kani_obligations.check_identity(failed[0]) == designated[0],
            'Early-return negative failed away from its designated source assertion')
    return summary


def run(suite, timeout=90):
    register()
    manifest_bytes = MANIFEST.read_bytes()
    manifest = tomllib.loads(manifest_bytes.decode())
    kani.kani_obligations.required(key(suite), SUITES[suite][1], manifest=manifest)
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    kani.require(hashlib.sha256(manifest_bytes).hexdigest() == before[str(MANIFEST.relative_to(ROOT))],
                 'Stable authority parsed manifest differs from captured source')
    tool = kani.kani_install.capture(kani.TEMP)
    output = output_dir(suite)
    staged, fragments = stage(output, suite)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'toolIdentity': tool,
        'sourceFragments': [hashlib.sha256(part.encode()).hexdigest() for part in fragments],
        'suite': key(suite), 'scope': SCOPE})
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'stable-authority-kani-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's', '--exact',
        '--export-json', output / 'result.json']
    for harness in sorted(SUITES[suite][1]): command += ['--harness', harness]
    print('Stable authority', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    kani.require(snapshot(paths) == before, 'Stable authority input changed')
    kani.kani_install.verify(tool, kani.TEMP)
    verify_stage(output, suite)
    summary = validate(output, suite, result.returncode, manifest)
    print(json.dumps({'suite': key(suite), 'status': kani.result_status(key(suite)), 'summary': summary,
                      'output': str(output)}, indent=2), flush=True)
    return output


def body_control():
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    output = output_dir('body-control')
    staged, _ = stage(output, 'leases')
    path = output / 'main.rs'
    source = path.read_text()
    kani.require(source.count(LEASE_ASSERTION) == 1, 'Missing body-control source assertion')
    path.write_text(source.replace(LEASE_ASSERTION, LEASE_ASSERTION.replace('!self.shared', 'self.shared')))
    # Even a correctly sealed receipt for the intentionally altered context
    # cannot replace canonical correspondence to the independently held SDK.
    staged['main.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged,
        'control': 'reversed actual virtual-lease assertion; source binding must refuse'})
    try:
        verify_stage(output, 'leases')
    except RuntimeError as error:
        kani.require(str(error) == 'Stable authority exact selected source changed', 'Unrelated body-control rejection')
        receipt.verify()
        kani.require(snapshot(paths) == before, 'Body-control source changed')
        print('EXPECTED_BODY_BINDING_REJECTION', output, flush=True)
        return output
    raise RuntimeError('Modified actual lease gate was admitted')


def native_sources(fixture=None):
    selected = NATIVE if fixture is None else Path(fixture)
    files = {path.name: path.read_bytes() for path in selected.iterdir() if path.is_file()}
    manifest = files['Cargo.toml'].decode()
    old = '../../../../cdk-rsx/'
    kani.require(manifest.count(old) == 2, 'Native SDK dependency anchors changed')
    rewritten = manifest.replace(old, str(ROOT / 'cdk-rsx') + '/')
    kani.require(rewritten.replace(str(ROOT / 'cdk-rsx') + '/', old) == manifest,
                 'Native manifest source relocation changed more than dependency paths')
    files['Cargo.toml'] = rewritten.encode()
    return files


def native_environment(output, compiler):
    # Source the actual factory environment read-only; toolchains are never
    # installed/retargeted. Each mutable Cargo/target/temp path is private.
    common = Path(kani.git(ROOT, 'rev-parse', '--git-common-dir'))
    if not common.is_absolute(): common = ROOT / common
    factory = common.resolve().parent
    for name in ('tools/env.sh', 'cdk-rsx/ver1/tools/env.sh'):
        kani.require((factory / name).read_bytes() == (ROOT / name).read_bytes(),
                     'Shared production environment differs from frozen source')
    home = kani.TEMP / 'product-cargo-home'
    kani.require(home.is_dir() and not home.is_symlink(), 'Prepopulated private product Cargo home required')
    env = native_witness.environment(compiler)
    for name in ('BASH_ENV', 'ENV'): env.pop(name, None)
    env.update(CARGO_HOME=str(home), CARGO_TARGET_DIR=str(output / 'target'), TMPDIR=str(output / 'temp'),
               CARGO_NET_OFFLINE='true', RUSTUP_AUTO_INSTALL='0')
    shell = shutil.which('bash')
    kani.require(shell is not None, 'Existing Bash is required for the pinned SDK environment')
    shell = Path(shell).resolve()
    shell_sha = native_witness.executable_hash(shell)
    source = subprocess.run([str(shell), '--noprofile', '--norc', '-c', 'source "$1"; env -0',
                             'stable-authority-env', str(factory / 'tools/env.sh')],
                            cwd=ROOT, env=env, capture_output=True, timeout=30)
    kani.require(source.returncode == 0 and not source.stderr, 'Pinned native environment failed')
    env = dict(part.split('=', 1) for part in source.stdout.decode().split('\0') if part)
    kani.require(Path(env['RUSTC']).resolve() == compiler.resolve()
                 and Path(env['CARGO_HOME']).resolve() == home.resolve()
                 and Path(env['CARGO_TARGET_DIR']).resolve() == (output / 'target').resolve(),
                 'Native compiler/cache/target selection changed')
    env['RUSTFLAGS'] = '-Cpanic=unwind'
    return env, {str(factory / name): kani.sha(factory / name)
                 for name in ('tools/env.sh', 'cdk-rsx/ver1/tools/env.sh')} | {str(shell): shell_sha}


def dependency_snapshot(metadata, project):
    result = {}
    sdk = (ROOT / 'cdk-rsx').resolve()
    registry = (kani.TEMP / 'product-cargo-home/registry/src').resolve()
    for package in metadata['packages']:
        directory = Path(package['manifest_path']).resolve().parent
        if directory == project.resolve() or directory.is_relative_to(sdk): continue
        kani.require(directory.is_relative_to(registry), 'Native dependency leaves the private recorded source tree')
        for path in sorted(directory.rglob('*')):
            kani.require(not path.is_symlink(), 'Symlinked native dependency input')
            if path.is_file(): result[str(path)] = kani.sha(path)
    kani.require(result, 'Missing native dependency source inventory')
    return result


def validate_duplicate_compile(stdout, stderr, code, project):
    errors = []
    for line in stdout.splitlines():
        message = json.loads(line)
        if message.get('reason') == 'compiler-message' and message['message']['level'] == 'error':
            errors.append(message['message'])
    line = next(i for i, text in enumerate((project / 'duplicate.rs').read_text().splitlines(), 1)
                if 'drop(provider);' in text)
    kani.require(code == 101 and len(errors) == 1
        and errors[0].get('code', {}).get('code') == 'E0382'
        and errors[0]['message'] == 'use of moved value: `provider`'
        and any(span['is_primary'] and Path(span['file_name']).name == 'duplicate.rs'
                and span['line_start'] == line for span in errors[0]['spans'])
        and 'could not compile `stable-authority-native` (bin "stable-authority-duplicate") due to 1 previous error' in stderr,
        'Native physical-owner duplication did not reject at its designated move')


def native_inputs(fixture=None, extra_inputs=()):
    selected = NATIVE if fixture is None else Path(fixture)
    paths = inputs(native=False) + [path for path in selected.iterdir() if path.is_file()]
    paths += [ROOT / 'tools/env.sh', ROOT / 'cdk-rsx/ver1/tools/env.sh', *extra_inputs]
    names = subprocess.check_output(['git', '-C', str(ROOT / 'cdk-rsx'), 'ls-files', 'ver1'], text=True).splitlines()
    paths += [ROOT / 'cdk-rsx' / name for name in names if name.endswith(('.rs', '.toml', '.lock'))]
    return list(dict.fromkeys(paths))


def verify_native_inputs(paths, before):
    kani.require(snapshot(paths) == before, 'Native authority source changed')


def native(fixture=None, *, extra_inputs=(), scope=None):
    run_receipt.checkout(ROOT)
    selected = NATIVE if fixture is None else Path(fixture)
    paths = native_inputs(selected, extra_inputs)
    before = snapshot(paths)
    output = output_dir('native')
    project = output / 'project'
    project.mkdir()
    files = native_sources(selected)
    for name, data in files.items(): (project / name).write_bytes(data)
    staged = {'project/' + name: kani.sha(project / name) for name in files}
    compiler = native_witness.compiler_identity()
    cargo = (Path(compiler['path']).parent / 'cargo').resolve()
    cargo_sha = native_witness.executable_hash(cargo)
    env, environment_sources = native_environment(output, Path(compiler['path']))
    cargo_version = subprocess.run([str(cargo), '--version'], env=env, capture_output=True, text=True, timeout=30)
    kani.require(cargo_version.returncode == 0 and cargo_version.stdout.startswith('cargo 1.101.0-nightly '),
                 'Wrong native Cargo version')
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'compiler': compiler,
        'cargo': {'path': str(cargo), 'sha256': cargo_sha, 'version': cargo_version.stdout.strip()},
        'environmentSources': environment_sources,
        'scope': scope if scope is not None else
                 'finite native owning client of complete actual SDK Arena format/open and lease operations; '
                 'exclusive VecMemory provider, no IC/target/whole-engine theorem'})
    argv = [str(cargo), 'metadata', '--manifest-path', str(project / 'Cargo.toml'),
            '--locked', '--offline', '--format-version', '1']
    metadata = subprocess.run(argv, env=env, cwd=project, capture_output=True, text=True, timeout=120)
    kani.require(metadata.returncode == 0, 'Native locked dependency metadata failed: ' + metadata.stderr)
    (output / 'metadata.json').write_text(metadata.stdout)
    (output / 'metadata.stderr').write_text(metadata.stderr)
    graph = json.loads(metadata.stdout)
    dependencies = dependency_snapshot(graph, project)
    (output / 'dependencies.json').write_text(json.dumps(dependencies, indent=2) + '\n')
    sealed = {name: kani.sha(output / name) for name in ('metadata.json', 'metadata.stderr', 'dependencies.json')}

    def unchanged():
        receipt.verify()
        verify_native_inputs(paths, before)
        kani.require(native_witness.compiler_identity() == compiler, 'Native authority compiler changed')
        native_witness.executable_hash(cargo, cargo_sha)
        kani.require(all(run_receipt.regular(Path(name)) and kani.sha(Path(name)) == digest
                         for name, digest in environment_sources.items()), 'Native environment source changed')
        kani.require(dependency_snapshot(graph, project) == dependencies, 'Native dependency source changed')
        kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                         for name, digest in sealed.items()), 'Native authority recorded artifact changed')

    unchanged()
    command = [str(cargo), 'build', '--manifest-path', str(project / 'Cargo.toml'), '--locked', '--offline',
               '--target', kani.PIN['target'], '--bin', 'stable-authority-witness']
    with (output / 'compile.stdout').open('w') as stdout, (output / 'compile.stderr').open('w') as stderr:
        built = subprocess.run(command, env=env, cwd=project, stdout=stdout, stderr=stderr, timeout=180)
    unchanged()
    kani.require(built.returncode == 0, 'Complete SDK native authority client did not compile')
    native_witness.creusot.require_no_fatal_diagnostics((output / 'compile.stderr').read_text(), ())
    artifact = output / 'target' / kani.PIN['target'] / 'debug/stable-authority-witness'
    artifact_sha = native_witness.executable_hash(artifact)
    for mode in ('positive', 'duplicate-view'):
        native_witness.executable_hash(artifact, artifact_sha)
        with (output / (mode + '.stdout')).open('w') as stdout, (output / (mode + '.stderr')).open('w') as stderr:
            ran = subprocess.run([str(artifact)] + ([] if mode == 'positive' else [mode]), env=env,
                                 cwd=project, stdout=stdout, stderr=stderr, timeout=30)
        unchanged()
        native_witness.executable_hash(artifact, artifact_sha)
        stdout, stderr = (output / (mode + '.stdout')).read_text(), (output / (mode + '.stderr')).read_text()
        if mode == 'positive':
            kani.require(ran.returncode == 0 and stdout == 'STABLE_AUTHORITY_NATIVE_OK\n' and not stderr,
                         'Complete SDK native lifetime client failed')
        else:
            kani.require(ran.returncode == 101 and not stdout and stderr.count('panicked at') == 1
                         and stderr.count('Hylix virtual memory already leased') == 1
                         and 'unreachable' not in stderr, 'Native duplicate virtual lease rejected elsewhere')
    command = command[:-2] + ['--bin', 'stable-authority-duplicate', '--message-format=json']
    with (output / 'duplicate.stdout').open('w') as stdout, (output / 'duplicate.stderr').open('w') as stderr:
        rejected = subprocess.run(command, env=env, cwd=project, stdout=stdout, stderr=stderr, timeout=120)
    unchanged()
    native_witness.executable_hash(artifact, artifact_sha)
    validate_duplicate_compile((output / 'duplicate.stdout').read_text(), (output / 'duplicate.stderr').read_text(),
                               rejected.returncode, project)
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in output.iterdir() if path.is_file()}
    artifacts[str(artifact.relative_to(output))] = artifact_sha
    (output / 'native.json').write_text(json.dumps({'compiler': compiler, 'sources': before,
        'artifacts': artifacts, 'scope': scope if scope is not None else
        'complete actual SDK finite native ownership client'}, indent=2) + '\n')
    kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                     for name, digest in artifacts.items()), 'Native authority final artifacts changed')
    print('STABLE_AUTHORITY_NATIVE_PASS', output, flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', 'body-control', *SUITES), nargs='?', default='all')
    parser.add_argument('--timeout', type=int, default=90)
    args = parser.parse_args()
    kani.require(1 <= args.timeout <= 90, 'Stable authority normal cap is at most90s')
    with (kani.TEMP / '.stable-authority.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all', 'native'): native()
        if args.suite in ('all', 'body-control'): body_control()
        for suite in SUITES if args.suite == 'all' else (() if args.suite in ('body-control', 'native') else (args.suite,)):
            run(suite, args.timeout)


if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, KeyError, ValueError) as error:
        print('Stable authority refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
