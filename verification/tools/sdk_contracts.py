#!/usr/bin/env python3
"""Check source-bound SDK scenario contracts and their concrete native consumer."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[2]
SDK = ROOT / 'cdk-rsx'
MANIFEST = Path(__file__).resolve().parents[1] / 'contracts/sdk.json'
CALLER = MANIFEST.with_name('paused_consumer.rs')
COLLECTIONS_CALLER = MANIFEST.with_name('collections_consumer.rs')
CALLERS = {
    'call-adapter': ('paused-consumer', CALLER, ('cdk-rsx',)),
    'collections': ('collections-consumer', COLLECTIONS_CALLER, ('cdk-rsx', 'cdk-rsx-collections')),
}
MANIFEST_SHA256 = 'b506d474df9f5891be9cb8e86a44922afac32ce50fa0193b5e1f1b4e3a79b1d2'
FAMILIES = ('call-adapter', 'executor', 'store', 'reactor', 'takt', 'wire', 'rechain', 'collections', 'memory-engines')
SPECIAL = {'ic-certification': 'vendor/ic-certification',
           'cdk-rsx-crypto-hash': 'crates/crypto/hash',
           'cdk-rsx-crypto-blake3': 'crates/crypto/vendor/blake3',
           'cdk-rsx-compression-lz4': 'crates/compression/lz4',
           'lz4_flex': 'crates/compression/vendor/lz4_flex'}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def digest(data):
    return hashlib.sha256(json.dumps(data, sort_keys=True, separators=(',', ':')).encode()).hexdigest()


def package_dir(name):
    return SDK / SPECIAL.get(name, 'crates/' + name)


def product_files(root):
    # Cargo rewrites the manifest for publication. Match implementation bytes
    # independently from the producer's workspace and lockfile identity.
    paths = [root / 'build.rs'] if (root / 'build.rs').exists() else []
    for tree in ('src', 'c'):
        for path in (root / tree).rglob('*'):
            require(not path.is_symlink(), f'Symlinked source input {path}')
            # Cargo drops the BLAKE3 C directory's Git ignore metadata.
            if path.is_file() and path.suffix != '.md' and path != root / 'c/.gitignore':
                paths.append(path)
    require(paths and (root / 'src/lib.rs').is_file(), f'Incomplete crate source at {root}')
    return sorted(paths)


def sources(root):
    return digest({p.relative_to(root).as_posix(): sha(p) for p in product_files(root)})


def read_manifest():
    require(sha(MANIFEST) == MANIFEST_SHA256, 'Unreviewed SDK contract manifest')
    spec = json.loads(MANIFEST.read_text())
    require(spec['schemaVersion'] == 1 and set(spec['contracts']) == set(FAMILIES),
            'Unsupported SDK contract inventory')
    require(set(spec['reviewedUpstream']) == {'ic-certification', 'lz4_flex'},
            'Unreviewed upstream dependency inventory')
    for name, contract in spec['contracts'].items():
        require(contract['version'] == 1 and contract['evidence'] == 'native-scenarios'
                and all(contract[key] for key in ('preconditions', 'guarantees', 'trust', 'bounds',
                                                   'exclusions', 'producers')), f'Incomplete contract {name}')
        for producer in contract['producers']:
            tests = producer['tests']
            require(producer['package'] not in spec['reviewedUpstream'],
                    'Upstream alternatives cannot serve as contract producers')
            require(tests and len(set(tests)) == len(tests), f'Missing or duplicate {name} case')
    return spec


def locked_packages(spec):
    """Follow just the locked dependency closure of the selected SDK packages."""
    packages = tomllib.loads((SDK / 'Cargo.lock').read_text())['package']
    pending = {p['package'] for c in spec['contracts'].values() for p in c['producers']}
    seen = {}
    while pending:
        selector = pending.pop()
        fields = selector.split()
        candidates = [p for p in packages if p['name'] == fields[0]
                      and (len(fields) == 1 or p['version'] == fields[1])]
        require(len(candidates) == 1, 'Ambiguous or missing locked dependency ' + selector)
        pkg = candidates[0]
        key = (pkg['name'], pkg['version'])
        if key not in seen:
            seen[key] = pkg
            pending.update(pkg.get('dependencies', []))
    return [seen[k] for k in sorted(seen)]


def fixture_files(spec):
    paths = [SDK / '.cargo/config.toml', SDK / 'rust-toolchain.toml',
             ROOT / 'tools/env.sh', SDK / 'tools/env.sh', CALLER, COLLECTIONS_CALLER]
    for contract in spec['contracts'].values():
        for producer in contract['producers']:
            if producer['target'] != 'lib':
                directory = package_dir(producer['package']) / 'tests'
                paths.append(directory / (producer['target'] + '.rs'))
                paths.extend((directory / 'support').rglob('*.rs'))
    return paths


def inputs():
    spec = read_manifest()
    paths = [Path(__file__), MANIFEST, SDK / 'Cargo.toml', SDK / 'Cargo.lock', *fixture_files(spec)]
    for name in spec['packages']:
        root = package_dir(name)
        paths.extend([root / 'Cargo.toml', *product_files(root)])
    return sorted(set(paths))


def identities(spec):
    locked = locked_packages(spec)
    packages = {}
    for pkg in locked:
        if 'source' not in pkg:
            name = pkg['name']
            root = package_dir(name)
            packages[name] = dict(version=pkg['version'], sourceSha256=sources(root),
                                  manifestSha256=sha(root / 'Cargo.toml'))
    meta = tomllib.loads((SDK / 'Cargo.toml').read_text())
    workspace = meta['workspace']
    names = {p['name'] for p in locked}
    shared = {k: v for k, v in workspace['dependencies'].items()
              if (v.get('package', k) if isinstance(v, dict) else k) in names}
    profile = meta['profile']['test']
    profile['package'] = {k: v for k, v in profile['package'].items() if k in names or k == '*'}
    fixtures = {str(p.relative_to(ROOT)): sha(p) for p in fixture_files(spec)}
    return packages, digest(dict(packages=packages, locked=locked, fixtures=fixtures,
                                 workspace=workspace['package'], dependencies=shared,
                                 profile=profile, patch=meta['patch']))


def audit_source():
    spec = read_manifest()
    packages, source = identities(spec)
    drift = [name for name in sorted(set(packages) | set(spec['packages']))
             if packages.get(name) != spec['packages'].get(name)]
    require(not drift, 'SDK crate source or manifest drift: ' + ', '.join(drift))
    require(source == spec['sdkSha256'], 'SDK lock, build configuration or contract fixture drift')
    return spec


def check_toolchain(spec):
    for name in ('cargo', 'rustc'):
        version = subprocess.check_output([name, '-vV'], text=True, timeout=30)
        require(f"commit-hash: {spec['toolchain'][name]}" in version.splitlines()
                and f"host: {spec['target']}" in version.splitlines(),
                f'Wrong {name} toolchain or target. Source tools/env.sh first')


def installed_identity(spec, pkg, metadata):
    name = pkg['name']
    native = spec['packages'][name]
    root = Path(pkg['manifest_path']).parent
    upstream = spec['reviewedUpstream'].get(name)
    pin = native
    row = dict(origin=pkg['source'] or 'path', status='matched-source-only')
    if upstream and pkg['source'] is not None:
        # Cargo metadata has the resolved identity but omits the archive
        # checksum. Bind it to the same entry in the consuming workspace lock.
        lock = Path(metadata['workspace_root']) / 'Cargo.lock'
        checksums = [p.get('checksum') for p in tomllib.loads(lock.read_text())['package']
                     if p['name'] == name and p['version'] == pkg['version']
                     and p.get('source') == pkg['source']]
        require(pkg['source'] == upstream['source'] and checksums == [upstream['checksum']],
                'Unreviewed upstream identity or checksum: ' + name)
        pin = upstream
        row.update(status='reviewed-upstream-non-importable', checksum=pin['checksum'],
                   nativeSourceSha256=native['sourceSha256'])
    require(pkg['version'] == pin['version'] and sources(root) == pin['sourceSha256']
            and (not upstream or sha(root / 'Cargo.toml') == pin['manifestSha256']),
            'Installed source or version drift: ' + name)
    return dict(row, version=pkg['version'], sourceSha256=pin['sourceSha256'])


def installed_packages(spec, metadata, manifest, required=()):
    """Verify only sources reachable from the selected consumer package."""
    packages = {p['id']: p for p in metadata['packages']}
    nodes = {n['id']: n for n in metadata['resolve']['nodes']}
    pending = [i for i, p in packages.items() if Path(p['manifest_path']).resolve() == manifest.resolve()]
    require(len(pending) == 1, 'Expected one application package, not a virtual workspace')
    seen, matched = set(), {}
    while pending:
        key = pending.pop()
        if key in seen:
            continue
        seen.add(key)
        pkg = packages[key]
        pending.extend(d['pkg'] for d in nodes[key]['deps'])
        name = pkg['name']
        if name not in spec['packages']:
            continue
        require(name not in matched, 'Multiple resolved SDK packages for ' + name)
        matched[name] = installed_identity(spec, pkg, metadata)
    statuses = {}
    for family, contract in spec['contracts'].items():
        needed = {p['package'] for p in contract['producers']}
        found = sorted(needed & matched.keys())
        missing = sorted(needed - matched.keys())
        status = 'not-applicable' if not found else 'partial-source-match' if missing else 'matched-source-only'
        require(family not in required or not missing, f"{family}: missing {', '.join(missing)}")
        statuses[family] = dict(status=status, present=found, missing=missing)
    require(any(row['present'] for row in statuses.values()), 'No covered SDK component in application')
    differences = {name: spec['reviewedUpstream'][name]['difference'] for name, row in matched.items()
                   if row['status'] == 'reviewed-upstream-non-importable'}
    return dict(packages=matched, contracts=statuses, dependencyDifferences=differences,
                importable=False, scope='producer sources only, no transitive equivalence')


def verify_tests(text, tests):
    passed = re.findall(r'^test (\S+) \.\.\. ok$', text, re.M)
    summaries = re.findall(r'^test result: (.*)$', text, re.M)
    require(sorted(passed) == sorted(tests) and len(summaries) == 1
            and summaries[0].startswith(f'ok. {len(tests)} passed; 0 failed; 0 ignored; 0 measured;'),
            'Missing or unexpected native test results')


def invoke(command, env, log):
    completed = subprocess.run(command, env=env, cwd=ROOT, timeout=600, text=True,
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log.write_text(completed.stdout)
    require(completed.returncode == 0, f'Command failed, see {log}')
    return completed.stdout


def run_cases(producer, manifest, target, env, output):
    name = producer['package']
    selection = ['--lib'] if producer['target'] == 'lib' else ['--test', producer['target']]
    command = ['cargo', 'test', '--offline', '--locked', '--manifest-path', str(manifest),
               '--target', target, '-p', name, *selection, '--', '--test-threads=1',
               '--exact', *producer['tests']]
    # A package can supply both library and integration scenarios.
    log = name if producer['target'] == 'lib' else f"{name}.{producer['target']}"
    result = invoke(command, env, output / (log + '.log'))
    verify_tests(result, producer['tests'])
    print(f"{name}: {len(producer['tests'])} checked", flush=True)


def stage_caller(spec, env, output, project, name, fixture, dependencies, *, patches=()):
    # Compile a real dependent crate. Seed resolution with the producer lock,
    # then reject any dependency outside its pinned name/version/checksum set.
    project.mkdir()
    source = project / 'lib.rs'
    shutil.copyfile(fixture, source)
    manifest = project / 'Cargo.toml'
    paths = ''.join(f'[dependencies.{dep}]\npath={json.dumps(str(package_dir(dep)))}\n'
                    for dep in dependencies)
    # A standalone consumer does not inherit the SDK workspace's path overrides.
    # Use the same reviewed producer packages, checked against the lock below.
    for dep in patches:
        require(dep in spec['packages'], f'Unreviewed caller patch: {dep}')
        paths += f'[patch.crates-io.{dep}]\npath={json.dumps(str(package_dir(dep)))}\n'
    manifest.write_text(f'[workspace]\n[package]\nname="{name}"\nversion="0.0.0"\nedition="2024"\n'
                        '[lib]\npath="lib.rs"\n[profile.test]\ndebug=0\nincremental=false\n' + paths)
    lock = project / 'Cargo.lock'
    shutil.copyfile(SDK / 'Cargo.lock', lock)
    invoke(['cargo', 'metadata', '--offline', '--format-version', '1', '--manifest-path', str(manifest)],
           env, output / (name + '-resolution.log'))
    identity = lambda p: (p['name'], p['version'], p.get('source'), p.get('checksum'))
    allowed = {identity(p) for p in locked_packages(spec)}
    for pkg in tomllib.loads(lock.read_text())['package']:
        require(identity(pkg) == (name, '0.0.0', None, None) or identity(pkg) in allowed,
                'Caller dependencies differ from producer lock: ' + pkg['name'])
    return manifest


def check_caller(spec, env, stage, output, family):
    name, fixture, dependencies = CALLERS[family]
    caller = spec['contracts'][family]['consumer']
    require(caller['file'] == fixture.name, 'Unexpected consumer source')
    project = stage / name
    manifest = stage_caller(spec, env, output, project, name, fixture, dependencies)
    run_cases(dict(package=name, target='lib', tests=[caller['test']]),
              manifest, spec['target'], env, output)
    require(sha(project / 'lib.rs') == sha(fixture), 'Caller changed during execution')


def run(selected, output):
    spec = audit_source()
    check_toolchain(spec)
    output.mkdir(parents=True, exist_ok=False)
    results = {name: dict(status='not-selected') for name in FAMILIES}
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp)
        env = dict(os.environ, RUSTUP_AUTO_INSTALL='0', CARGO_NET_OFFLINE='true',
                   RUSTC=shutil.which('rustc'),
                   CARGO_TARGET_DIR=str(stage / 'target'), TMPDIR=str(stage))
        for key in list(env):
            if key in ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER') or (
                    key.startswith(('CARGO_TARGET_', 'CARGO_PROFILE_')) and key != 'CARGO_TARGET_DIR'):
                env.pop(key)
        for family in selected or FAMILIES:
            contract = spec['contracts'][family]
            for producer in contract['producers']:
                run_cases(producer, SDK / 'Cargo.toml', spec['target'], env, output)
            results[family] = dict(status='scenarios-checked', version=contract['version'],
                                   tested=contract['producers'], consumer='no-general-import')
            if family in CALLERS:
                check_caller(spec, env, stage, output, family)
                results[family]['consumer'] = contract['consumer']
    require(spec == audit_source(), 'SDK inputs changed during execution')
    check_toolchain(spec)
    return spec, dict(contracts=results)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='operation', required=True)
    commands.add_parser('audit')
    for name in ('check', 'installed'):
        cmd = commands.add_parser(name)
        cmd.add_argument('--output', type=Path, required=True)
        cmd.add_argument('--contract', action='append', choices=FAMILIES)
        if name == 'installed':
            cmd.add_argument('--manifest-path', type=Path, required=True)
    args = parser.parse_args()
    try:
        if args.operation == 'audit':
            audit_source()
            print('SDK contract source inventory checked. No native test was run.')
            return
        output = args.output.resolve()
        if args.operation == 'installed':
            spec = read_manifest()
            manifest = args.manifest_path.resolve()
            raw = subprocess.check_output(['cargo', 'metadata', '--locked', '--offline', '--format-version',
                                           '1', '--manifest-path', str(manifest)], timeout=120)
            results = installed_packages(spec, json.loads(raw), manifest, args.contract or ())
            output.mkdir(parents=True, exist_ok=False)
        else:
            spec, results = run(args.contract, output)
        summary = dict(operation=args.operation, schemaVersion=spec['schemaVersion'],
                       manifestSha256=MANIFEST_SHA256, sdkSha256=spec['sdkSha256'],
                       producerTarget=spec['target'], toolchain=spec['toolchain'], **results)
        (output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
        print(output / 'summary.json')
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'SDK contract check refused: {error}\n')


if __name__ == '__main__':
    main()
