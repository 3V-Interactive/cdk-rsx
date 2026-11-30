#!/usr/bin/env python3
"""Check the production SDK ownership, codec and target package boundaries."""
import json
from pathlib import Path
import subprocess
import tomllib

FACTORY = Path(__file__).resolve().parents[2]
ROOT = FACTORY / "cdk-rsx"
metadata = json.loads(subprocess.check_output([
    'cargo', 'metadata', '--locked', '--offline', '--format-version=1',
    '--manifest-path', str(ROOT / 'Cargo.toml')], cwd=ROOT))
packages = {package['id']: package for package in metadata['packages']}
assert all(package['name'] != 'cdk-rsx-common' for package in packages.values()), 'Orchestration contracts belong to Reactor/Takt, not a common crate'
nodes = {node['id']: node for node in metadata['resolve']['nodes']}

def runtime_dependencies(name):
    roots = [identifier for identifier, package in packages.items() if package['name'] == name]
    assert len(roots) == 1, (name, roots)
    pending, visited = roots[:], set()
    while pending:
        current = pending.pop()
        for dependency in nodes[current]['deps']:
            if not any(kind['kind'] in (None, 'build') for kind in dependency['dep_kinds']):
                continue
            identifier = dependency['pkg']
            if identifier not in visited:
                visited.add(identifier)
                pending.append(identifier)
    return {packages[identifier]['name'] for identifier in visited}

assert 'cdk-rsx-ashroot' not in runtime_dependencies('cdk-rsx'), 'Ashroot stays an opt-in library'
assert 'cdk-rsx-collections' not in runtime_dependencies('cdk-rsx-store'), 'Store must not depend on collection implementations'
assert 'cdk-rsx-collections' not in runtime_dependencies('cdk-rsx'), 'SDK transport must not depend on concrete collection implementations'
for name in ('cdk-rsx', 'cdk-rsx-wire'):
    assert not {'candid', 'cdk-rsx-candid', 'candid_parser'} & runtime_dependencies(name), (name, 'public runtime must use Wire')
assert 'cdk-rsx-candid' in runtime_dependencies('cdk-rsx-management'), 'fixed management protocol owns its Candid codec'
wire = runtime_dependencies('cdk-rsx-wire')
assert {'ic-wire', 'ic-wire-derive'} <= wire and 'cdk-rsx-ic-wire' not in wire, 'the upstream IC Wire codec and derive are required'
wire_upstream = json.loads((ROOT / 'crates/cdk-rsx-wire/UPSTREAM.json').read_text())
for wire_name in ('ic-wire', 'ic-wire-derive'):
    wire_packages = [package for package in packages.values() if package['name'] == wire_name]
    assert len(wire_packages) == 1, ('one upstream package is required', wire_name, wire_packages)
    package = wire_packages[0]
    assert package['version'] == wire_upstream['version'], (wire_name, 'unexpected version')
    assert package['source'] == wire_upstream['source'], (wire_name, 'unexpected registry')
    vcs_path = Path(package['manifest_path']).with_name('.cargo_vcs_info.json')
    vcs = json.loads(vcs_path.read_text())
    assert vcs == wire_upstream['sourceVcs'][wire_name], (wire_name, 'unexpected release provenance')
assert not (ROOT / 'crates/cdk-rsx-ic-wire').exists(), 'the local IC Wire fork must be removed'
for package in packages.values():
    name = package['name']
    assert name != 'ic0' and not name.startswith(('ic-cdk', 'icrustmem', 'srrt')), ('obsolete runtime dependency', name)
    assert name not in ('ic-stable-structures', 'ic-memory'), ('competing memory runtime', name)
    for dependency in package['dependencies']:
        assert not (dependency.get('rename') or '').startswith(('icrustmem', 'srrt')), (name, 'obsolete dependency alias')
config = tomllib.loads((ROOT / '.cargo/config.toml').read_text())
assert config['build']['target'] == 'wasm64-unknown-unknown'
assert set(config['target']) == {'wasm64-unknown-unknown', 'wasm32-unknown-unknown'}
for target, maximum in [('wasm64-unknown-unknown', 6442450944), ('wasm32-unknown-unknown', 4294901760)]:
    flags = config['target'][target]['rustflags']
    assert f'-Clink-arg=--max-memory={maximum}' in flags, target
    assert '-Clink-arg=--initial-memory=31522816' in flags, target
for identifier in metadata['workspace_members']:
    package = packages[identifier]
    folder = Path(package['manifest_path']).parent
    relative = folder.relative_to(ROOT / 'crates')
    if relative.parts[:2] == ('crypto', 'vendor'):
        name = 'mlkem-portable' if folder.name == 'fips203' else folder.name
        expected = f'cdk-rsx-crypto-{name}'
    elif relative.parts[0] in ('crypto', 'compression'):
        expected = 'cdk-rsx-' + '-'.join(relative.parts)
    else:
        expected = folder.name
    assert package['name'] == expected and expected.startswith('cdk-rsx'), folder
    assert package['publish'] != [], (expected, 'SDK workspace package disables publishing')
    assert package['description'], (expected, 'registry package description')
    assert package['license'] or package['license_file'], (expected, 'registry package license')
removed_collection_path = 'cdk_rsx_' + 'store::collections'
for base in (ROOT / 'crates', ROOT / 'examples', ROOT / 'tools',
             FACTORY / 'tests/canisters', FACTORY / 'tests/authoring', FACTORY / 'tests/tools'):
    for path in base.rglob('*'):
        if path.suffix in ('.rs', '.py', '.sh') or path.name == 'Cargo.toml':
            source = path.read_text()
            if path.suffix == '.rs' or path.name == 'Cargo.toml':
                assert 'srrt' not in source, (path, 'experimental namespace in production source')
            assert removed_collection_path not in source, (path, 'Store must not reexport collections')
for path in (ROOT / 'crates/cdk-rsx-store/src').rglob('*.rs'):
    source = path.read_text()
    assert 'crate::collections' not in source, (path, 'Store contains a collection dependency')
    assert 'pub mod collections;' not in source, (path, 'Store must not reexport collections')
for package in ('cdk-rsx', 'cdk-rsx-macros', 'cdk-rsx-executor', 'cdk-rsx-sys', 'cdk-rsx-timers', 'cdk-rsx-management'):
    folder = ROOT / 'crates' / package
    assert (folder / 'LICENSE').is_file(), (package, 'upstream license')
    cargo = tomllib.loads((folder / 'Cargo.toml').read_text())
    assert cargo['package']['metadata']['docs']['rs']['default-target'] == 'wasm64-unknown-unknown', package
    for path in (folder / 'src').rglob('*.rs'):
        source = path.read_text()
        for removed in ('spawn_017_compat', 'pub mod stable;', 'pub mod storage;', 'pub fn export_candid', 'get_candid_pointer'):
            assert removed not in source, (path, removed)
for package in ('cdk-rsx-candid', 'cdk-rsx-candid-derive', 'cdk-rsx-management-types'):
    folder = ROOT / 'crates' / package
    for filename in ('LICENSE', 'UPSTREAM.json', 'UPSTREAM.md'):
        assert (folder / filename).is_file(), (package, filename)
print('PASS: wasm64-default/explicit-wasm32 SDK, Store/Collections boundary, bounded Wire runtime, production namespaces and upstream licenses')
