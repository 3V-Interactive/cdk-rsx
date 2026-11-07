#!/usr/bin/env python3
"""Actual Nyxus wrapper and complete Heap through an explicit local authority."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import subprocess
import sys
import tomllib
import uuid

import checkpoint_seal
import creusot
import creusot_report
import kani
import kani_obligations
import provider_resource
import run_receipt
import trusted_items

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/nyxus-allocator-entry'
PIN_PATH = Path(__file__).with_suffix('.toml')
ENTRY = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-engine-nyxus/src/allocator.rs'
TRANSIENT = kani.PLATFORM / 'transient.rs'
ALLOCATION = kani.PLATFORM / 'allocation.rs'
SUITES = {'zero': ('zero_size_valid_alignments', ('zero_layouts', 'construct_empty', 'resize_empty'), ()),
          'same-run': ('owning_direct_same_run', ('direct_same_run',), ('install', 'leave', 'with', 'release_pages', 'retire_run'))}
SCOPE = ('native64 little-endian, exact Nyxus Allocator allocate/deallocate/grow/grow_zeroed/shrink and resize; '
         'exact native backend allocate/deallocate/resize item bodies and complete actual HintedHeap/WritePriority; '
         'explicit sole UnsafeCell local-context/priority seam replaces production global lock/TLS/BTreeMap, '
         'with actual Global-owned PageSource runs and ordinary Rust linear callers; '
         'zero-size covers all native valid power-of-two alignments; same-run bounded symbolic old1..8/new1..16 '
         'align64->128 and arbitrary initialized-byte mask; unselected bytes/spare capacity never assumed initialized; '
         'NOT arbitrary layouts/history, static-native backend refinement, initialization-state observation, '
         'Rust alias/provenance validity, Wasm or KEEP theorem')
BASE_PATH = '/run/current-system/sw/bin:/usr/bin:/bin'
TAIL_SCOPE = ('native64 exact selected Nyxus resize suffix after a caller-supplied real next allocation; '
    'generic Layout sizes bounded only by its owned MaybeUninit image, Option<byte> initialization states, '
    'exact requested tail zeroing and slice metadata, untouched prefix/spare state and ultimate owner rejoin; '
    'standard Layout observation/constructor, pointer-add/write_bytes/NonNull slice metadata and permission model TCB; '
    'NO backend resize-result assumption, dispatch or backend prefix preservation/old-owner consumption theorem')
TAIL_EXPECTED = {name + '/proof.json': 'vc_' + name for name in ('resize_result_proof', 'owning_result',
    'new_tail_witness', 'no_zero_witness', 'shrinking_witness', 'empty_witness')}
TAIL_ORIGINAL = {'slice.coma': ['vc_slice'],
    'resize_result.coma': ['vc_size', 'vc_as_ptr_u8', 'vc_slice', 'vc_resize_result']}


def pin(): return tomllib.loads(PIN_PATH.read_text())


def fragments():
    source = ENTRY.read_text()
    cfg = pin()
    kani.require(kani.sha(ENTRY) == cfg['entry_sha256'], 'Strict Nyxus entry source changed')
    select = provider_resource.complete_item
    native = source[source.index('mod backend {'):source.index('#[cfg(target_family = "wasm")]')]
    declaration = '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct Nyxus;'
    kani.require(source.count(declaration) == 1, 'Actual Nyxus declaration changed')
    pieces = {'declaration': declaration, 'slice': select(source, 'fn slice('),
        'allocator': select(source, 'unsafe impl Allocator for Nyxus'),
        'resize': select(source, 'impl Nyxus {'),
        **{'backend_' + name: select(native, signature) for name, signature in (
            ('allocate', '    pub(super) fn allocate('), ('deallocate', '    pub(super) unsafe fn deallocate('),
            ('resize', '    pub(super) unsafe fn resize('))}}
    kani.require({key: hashlib.sha256(value.encode()).hexdigest() for key, value in pieces.items()} == cfg['fragments'],
                 'Strict Nyxus selected entry item changed')
    return pieces


def inputs():
    return [ENTRY, TRANSIENT, ALLOCATION, *sorted(p for p in PROOFS.rglob('*') if p.is_file()),
        *sorted(p for p in (ROOT / 'verification/tools').rglob('*')
                if p.is_file() and p.suffix in ('.py', '.toml', '.patch', '.nix'))]


def snapshot(): return {str(path.relative_to(ROOT)): kani.sha(path) for path in inputs()}


def result_tail():
    source = ENTRY.read_text()
    resize = provider_resource.complete_item(provider_resource.complete_item(source, 'impl Nyxus {'), '    unsafe fn resize(')
    start = resize.index('        if zero_tail && new.size() > old.size() {')
    body = resize[start:resize.rindex('    }')]
    kani.require(hashlib.sha256(body.encode()).hexdigest() == pin()['result_tail_sha256'], 'Selected Nyxus result suffix changed')
    return body


def tail_sources(output):
    proof = (PROOFS / 'creusot/tail.rs').read_text()
    kani.require(trusted_items.trusted_functions(proof) == ['layout_size', 'add_bytes', 'write_bytes', 'slice_proof'],
                 'Unexpected trusted tail function')
    for name, digest in pin()['trusted'].items():
        kani.require(hashlib.sha256(trusted_items.decorated_function(proof, name).encode()).hexdigest() == digest,
                     'Changed complete lower std contract/body: ' + name)
    block = provider_resource.complete_item(proof, 'extern_spec! {')
    kani.require(hashlib.sha256(block.encode()).hexdigest() == pin()['std']['extern_spec_sha256'],
                 'Changed complete Layout standard contract')
    for forbidden in ('Ghost::conjure', 'kani::assume', 'requires(false)', '#[trusted]\nunsafe fn resize_result_proof'):
        kani.require(forbidden not in proof, 'Unchecked suffix/permission assumption')
    root = ('#![feature(allocator_api)]\n#![allow(dead_code)]\nuse core::{alloc::Layout,ptr::NonNull};\n'
            'use std::alloc::AllocError;\n' + fragments()['slice'] + '\n'
            'unsafe fn resize_result(next: NonNull<u8>, old: Layout, new: Layout, zero_tail: bool) '
            '-> Result<NonNull<[u8]>, AllocError> {\n' + result_tail() + '}\nmod tail;\n')
    files = {'src/lib.rs': root.encode(), 'src/tail.rs': proof.encode()}
    files.update({name: (PROOFS / 'creusot' / name).read_bytes() for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')})
    return files


def tail_declaration(output):
    identity = creusot.TOOL.resolve().name
    env = {'PATH': str(creusot.TOOL / 'bin') + ':' + BASE_PATH, 'LC_ALL': 'C', 'LANG': 'C', 'TZ': 'UTC',
        'RUSTUP_AUTO_INSTALL': '0', 'PYTHONDONTWRITEBYTECODE': '1', 'CARGO_NET_OFFLINE': 'true',
        'CARGO_HOME': str(creusot.INSTALL / 'cargo-home'),
        'CARGO_TARGET_DIR': str(creusot.INSTALL / 'targets' / identity),
        'XDG_CACHE_HOME': str(creusot.INSTALL / 'cache' / identity), 'XDG_CONFIG_HOME': str(creusot.INSTALL / 'config')}
    commands = [[str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error', '-j', '1',
        'tail', '--only=coma', '--', '--locked', '--offline'],
        [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove', '-j', '1',
         'tail', '--', '--locked', '--offline']]
    return {'scope': TAIL_SCOPE, 'commands': commands, 'cwd': str(output), 'environment': env,
        'target': kani.PIN['target'], 'execution_profile': {'why3_seconds': 5.0, 'why3_depth': 6, 'jobs': 1,
            'strict_erasure': True, 'original_source_goals': TAIL_ORIGINAL, 'expected': TAIL_EXPECTED}}


def tail():
    original = run_receipt.checkout(ROOT)
    before = snapshot()
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    kani.require(original == run_receipt.checkout(ROOT), 'Tail identity changed during tool authentication')
    output = kani.TEMP / ('nyxus-allocator-tail-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                          + '-positive-' + uuid.uuid4().hex[:8])
    output.mkdir()
    files = tail_sources(output)
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    profile = tail_declaration(output)
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before,
        'staged': {name: kani.sha(output / name) for name in files}, 'binaries': binaries,
        **profile, 'suite': 'tail', 'lower_std_contracts': pin()['trusted']})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot() and binaries == creusot.validate_binaries(), 'Tail source/tool closure changed')
        metadata = json.loads(receipt.original)
        kani.require(all(metadata[key] == value for key, value in tail_declaration(output).items()), 'Canonical tail profile changed')
        expected = tail_sources(output)
        kani.require(metadata['staged'] == {name: hashlib.sha256(data).hexdigest() for name, data in expected.items()}
            and all((output / name).read_bytes() == data for name, data in expected.items()), 'Canonical entire tail stage changed')
    unchanged()
    print('Nyxus tail', output, flush=True)
    with (output / 'translate.log').open('w') as log:
        translated = subprocess.run(profile['commands'][0], cwd=profile['cwd'], env=profile['environment'], stdout=log, stderr=subprocess.STDOUT)
    (output / 'execution.json').write_text(json.dumps({'translation_exit': translated.returncode}) + '\n')
    unchanged()
    kani.require(translated.returncode == 0, 'Tail strict translation failed')
    root = output / 'verif/nyxus_allocator_tail_rlib'
    inventory = creusot_report.goal_inventory(root / 'tail', TAIL_EXPECTED, creusot.TOOL / 'bin/why3',
        translation_root=root, original_source_goals=TAIL_ORIGINAL,
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output, env=profile['environment'], output_dir=output / 'goal-inventory')
    (output / 'goal-inventory.json').write_text(json.dumps({'goals': {name: sorted(goals) for name, goals in inventory.goals.items()},
        'inputs': inventory.hashes, 'originals': {name: sorted(goals) for name, goals in inventory.original_source_goals.items()}}, indent=2) + '\n')
    with (output / 'prove.log').open('w') as log:
        proved = subprocess.run(profile['commands'][1], cwd=profile['cwd'], env=profile['environment'], stdout=log, stderr=subprocess.STDOUT)
    (output / 'execution.json').write_text(json.dumps({'translation_exit': translated.returncode, 'proof_exit': proved.returncode}) + '\n')
    unchanged()
    inventory.verify()
    kani.require(proved.returncode == 0, 'Tail proof did not close')
    summary = creusot_report.validate_directory(root / 'tail', inventory, expected=TAIL_EXPECTED)
    result = {'suite': 'tail', 'translation_exit': translated.returncode, 'actual_exit': proved.returncode, 'summary': summary}
    (output / 'accepted.json').write_text(json.dumps(result, indent=2) + '\n')
    digest = checkpoint_seal.capture(output, kind='nyxus-allocator-tail-batch12', qualification=result)
    print(json.dumps({**result, 'output': str(output), 'seal_sha256': digest}), flush=True)


def staged_sources(output):
    pieces = fragments()
    root = '#![feature(allocator_api)]\n#![allow(dead_code,unexpected_cfgs)]\n'
    root += '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little-endian required");\n'
    root += 'mod allocation;\nmod transient;\nmod entry {\n'
    root += 'use core::{alloc::Layout, ptr::{self,NonNull}};\nuse std::alloc::{AllocError,Allocator};\n'
    root += '\n'.join(pieces[key] for key in ('declaration', 'slice', 'allocator', 'resize'))
    root += '\nmod backend {\ninclude!(' + json.dumps(str(PROOFS / 'context.rs')) + ');\n'
    root += '\n'.join(pieces[key] for key in ('backend_allocate', 'backend_deallocate', 'backend_resize')) + '\n}\n'
    root += 'include!(' + json.dumps(str(PROOFS / 'callers.rs')) + ');\n'
    root += 'include!(' + json.dumps(str(PROOFS / 'harnesses.rs')) + ');\n}\nfn main(){}\n'
    return {'main.rs': root.encode(), 'allocation.rs': ALLOCATION.read_bytes(), 'transient.rs': TRANSIENT.read_bytes()}


def declaration(suite, output):
    toolchain = kani.KANI / 'toolchain/bin'
    env = {'PATH': str(toolchain) + ':' + BASE_PATH, 'LC_ALL': 'C', 'LANG': 'C', 'TZ': 'UTC',
        'RUSTUP_AUTO_INSTALL': '0', 'PYTHONDONTWRITEBYTECODE': '1',
        'KANI_HOME': str(kani.TEMP / kani.PIN['home_dir']), 'RUSTUP_HOME': str(kani.TEMP / 'rustup'),
        'RUSTUP_TOOLCHAIN': kani.PIN['rust_toolchain'], 'RUSTC': str(toolchain / 'rustc'), 'CARGO': str(toolchain / 'cargo'),
        'CARGO_HOME': str(kani.TEMP / 'nyxus-allocator-entry-cargo-home'), 'CARGO_NET_OFFLINE': 'true',
        'RUSTFLAGS': '--edition=2024 -A dead_code --check-cfg=cfg(test)', 'CARGO_INCREMENTAL': '0',
        'TMPDIR': str(output / 'temp')}
    argv = [str(kani.LAUNCHER / 'kani'), str(output / 'main.rs'), '--target-dir', str(output / 'target'),
        '-Z', 'unstable-options', '--harness-timeout', '90s', '--export-json', str(output / 'result.json'),
        '--jobs', '1', '--output-format', 'terse', '--exact', '--harness', 'entry::' + SUITES[suite][0]]
    return {'scope': SCOPE, 'commands': [argv], 'cwd': str(ROOT), 'environment': env, 'target': kani.PIN['target'],
        'execution_profile': {'harness_seconds': 90, 'unwind': 20 if suite == 'zero' else 80,
                              'jobs': 1, 'default_safety_checks': True, 'unwinding_assertions': True}}


def manifest(suite):
    name, callers, context = SUITES[suite]
    selectors = ['nyxus-allocator-entry/callers.rs::' + n for n in callers]
    selectors += ['nyxus-allocator-entry/context.rs::' + n for n in context]
    selectors += ['nyxus-allocator-entry/harnesses.rs::' + name]
    return {'files': pin()['files'], 'suites': {'nyxus-allocator-entry-' + suite: {'entry::' + name: selectors}}}


def validate_stage(output, metadata, suite):
    expected = declaration(suite, output)
    keys = {'scope', 'commands', 'cwd', 'environment', 'target', 'execution_profile'}
    kani.require(set(metadata) & (keys | {'command'}) == keys
                 and all(metadata[key] == value for key, value in expected.items()), 'Canonical Nyxus entry declaration changed')
    files = staged_sources(output)
    kani.require(metadata['staged'] == {name: hashlib.sha256(data).hexdigest() for name, data in files.items()}
        and all(run_receipt.regular(output / name) and (output / name).read_bytes() == data for name, data in files.items()),
        'Canonical complete Nyxus entry stage changed')


def run(suite):
    original = run_receipt.checkout(ROOT)
    before = snapshot()
    tool = kani.kani_install.capture(kani.TEMP)
    kani.require(original == run_receipt.checkout(ROOT), 'Entry source identity changed during tool authentication')
    output = kani.TEMP / ('nyxus-allocator-entry-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                           + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    (output / 'temp').mkdir()
    files = staged_sources(output)
    for name, data in files.items(): (output / name).write_bytes(data)
    staged = {name: kani.sha(output / name) for name in files}
    profile = declaration(suite, output)
    authored = manifest(suite)
    name = 'entry::' + SUITES[suite][0]
    required = kani_obligations.required('nyxus-allocator-entry-' + suite, {name}, manifest=authored)
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': staged,
        'binaries': tool, 'suite': suite, **profile, 'authored_inventory': authored,
        'source_fragments': pin()['fragments'], 'lower_boundary': 'real local owned context, not production global STATE/TLS'})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot(), 'Nyxus entry source/import closure changed')
        validate_stage(output, json.loads(receipt.original), suite)
    unchanged()
    kani.environment()
    print('Nyxus entry', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run(profile['commands'][0], cwd=profile['cwd'], env=profile['environment'],
                                 stdout=log, stderr=subprocess.STDOUT)
    (output / 'execution.json').write_text(json.dumps({'actual_exit': process.returncode}) + '\n')
    unchanged()
    kani.kani_install.verify(tool, kani.TEMP)
    key = 'nyxus-allocator-entry-' + suite
    kani.EXPECTED_HARNESSES[key] = {name}
    summary = kani.validate_run(output, key, process.returncode, manifest=authored)
    result = {'suite': suite, 'actual_exit': process.returncode, 'summary': summary,
              'authored_obligations': len(required[name])}
    (output / 'accepted.json').write_text(json.dumps(result, indent=2) + '\n')
    unchanged()
    digest = checkpoint_seal.capture(output, kind='nyxus-allocator-entry-batch12', qualification=result)
    print(json.dumps({**result, 'output': str(output), 'seal_sha256': digest}), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*SUITES, 'tail', 'all'), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.nyxus-allocator-entry.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        for suite in ('zero', 'tail') if args.suite == 'all' else (args.suite,):
            tail() if suite == 'tail' else run(suite)


if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.SubprocessError, BlockingIOError) as error:
        print('Nyxus entry refused:', error, file=sys.stderr)
        sys.exit(1)
