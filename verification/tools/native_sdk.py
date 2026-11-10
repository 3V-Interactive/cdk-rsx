"""Shared offline product-compiler environment and dependency-source capture.

This module owns build mechanics only; components own their native scenarios,
expected outcomes, source declarations and proof meanings.
"""
from pathlib import Path
import shutil
import subprocess

import kani
import native_witness

ROOT = kani.ROOT
INPUTS = (Path(__file__),)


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



def dependency_snapshot(metadata, project, *, package=None):
    """Capture external sources reachable from the selected native package.

    Cargo metadata also describes unrelated workspace members. Their private
    path dependencies are not inputs to this package's native tests. Virtual
    workspace callers name the package explicitly, matching their build command.
    """
    project = project.resolve()
    packages = {item['id']: item for item in metadata['packages']}
    nodes = {item['id']: item for item in metadata['resolve']['nodes']}
    kani.require(len(packages) == len(metadata['packages'])
                 and len(nodes) == len(metadata['resolve']['nodes']),
                 'Duplicate native dependency package/node identity')
    roots = [identifier for identifier, item in packages.items()
             if ((Path(item['manifest_path']).resolve().parent == project) if package is None
                 else (item['name'] == package
                       and Path(item['manifest_path']).resolve().parent.is_relative_to(project)))]
    kani.require(len(roots) == 1, 'Native dependency snapshot requires one selected project package')
    pending, reachable = roots[:], set()
    while pending:
        identifier = pending.pop()
        if identifier in reachable:
            continue
        kani.require(identifier in packages and identifier in nodes,
                     'Native resolved dependency lacks package/node metadata')
        reachable.add(identifier)
        pending.extend(item['pkg'] for item in nodes[identifier]['deps'])
    result = {}
    sdk = (ROOT / 'cdk-rsx').resolve()
    registry = (kani.TEMP / 'product-cargo-home/registry/src').resolve()
    for identifier in sorted(reachable):
        directory = Path(packages[identifier]['manifest_path']).resolve().parent
        if identifier in roots or directory.is_relative_to(sdk):
            continue
        kani.require(directory.is_relative_to(registry), 'Native dependency leaves the private recorded source tree')
        for path in sorted(directory.rglob('*')):
            kani.require(not path.is_symlink(), 'Symlinked native dependency input')
            if path.is_file():
                result[str(path)] = kani.sha(path)
    kani.require(result, 'Missing native dependency source inventory')
    return result
