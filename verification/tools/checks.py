#!/usr/bin/env python3
"""Describe verification inputs and run bounded source-admission checks.

Descriptions are paths, never staged Rust or proof evidence. Source admission
checks existing premise policy and component source guards; it does not invoke a
solver or establish any theorem. Formal tasks retain their original runners.
"""
from __future__ import annotations

import argparse
from functools import lru_cache
import importlib
import json
import os
import subprocess
from pathlib import Path
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[2]
PROOFS = ROOT / 'verification/proofs'

# Each of these runners supplies a read-only inputs() inventory, an
# audit_source() gate and an all action that also requires its controls.
_COMPOSITION = ('typed-dispatch', 'store-fields', 'nyxus-lifecycle', 'hylix-map-laws',
                'ashroot-batch', 'rechain-admission', 'takt-persistence',
                'logged-transfer', 'hylix-induction')

# These existing functions were reviewed as path inventories. In particular,
# minima_bytes.sources() is a generator and is deliberately absent here.
_INPUTS = '''allocation_facade allocator_return app_kit ashroot_adapters ashroot_integrity async_delivery
ashroot_rebuild_owner ashroot_schema_integrity buddy_owned delivery_induction delivery_replay dex_bids engine_copy ic_protocol takt_retry
executor_registry final_slab_return hylix_cache hylix_cache_coalescing
hylix_coalescing hylix_coherence hylix_flush hylix_histories hylix_pool
hylix_publication index_delta icrc_ledger icrc_history migration_builder migration_reuse migration_shape
migration_values minima_bulk minima_bytes minima_generations minima_mapping
minima_pages minima_publication minima_wrappers nyxus_allocator_entry
nyxus_histories nyxus_slabs installed_transfer owner_collections owner_history packed_nodes peer_payment platform_scratch rechain_pure rechain_reader shared_tail slab_embedding_native sdk_contracts
slab_lifetime sparse_callbacks sparse_payload stable_authority store_childmap
store_finalization takt_keep target_configs transaction_expiry tree_deletion tree_migration tree_publication
wasm_authority working_set_coherence working_set_load'''.split()
_INPUTS.extend(component.replace('-', '_') for component in _COMPOSITION)
_LIST_SOURCES = '''ashroot_stable_rows generated_owners migration_commit
native_callbacks nested_conversion retained_regions startup_admission
store_bindings store_children store_completion store_conversion store_dirty
store_frame store_loans store_records store_retirement tripwire_window'''.split()
_SOURCE_GUARDS = {
    **{component: (component.replace('-', '_'), 'audit_source') for component in _COMPOSITION},
    'installed-transfer': ('installed_transfer', 'audit_source'),
    'allocator-return': ('allocator_return', 'audit_source'),
    'ic-protocol': ('ic_protocol', 'audit_source'),
    'icrc-ledger': ('icrc_ledger', 'audit_source'),
    'icrc-history': ('icrc_history', 'audit_source'),
    'peer-payment': ('peer_payment', 'audit_source'),
    'delivery-replay': ('delivery_replay', 'audit_source'),
    'delivery-induction': ('delivery_induction', 'audit_source'),
    'dex-bids': ('dex_bids', 'audit_source'),
    'owner-collections': ('owner_collections', 'audit_source'),
    'owner-ordered': ('app_kit', 'audit_source'),
    'owner-sequences': ('app_kit', 'audit_source'),
    'owner-indexes': ('app_kit', 'audit_source'),
    'owner-turns': ('app_kit', 'audit_source'),
    'induction': ('induct', 'audit_source'),
    'transaction-expiry': ('transaction_expiry', 'audit_source'),
    'takt-retry': ('takt_retry', 'audit_source'),
    'app-kit': ('ic_services', 'audit_source'),
    'async-delivery': ('async_delivery', 'audit_source'),
    'final-slab-return': ('final_slab_return', 'audit_source'),
    'minima-bytes': ('minima_bytes', 'audit_source'),
    'migration-builder': ('migration_builder', 'audit_source'),
    'migration-reuse': ('migration_reuse', 'source_items'),
    'store-finalization': ('store_finalization', 'manifest'),
    'engine-copy': ('engine_copy', 'audit_proofs'),
    'migration-shape': ('migration_shape', 'audit_proofs'),
    'tree-migration': ('tree_migration', 'audit_proofs'),
    'tree-publication': ('tree_publication', 'audit_proofs'),
    'platform-scratch': ('platform_scratch', 'audit_source'),
    'rechain-reader': ('rechain_reader', 'audit_source'),
    'rechain-pure': ('rechain_pure', 'audit_source'),
    'takt-keep': ('takt_keep', 'audit_source'),
}
_COMMON = ['verification/tools/**', 'tests/verification/**']



def _module(name):
    # Root orchestration may import this adapter by path. Keep the existing
    # flat verification-module imports usable without requiring caller setup.
    saved = sys.path[:]
    try:
        sys.path.insert(0, str(Path(__file__).parent))
        module = importlib.import_module(name)
        if getattr(module, 'ROOT', ROOT) != ROOT:
            raise ValueError('Verification revisions require isolated input-provider imports')
        return module
    finally:
        sys.path[:] = saved


def _root(root):
    root = Path(root).resolve()
    if root != ROOT:
        raise ValueError('Read the input adapter in the requested source tree; do not reuse another revision\'s inventories')
    actual = subprocess.check_output(['git', 'rev-parse', '--show-toplevel'], cwd=root,
                                     text=True, stderr=subprocess.DEVNULL).strip()
    if Path(actual).resolve() != root:
        raise ValueError("Verification descriptions require the requested source tree's own Git view")
    return root


def _authored_files(root=ROOT):
    root = _root(root)
    names = subprocess.check_output(['git', 'ls-files', '--cached', '--others',
        '--exclude-standard', '-z', '--', 'verification/proofs'], cwd=root).decode().split('\0')
    return sorted({root / name for name in names if name and (root / name).is_file()})


def components(root=ROOT):
    """Every authored proof source area gets a source-audit action."""
    return sorted({path.relative_to(PROOFS).parts[0] for path in _authored_files(root)
                   if len(path.relative_to(PROOFS).parts) > 1})


def _relative(path):
    path = Path(path)
    if not path.is_absolute():
        path = ROOT / path
    path = Path(os.path.normpath(path))
    if not path.is_relative_to(ROOT):
        raise ValueError(f'Verification input leaves its source tree: {path}')
    return path.relative_to(ROOT).as_posix()


def _primary_component(module):
    for name in ('PROOFS', 'PROOF', 'SPEC', 'MODEL'):
        value = getattr(module, name, None)
        if isinstance(value, Path) and value.is_relative_to(PROOFS):
            parts = value.relative_to(PROOFS).parts
            if parts:
                return parts[0]
    return None


@lru_cache(maxsize=1)
def _inventories():
    """Read only reviewed inventories; imports cannot emit bytecode during planning."""
    result = {}
    old = sys.dont_write_bytecode
    sys.dont_write_bytecode = True
    try:
        for name, function in [*((name, 'inputs') for name in _INPUTS),
                               *((name, 'sources') for name in _LIST_SOURCES)]:
            module = _module(name)
            paths = getattr(module, function)()
            if not isinstance(paths, (list, tuple)) or not all(isinstance(path, Path) for path in paths):
                raise ValueError(f'{name}.{function} is not a path inventory')
            result[name] = (_primary_component(module), sorted({_relative(path) for path in paths}))
    finally:
        sys.dont_write_bytecode = old
    return result


def _component_inputs(component, inventories):
    own = f'verification/proofs/{component}/**'
    providers = [paths for owner, paths in inventories.values() if owner == component]
    if _SOURCE_GUARDS.get(component) == ('app_kit', 'audit_source'):
        providers.append(inventories['app_kit'][1])
    if component == 'induction':
        providers.append(['verification/proofs/owner-collections/OwnerCollections.smt2'])
    # Recheck the protocol models when their SDK counterparts change. These
    # paths trigger TLC, without claiming translation of the Rust into TLA+.
    if component == 'ic-protocol':
        providers.append([f'cdk-rsx/crates/cdk-rsx-{crate}/src/**'
                          for crate in ('takt', 'reactor', 'timers')])
    if providers:
        return sorted({own, *_COMMON, *(path for paths in providers for path in paths)})
    # Older mathematical/model scopes have no component inventory API. Keep
    # their impact conservative rather than inventing precise dependencies.
    return [own, *_COMMON, 'cdk-rsx/crates/**', 'cdk-rsx/compatibility/**',
            'cdk-rsx/rust-toolchain.toml']


def descriptors(root=ROOT):
    """Task kwargs for the existing registry/executor, without launching checks."""
    _root(root)
    inventories = _inventories()
    tasks = [{
        'id': f'proof-audit:{component}', 'suite': 'proof-audit',
        'commands': [['python3', '-B', 'verification/tools/checks.py', 'audit', component]],
        'inputs': _component_inputs(component, inventories), 'timeout': 180,
    } for component in components(root)]
    # These are native scenarios with explicit caller obligations. They must
    # never share a Kani result label or silently qualify a Wasm artifact.
    tasks.append({
        'id': 'downstream:sdk-contracts', 'suite': 'downstream',
        'commands': [['python3', '-B', 'verification/tools/sdk_contracts.py', 'check',
                      '--output', '{run}/sdk-contracts']],
        'inputs': sorted({*_COMMON, 'verification/contracts/**', *inventories['sdk_contracts'][1]}),
        'rust': True, 'timeout': 1200,
    })
    tasks.append({
        'id': 'downstream:owner-collections', 'suite': 'downstream',
        'commands': [['python3', '-B', 'verification/tools/owner_collections.py', 'check',
                      '--output', '{run}/owner-collections']],
        'inputs': _component_inputs('owner-collections', inventories),
        'rust': True, 'timeout': 600,
    })
    tasks.append({
        'id': 'downstream:owner-history', 'suite': 'downstream',
        'commands': [['python3', '-B', 'verification/tools/owner_history.py',
                      '--output', '{run}/owner-history']],
        'inputs': _component_inputs('owner-collections', inventories),
        'timeout': 300,
    })
    # One task owns the sequential CLI actions that share .kani-runner.lock.
    # Kani's equality action already requires its designated negative control.
    kani = _module('kani')
    kani_obligations = _module('kani_obligations')
    manifest = tomllib.loads(kani_obligations.MANIFEST.read_text())
    formal_inputs = sorted({*_COMMON, 'cdk-rsx/crates/cdk-rsx-platform/src/**',
        *_component_inputs('platform', inventories),
        *(_relative(path) for path in kani_obligations.INPUTS),
        *(f'verification/proofs/{name}' for name in manifest['files'])})
    tool_paths = [_relative(kani.LAUNCHER / 'kani'),
                  _relative(kani.KANI / 'toolchain/bin/rustc'),
                  _relative(kani.TEMP / 'rustup/toolchains' / kani.PIN['rust_toolchain'] / 'bin/rustc')]
    tasks.append({
        'id': 'proof:kani-smoke', 'suite': 'proof',
        'commands': [
            ['python3', '-B', 'verification/tools/kani.py', 'run', 'geometry', '--timeout', '120'],
            ['python3', '-B', 'verification/tools/kani.py', 'run', 'equality', '--timeout', '120'],
            ['python3', '-B', 'verification/tools/platform_providers.py'],
            ['python3', '-B', 'verification/tools/wasm_authority.py', 'all'],
        ],
        'inputs': formal_inputs, 'clean_checkout': True, 'timeout': 1200,
        'paths': tool_paths,
    })
    # Keep each positive paired with its controls and the runner's own lease.
    # The wider migration-reuse attempt can emit an unqualified timeout record
    # with a successful process exit. Only the strict release and mapper checks belong here.
    for component, actions in (
        ('migration-reuse', ('release', 'release-negative', 'mapper', 'mapper-negative')),
        ('store-dirty', ('guard', 'flush', 'failure', 'decode-negative', 'dirty-negative', 'body')),
        ('store-finalization', ('mixed', 'mixed-negative')),
        ('rechain-reader', ('all',)),
        ('rechain-pure', ('all',)),
        ('takt-retry', ('all',)),
        ('takt-keep', ('all',)),
        ('platform-scratch', ('all',)),
        *((component, ('all',)) for component in _COMPOSITION),
    ):
        runner = 'verification/tools/' + component.replace('-', '_') + '.py'
        tasks.append({
            'id': f'proof:{component}', 'suite': 'proof',
            'commands': [['python3', '-B', runner, action] for action in actions],
            'inputs': _component_inputs(component, inventories),
            'timeout': 1500 if component == 'logged-transfer' else 1200 if component in _COMPOSITION else 900,
            'clean_checkout': True, 'paths': tool_paths,
        })
    # Keep finite design models separate from source-linked Rust proofs.
    # Supplying --jar prevents the original Reactor runner from downloading it.
    jar = 'cdk-rsx/tmp/rrt-tlc-cache/tla2tools-1.7.4.jar'
    reactor = 'cdk-rsx/crates/cdk-rsx-reactor/spec'
    for name, runner, inputs in (
        ('app-kit', 'verification/tools/app_kit.py', _component_inputs('app-kit', inventories)),
        ('ic-services', 'verification/tools/ic_services.py', _component_inputs('app-kit', inventories)),
        ('ic-cycles', 'verification/tools/ic_cycles.py',
         sorted({*_component_inputs('app-kit', inventories), 'verification/tools/ic_cycles.py'})),
        ('icrc-ledger', 'verification/tools/icrc_ledger.py', _component_inputs('icrc-ledger', inventories)),
        ('icrc-history', 'verification/tools/icrc_history.py', _component_inputs('icrc-history', inventories)),
        ('recovery', 'verification/tools/recovery.py',
         sorted({*_component_inputs('app-kit', inventories), 'verification/tools/recovery.py'})),
        ('owner-laws', 'verification/tools/owner_laws.py',
         sorted({*_component_inputs('app-kit', inventories), 'verification/tools/owner_laws.py',
                 'verification/proofs/nested-owner/**'})),
        ('reactor', reactor + '/check.py', [reactor + '/**']),
        ('ic-protocol', 'verification/tools/ic_protocol.py',
         _component_inputs('ic-protocol', inventories)),
        ('delivery-induction', 'verification/tools/delivery_induction.py',
         _component_inputs('delivery-induction', inventories)),
        ('transaction-expiry', 'verification/tools/transaction_expiry.py',
         _component_inputs('transaction-expiry', inventories)),
        ('async-delivery', 'verification/tools/async_delivery.py',
         _component_inputs('async-delivery', inventories)),
    ):
        tasks.append({
            'id': f'tla:{name}', 'suite': 'tla',
            'commands': [['python3', '-B', runner, '--jar', jar, '--output', '{run}/tla-' + name,
                          *(['--jobs', '3'] if name == 'ic-services' else [])]],
            'inputs': inputs, 'timeout': 600, 'paths': [jar],
        })
    graph_inputs = {'verification/proofs/reducer-graph/**',
                    *_component_inputs('app-kit', inventories)}
    tasks.append({
        'id': 'tla:reducer-graph', 'suite': 'tla',
        'commands': [['python3', '-B', 'verification/tools/reducer_graph.py', '--example',
                      '--jar', jar, '--output', '{run}/tla-reducer-graph']],
        'inputs': sorted(graph_inputs),
        'rust': True, 'timeout': 600, 'paths': [jar],
    })
    tasks.append({
        'id': 'tla:nested-owner', 'suite': 'tla',
        'commands': [['cargo', 'test', '--locked', '--offline', '--lib', '--manifest-path',
                      'tests/canisters/nested-owner/Cargo.toml'],
                     ['python3', '-B', 'verification/tools/nested_owner.py',
                      '--jar', jar, '--output', '{run}/tla-nested-owner']],
        'inputs': sorted(graph_inputs | {'verification/tools/nested_owner.py',
                                         'verification/proofs/nested-owner/**',
                                         'tests/Cargo.toml', 'tests/Cargo.lock', 'tests/canisters/**',
                                         'cdk-rsx/crates/**', 'cdk-rsx/vendor/**',
                                         'cdk-rsx/Cargo.toml', 'cdk-rsx/Cargo.lock'}),
        'rust': True, 'timeout': 900, 'paths': [jar],
    })
    # These tasks check the consumer-facing CLI. Only the bid design also
    # requires a solver for the separate symbolic price priority queries.
    for task_id, suite, runner in (
        ('tla:model-starter', 'tla', 'model_starter'),
        ('downstream:dex-bids', 'downstream', 'dex_bids'),
        ('downstream:peer-payment', 'downstream', 'peer_payment'),
    ):
        tasks.append({
            'id': task_id, 'suite': suite, 'node': runner == 'model_starter',
            'commands': [
                ['cargo', 'build', '--offline', '--locked', '--manifest-path',
                 'cdk-rsx/Cargo.toml', '-p', 'cdk-rsx-cli'],
                ['python3', '-B', f'verification/tools/{runner}.py', '--cli',
                 '{target}/{host}/debug/cdk-rsx', '--jar', jar,
                 '--output', '{run}/' + task_id.replace(':', '-')],
            ],
            'inputs': sorted(graph_inputs | {'cdk-rsx/crates/**', 'cdk-rsx/Cargo.toml',
                                             'cdk-rsx/Cargo.lock', 'cdk-rsx/vendor/ic-certification/**',
                                             'tests/pocketic/strict-tick.mjs', 'tests/canisters/ashroot-probe/**',
                                             'tests/pocketic/ashroot-scenario.mjs',
                                             'verification/contracts/**', 'verification/proofs/**',
                                             'verification/targets/**'}),
            'rust': True, 'timeout': 900, 'paths': [jar],
        })
    return tasks


def inputs_for(task_id, root=ROOT):
    return next(task['inputs'] for task in descriptors(root) if task['id'] == task_id)


def tooling_inputs(path, root=ROOT):
    """Attach verification unit checks to their component's same input authority."""
    _root(root)
    path = Path(path)
    name = path.stem.removeprefix('test_')
    inventories = _inventories()
    if name in inventories:
        return sorted({_relative(path), *_COMMON, *inventories[name][1]})
    # Unclassified source-bound tool tests remain conservative. This is a
    # selection boundary, not a claim that every parser unit reads all SDK code.
    return [_relative(path), *_COMMON, 'verification/proofs/**', 'verification/targets/**',
            'verification/contracts/targets.toml',
            'cdk-rsx/crates/**', 'cdk-rsx/compatibility/**']



def tooling_descriptions(root=ROOT):
    """Describe every authored verification unit group in one isolated call."""
    root = _root(root)
    names = subprocess.check_output(['git', 'ls-files', '--cached', '--others',
        '--exclude-standard', '-z', '--', 'tests/verification'], cwd=root).decode().split('\0')
    return {name: tooling_inputs(name, root) for name in sorted(set(names))
            if name and Path(name).name.startswith('test_') and Path(name).suffix == '.py'
            and (root / name).is_file()}


def audit(component):
    """Run lexical premise admission plus existing component source guards."""
    if component not in components():
        raise ValueError(f'Unknown proof source area: {component}')
    proof_admission = _module('proof_admission')
    policy = proof_admission.parse_policy(proof_admission.POLICY.read_text())
    paths = sorted(path for path in _authored_files()
                   if path.is_relative_to(PROOFS / component) and path.suffix in ('.rs', '.attrs'))
    if not paths and component not in _SOURCE_GUARDS:
        raise RuntimeError(f'No supported authored source-admission inputs for {component}')
    for path in paths:
        proof_admission.audit_file(path, policy=policy, proof_root=PROOFS)
    guard = _SOURCE_GUARDS.get(component)
    if guard:
        getattr(_module(guard[0]), guard[1])()
    if component == 'owner-collections':
        _module('owner_history').audit_source()
    return {'kind': 'source-admission', 'component': component,
            'authoredFiles': len(paths), 'componentGuard': '.'.join(guard) if guard else None,
            'claim': 'Lexical premise/source checks only; no solver proof was executed.'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='action', required=True)
    describe = commands.add_parser('describe')
    describe.add_argument('--json', action='store_true')
    describe.add_argument('--tooling', action='store_true', help='Emit unit-test input mapping instead of actions')
    check = commands.add_parser('audit')
    check.add_argument('component')
    args = parser.parse_args()
    value = (tooling_descriptions() if args.tooling else {'tasks': descriptors()}) if args.action == 'describe' else audit(args.component)
    print(json.dumps(value, indent=2))


if __name__ == '__main__':
    try:
        main()
    except (ValueError, RuntimeError, OSError, KeyError, ImportError) as error:
        print(f'Verification input/source check refused: {error}', file=sys.stderr)
        raise SystemExit(1)
