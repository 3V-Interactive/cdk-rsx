#!/usr/bin/env python3
"""Source selection for the conditional Store directory-metadata component.

The outer Store health/borrow/destructor and module-cell authority contracts
are deliberately outside this component.
"""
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
import provider_resource
from provider_resource import complete_item

ROOT = kani.ROOT
BACKEND = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-store/src/backend.rs'
LIB = BACKEND.with_name('lib.rs')
SCOPE = BACKEND.with_name('scope.rs')
PROOFS = ROOT / 'verification/proofs/store-bindings/kani'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {
    'positive': ('positive.rs', (
        'actual_resolution_matches_admitted_metadata',
        'actual_epoch_transition_rejects_the_old_binding',
        'actual_remove_reuse_changes_generation_and_frames_neighbor',
        'actual_high_generation_retirement_and_reuse',
        'actual_epoch_increment_matches_wider_arithmetic',
        'actual_exhaustion_preserves_the_live_binding')),
    'epoch-negative': ('negative.rs', ('negative_old_epoch_remains_valid',)),
    'generation-negative': ('negative.rs', ('negative_old_generation_remains_valid',)),
    'neighbor-negative': ('negative.rs', ('negative_conversion_changes_the_neighbor',)),
}
NEGATIVES = {'epoch-negative': 'NEGATIVE_CONTROL_STORE_OLD_EPOCH',
    'generation-negative': 'NEGATIVE_CONTROL_STORE_OLD_GENERATION',
    'neighbor-negative': 'NEGATIVE_CONTROL_STORE_NEIGHBOR'}
COMPONENT_SCOPE = ('native64 actual selected Store directory closures and conversion metadata updates; '
    'Global replaces Nyxus for the concrete metadata fixture; two-slot admitted metadata; '
    'full-width canonical slot/generation/epoch component checks and finite owning metadata caller; no Store health/borrow/destructor, '
    'actual bind/physical containment, module-cell ownership, converter or whole Store theorem')


def key(suite): return 'store-bindings-' + suite


def register():
    for suite, (_, names) in SUITES.items():
        kani.EXPECTED_HARNESSES[key(suite)] = {'proofs::' + name for name in names}
    for suite, marker in NEGATIVES.items(): kani.NEGATIVE_CONTROLS[key(suite)] = marker


def require(condition, message):
    kani.require(condition, 'Store metadata: ' + message)


def closure(method, prefix):
    """Retain the complete original closure body, including early returns."""
    selected = complete_item(method, prefix)
    require(selected.startswith(prefix) and selected.endswith('}'), 'closure boundary changed')
    return selected[len(prefix) - 1:]


def context():
    backend, lib, scope = BACKEND.read_text(), LIB.read_text(), SCOPE.read_text()
    declarations = []
    for name in ('VACANT', 'DETACHED', 'ATTACHED', 'ROOT', 'CONVERTING'):
        matches = [line for line in backend.splitlines() if line.startswith('pub(crate) const ' + name + ':')]
        require(len(matches) == 1, 'state declaration changed: ' + name)
        declarations.extend(matches)
    declarations += [complete_item(lib, '#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Error'),
        complete_item(lib, '#[repr(C)]\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]\npub struct Identity'),
        complete_item(lib, 'impl Identity {'),
        complete_item(backend, '#[repr(C)]\n#[derive(Clone, Copy)]\n#[cfg_attr(test, derive(Debug, PartialEq, Eq))]\npub(crate) struct Slot'),
        complete_item(backend, '#[repr(C)]\npub struct PhysicalDirectory'),
        complete_item(backend, 'impl PhysicalDirectory {')]
    fragments = list(declarations)
    adapters = []
    signatures = {
        'slot': 'fn metadata_slot(d: &mut PhysicalDirectory, id: Identity) -> Result<Slot>',
        'resolve_bound': 'fn metadata_resolve(d: &mut PhysicalDirectory, id: Identity, pointer: usize, binding_epoch: u64) -> Result<usize>',
        'update': 'fn metadata_update(d: &mut PhysicalDirectory, id: Identity, f: impl FnOnce(&mut Slot)) -> Result<()>',
        'insert': 'fn metadata_insert(d: &mut PhysicalDirectory, pointer: usize, physical: [u8; 32]) -> Result<Identity>',
        'remove': 'fn metadata_remove(d: &mut PhysicalDirectory, id: Identity) -> Result<Slot>',
    }
    for name, signature in signatures.items():
        start = 'pub(crate) fn ' + name + ('<' if name == 'insert' else '(')
        method = complete_item(backend, start)
        body = closure(method, 'self.directory(|d| {')
        # Only the closure, not healthy(), physical_contract(), destructor
        # registration/removal or the enclosing directory borrow, is selected.
        fragments.append(body)
        adapters.append(signature + ' ' + body)
    convert = complete_item(scope, '\n    fn convert<M: ModuleMemory, N: ModuleMemory>(')
    epoch = 'let binding_epoch = slot\n            .binding_epoch\n            .checked_add(1)\n            .ok_or(Error::GenerationExhausted)?;'
    require(convert.count(epoch) == 1, 'conversion epoch expression changed')
    fragments.append(epoch)
    adapters.append('fn metadata_next_epoch(slot: Slot) -> Result<u64> {\n' + epoch + '\nOk(binding_epoch)\n}')
    begin = closure(convert, 'self.store.update(reference.identity, |s| {')
    # Select publication after its actual physical-contract computation.
    tail = convert[convert.index('        let physical = N::physical_contract();'):]
    publish = closure(tail, '.update(reference.identity, |s| {')
    finish_anchor = '.update(reference.identity, |s| s.state = expected)'
    require(convert.count(finish_anchor) == 1, 'conversion final-state closure changed')
    fragments += [begin, publish, finish_anchor]
    adapters += ['fn metadata_begin(s: &mut Slot) ' + begin,
        'fn metadata_publish(s: &mut Slot, pointer: *mut u8, binding_epoch: u64, physical: [u8; 32]) ' + publish,
        'fn metadata_finish(s: &mut Slot, expected: u64) { s.state = expected }']
    prefix = ('#![feature(allocator_api)]\n#![allow(dead_code)]\n'
        'use std::alloc::Global as Nyxus;\ntype Result<T> = std::result::Result<T, Error>;\n'
        'struct M; impl M { const CONTRACT: [u8;32] = [5;32]; }\n'
        'struct N; impl N { const CONTRACT: [u8;32] = [7;32]; }\n')
    return prefix + '\n'.join(declarations) + '\nmod backend { pub(crate) use super::CONVERTING; }\n' + '\n'.join(adapters) + '\n', fragments


def stage(output, suite=None):
    source, fragments = context() if suite is None else staged_main(suite)
    output.mkdir(parents=True, exist_ok=True)
    (output / 'context.rs').write_text(source)
    return {'context.rs': kani.sha(output / 'context.rs')}, fragments


def verify_stage(output, suite=None):
    source, _ = context() if suite is None else staged_main(suite)
    require((output / 'context.rs').is_file() and not (output / 'context.rs').is_symlink()
            and (output / 'context.rs').read_text() == source,
            'canonical selected directory source changed')


def sources():
    return tuple(dict.fromkeys([BACKEND, LIB, SCOPE, Path(__file__), MANIFEST,
        Path(run_receipt.__file__), ROOT / 'verification/tools/provider_resource.py',
        Path(provider_resource.creusot.__file__),
        ROOT / 'verification/tools/platform_providers.py', Path(kani.__file__),
        Path(kani.__file__).with_suffix('.toml'), *kani.kani_obligations.INPUTS,
        *kani.kani_install.INPUTS, *sorted(PROOFS.glob('*.rs'))]))


def staged_main(suite):
    filename, _ = SUITES[suite]
    # Keep includes pointing at the authored source for independent line binding.
    # Exact harness selection prevents unrelated negative functions being run.
    main, fragments = context()
    return main + '\n#[cfg(kani)] mod proofs { use super::*; include!(' + json.dumps(str(PROOFS / filename)) + '); }\nfn main(){}\n', fragments


def validate_report(report, suite, code, manifest):
    summary = kani.validate_report(report, key(suite), code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key(suite), kani.EXPECTED_HARNESSES[key(suite)], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
        designated = [item for items in required.values() for item in items
            if item.category == 'assertion' and item.description == marker]
        failures = [check for result in report['verification_results']['results']
            for check in result['checks'] if check['status'] == 'Failure']
        require(len(designated) == 1 and kani.kani_obligations.check_identity(failures[0]) == designated[0],
            'negative failed away from its designated source assertion')
    return summary


def run(suite):
    register()
    manifest_bytes = MANIFEST.read_bytes()
    manifest = tomllib.loads(manifest_bytes.decode())
    kani.kani_obligations.required(key(suite), kani.EXPECTED_HARNESSES[key(suite)], manifest=manifest)
    run_receipt.checkout(ROOT)
    before = {str(p.relative_to(ROOT)): kani.sha(p) for p in sources()}
    require(hashlib.sha256(manifest_bytes).hexdigest() == before[str(MANIFEST.relative_to(ROOT))],
        'parsed manifest differs from captured source')
    tool = kani.kani_install.capture(kani.TEMP)
    output = kani.TEMP / ('store-bindings-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged, fragments = stage(output, suite)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged,
        'toolIdentity': tool, 'sourceFragments': [hashlib.sha256(x.encode()).hexdigest() for x in fragments],
        'scope': COMPONENT_SCOPE, 'suite': key(suite)})
    env = kani.environment()
    env.update(CARGO_HOME=str(kani.TEMP / 'store-bindings-cargo-home'),
        RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)')
    command = [kani.LAUNCHER / 'kani', output / 'context.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for harness in sorted(kani.EXPECTED_HARNESSES[key(suite)]): command += ['--harness', harness]
    print('Store metadata', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    require(before == {str(p.relative_to(ROOT)): kani.sha(p) for p in sources()}, 'source changed')
    kani.kani_install.verify(tool, kani.TEMP)
    verify_stage(output, suite)
    for name in ('result.json', 'run.log'):
        require(run_receipt.regular(output / name), 'missing or symlinked output: ' + name)
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    print(json.dumps({'scope': COMPONENT_SCOPE, 'status': kani.result_status(key(suite)),
        'summary': summary, 'output': str(output)}), flush=True)
    return output


def body_control():
    run_receipt.checkout(ROOT)
    before = {str(p.relative_to(ROOT)): kani.sha(p) for p in sources()}
    output = kani.TEMP / ('store-bindings-body-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged, _ = stage(output, 'positive')
    path = output / 'context.rs'
    old = 'slot.binding_epoch != binding_epoch'
    require(path.read_text().count(old) == 1, 'body mutation anchor changed')
    path.write_text(path.read_text().replace(old, 'slot.binding_epoch == binding_epoch'))
    staged['context.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged,
        'control': 'reversed actual epoch check; canonical source must refuse even a resealed mutation'})
    try: verify_stage(output, 'positive')
    except RuntimeError as error:
        require(str(error) == 'Store metadata: canonical selected directory source changed', 'unrelated body rejection')
        receipt.verify()
        require(before == {str(p.relative_to(ROOT)): kani.sha(p) for p in sources()}, 'body-control source changed')
        print('EXPECTED_STORE_BODY_REJECTION', output, flush=True)
        return output
    raise RuntimeError('Changed epoch guard admitted')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'body-control', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.store-bindings.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all', 'body-control'): body_control()
        for suite in SUITES if args.suite == 'all' else (() if args.suite == 'body-control' else (args.suite,)):
            run(suite)


if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Store metadata refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
