#!/usr/bin/env python3
"""Separate actual zero entry, selected owned tail and finite SDK qualification."""
import native_sdk
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import re
import subprocess
import sys
import tomllib
import uuid

import checkpoint_seal
import creusot
import creusot_report
import kani
import kani_obligations
import native_witness
import provider_resource
import run_receipt
import stable_authority
import trusted_items

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/nyxus-allocator-entry'
PIN_PATH = Path(__file__).with_suffix('.toml')
ENTRY = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-engine-nyxus/src/allocator.rs'
TRANSIENT = kani.PLATFORM / 'transient.rs'
ALLOCATION = kani.PLATFORM / 'allocation.rs'
EMPTY_CALLERS = ('zero_layouts', 'construct_empty', 'resize_empty', 'shrink_empty')
SUITES = {'zero': ('zero_size_valid_alignments', EMPTY_CALLERS, ()),
          'zero-negative': ('zero_length_negative', EMPTY_CALLERS, ()),
          'same-run': ('owning_direct_same_run', ('direct_same_run',), ('install', 'leave', 'with', 'release_pages', 'retire_run'))}
NEGATIVE = 'NEGATIVE_CONTROL_NYXUS_EMPTY_SLICE_LENGTH'
ZERO_SCOPE = ('native64 little-endian exact Nyxus allocate/allocate_zeroed/grow/grow_zeroed/shrink/deallocate '
    'zero-size entry for all64x64 independent valid initial/next alignment powers and shrink back; '
    'actual noncopy empty owners, positive immediate/final result slice metadata and alignment; '
    'no physical allocation or installed backend context; standard Layout/pointer/slice/compiler TCB; '
    'NOT a nonzero allocation, backend dispatch/ownership, Rust alias or Wasm/KEEP theorem')
SCOPE = ('UNQUALIFIED native64 same-run context feasibility: exact Nyxus Allocator and resize; '
         'exact native backend allocate/deallocate/resize item bodies and complete actual HintedHeap/WritePriority; '
         'explicit sole UnsafeCell local-context/priority seam replaces production global lock/TLS/BTreeMap, '
         'with actual Global-owned PageSource runs and ordinary Rust linear callers; '
         'bounded symbolic old1..8/new1..16 '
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
TAIL_CONTROLS = ('tail-start-negative', 'tail-end-negative', 'tail-spare-negative', 'tail-prefix-negative',
                 'tail-erasure-start', 'tail-erasure-end')
ACTIONS = ('zero', 'zero-negative', 'tail', *TAIL_CONTROLS, 'empty-move', 'source-control', 'native')
NATIVE_SCOPE = ('finite actual complete SDK Nyxus Allocator: all64 empty alignment powers, sparse initialized '
    'prefix, same-class/same-run zeroed growth, moving/align-changing zeroed and ordinary growth, shrinking/zero-size '
    'release, neighbor frames and refusal retaining the old owner; uninitialized bytes are never read; '
    'native/compiler/standard allocator execution TCB, no initialization-state detector or universal proof')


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


def inputs(native=False):
    result = [ENTRY, TRANSIENT, ALLOCATION, *sorted(p for p in PROOFS.rglob('*') if p.is_file()),
        *sorted(p for p in (ROOT / 'verification/tools').rglob('*')
                if p.is_file() and p.suffix in ('.py', '.toml', '.patch', '.nix'))]
    if native:
        result += [ROOT / 'tools/env.sh', ROOT / 'cdk-rsx/ver1/tools/env.sh']
        names = subprocess.check_output(['git', '-C', str(ROOT / 'cdk-rsx'), 'ls-files', 'ver1'], text=True).splitlines()
        result += [ROOT / 'cdk-rsx' / name for name in names if name.endswith(('.rs', '.toml', '.lock'))]
    return list(dict.fromkeys(result))


def snapshot(native=False): return {str(path.relative_to(ROOT)): kani.sha(path) for path in inputs(native)}


def result_tail():
    source = ENTRY.read_text()
    resize = provider_resource.complete_item(provider_resource.complete_item(source, 'impl Nyxus {'), '    unsafe fn resize(')
    start = resize.index('        if zero_tail && new.size() > old.size() {')
    body = resize[start:resize.rindex('    }')]
    kani.require(hashlib.sha256(body.encode()).hexdigest() == pin()['result_tail_sha256'], 'Selected Nyxus result suffix changed')
    return body


def mutate_tail(proof, control):
    if control is None: return proof
    anchors = {
        'tail-start-negative': ('image[1]@ == Some(0u8) && image[2]@ == Some(0u8)',
            'image[1]@ == None && image[2]@ == Some(0u8)'),
        'tail-end-negative': ('image[1]@ == Some(0u8) && image[2]@ == Some(0u8)',
            'image[1]@ == Some(0u8) && image[2]@ == Some(0xa5u8)'),
        'tail-spare-negative': ('proof_assert!(image[3]@ == None);', 'proof_assert!(image[3]@ == Some(0u8));'),
        'tail-prefix-negative': ('proof_assert!(image[0]@ == Some(0x51u8));', 'proof_assert!(image[0]@ == Some(0u8));'),
        'tail-erasure-start': ('add_bytes(next.as_ptr(), old.size(), ghost!(&**own))',
            'add_bytes(next.as_ptr(), old.size() + 1, ghost!(&**own))'),
        'tail-erasure-end': ('new.size() - old.size(), ghost!(&mut **own)',
            'new.size() - old.size() - 1, ghost!(&mut **own)'),
    }
    old, new = anchors[control]
    kani.require(proof.count(old) == 1, 'Ambiguous tail control')
    return proof.replace(old, new)


def tail_sources(output, control=None):
    proof = (PROOFS / 'creusot/tail.rs').read_text()
    kani.require(trusted_items.trusted_functions(proof) == ['layout_size', 'add_bytes', 'write_bytes', 'slice_proof'],
                 'Unexpected trusted tail function')
    kani.require(set(pin()['trusted']) == {'layout_size', 'add_bytes', 'write_bytes', 'slice_proof'}, 'Incomplete lower std trust pins')
    for name, digest in pin()['trusted'].items():
        kani.require(hashlib.sha256(trusted_items.decorated_function(proof, name).encode()).hexdigest() == digest,
                     'Changed complete lower std contract/body: ' + name)
    block = provider_resource.complete_item(proof, 'extern_spec! {')
    kani.require(hashlib.sha256(block.encode()).hexdigest() == pin()['std']['extern_spec_sha256'],
                 'Changed complete Layout standard contract')
    for forbidden in ('Ghost::conjure', 'kani::assume', 'requires(false)', '#[trusted]\nunsafe fn resize_result_proof'):
        kani.require(forbidden not in proof, 'Unchecked suffix/permission assumption')
    ordinary = re.sub(r'#\[erasure\([^\n]+\)\]', '', proof)
    forbidden = {'resize_result', 'slice', 'assume', 'admit', 'conjure'}
    kani.require(not any(token.text in forbidden for token in kani_obligations.tokens(ordinary)),
                 'Checked tail called an unproved target or assumption')
    root = ('#![feature(allocator_api)]\n#![allow(dead_code)]\n'
            '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little-endian required");\n'
            'use core::{alloc::Layout,ptr::NonNull};\n'
            'use std::alloc::AllocError;\n' + fragments()['slice'] + '\n'
            'unsafe fn resize_result(next: NonNull<u8>, old: Layout, new: Layout, zero_tail: bool) '
            '-> Result<NonNull<[u8]>, AllocError> {\n' + result_tail() + '}\nmod tail;\n')
    files = {'src/lib.rs': root.encode(), 'src/tail.rs': mutate_tail(proof, control).encode()}
    files.update({name: (PROOFS / 'creusot' / name).read_bytes() for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')})
    return files


def tail_declaration(output, control=None):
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
    if control and control.startswith('tail-erasure-'): commands = commands[:1]
    return {'scope': TAIL_SCOPE, 'commands': commands, 'cwd': str(output), 'environment': env,
        'target': kani.PIN['target'], 'execution_profile': {'why3_seconds': 5.0, 'why3_depth': 6, 'jobs': 1,
            'strict_erasure': True, 'original_source_goals': TAIL_ORIGINAL, 'expected': TAIL_EXPECTED, 'control': control,
            'cargo_configuration': 'absent in CARGO_HOME and cwd ancestors'}}


def tail(control=None):
    original = run_receipt.checkout(ROOT)
    before = snapshot()
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    kani.require(original == run_receipt.checkout(ROOT), 'Tail identity changed during tool authentication')
    output = kani.TEMP / ('nyxus-allocator-tail-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                          + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    files = tail_sources(output, control)
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    profile = tail_declaration(output, control)
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before,
        'staged': {name: kani.sha(output / name) for name in files}, 'binaries': binaries,
        **profile, 'suite': control or 'tail', 'lower_std_contracts': pin()['trusted']})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot() and binaries == creusot.validate_binaries(), 'Tail source/tool closure changed')
        metadata = json.loads(receipt.original)
        validate_component(output, metadata, control or 'tail')
    unchanged()
    print('Nyxus tail', output, flush=True)
    with (output / 'translate.log').open('w') as log:
        translated = subprocess.run(profile['commands'][0], cwd=profile['cwd'], env=profile['environment'], stdout=log, stderr=subprocess.STDOUT)
    (output / 'execution.json').write_text(json.dumps({'translation_exit': translated.returncode}) + '\n')
    unchanged()
    if control and control.startswith('tail-erasure-'):
        creusot.require_erasure_rejection((output / 'translate.log').read_text(), translated.returncode, 'tail::resize_result_proof')
        return seal(output, {'suite': control, 'actual_exit': translated.returncode, 'strict_erasure_rejection': True})
    kani.require(translated.returncode == 0, 'Tail strict translation failed')
    validate_tail_diagnostics((output / 'translate.log').read_text())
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
    if control:
        creusot.require_logical_rejection((output / 'prove.log').read_text(), proved.returncode, 'vc_new_tail_witness')
        summary = creusot_report.validate_negative_directory(root / 'tail', inventory, TAIL_EXPECTED, 'new_tail_witness/proof.json')
    else:
        kani.require(proved.returncode == 0, 'Tail proof did not close')
        creusot.require_no_fatal_diagnostics((output / 'prove.log').read_text(), ())
        summary = creusot_report.validate_directory(root / 'tail', inventory, expected=TAIL_EXPECTED)
    return seal(output, {'suite': control or 'tail', 'translation_exit': translated.returncode,
        'actual_exit': proved.returncode, 'summary': summary})


def validate_tail_diagnostics(log):
    creusot.require_no_fatal_diagnostics(log, ())
    warnings = re.findall(r'warning: calling external function `([^`]+)` with no contract[^\n]*\n(.*?)(?=\nwarning:|\nerror:|\n    Finished|\Z)', log, re.S)
    kani.require(len(warnings) == 3 and {name for name, _ in warnings} == {'slice_from_raw_parts', 'add', 'write_bytes'}
        and all('src/lib.rs:' in section and 'src/tail.rs:' not in section for _, section in warnings),
        'Unregistered contractless call outside the unproved erasure targets')


def staged_sources(output, suite='zero', moved=False):
    pieces = fragments()
    root = '#![feature(allocator_api)]\n#![allow(dead_code,unexpected_cfgs)]\n'
    root += '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little-endian required");\n'
    root += 'mod allocation;\nmod transient;\nmod entry {\n'
    root += 'use core::{alloc::Layout, ptr::{self,NonNull}};\nuse std::alloc::{AllocError,Allocator};\n'
    root += '\n'.join(pieces[key] for key in ('declaration', 'slice', 'allocator', 'resize'))
    root += '\nmod backend {\ninclude!(' + json.dumps(str(PROOFS / 'context.rs')) + ');\n'
    root += '\n'.join(pieces[key] for key in ('backend_allocate', 'backend_deallocate', 'backend_resize')) + '\n}\n'
    root += 'include!(' + json.dumps(str(PROOFS / 'callers.rs')) + ');\n'
    filename = 'moved.rs' if moved else 'negative.rs' if suite == 'zero-negative' else 'harnesses.rs'
    root += 'include!(' + json.dumps(str(PROOFS / filename)) + ');\n}\nfn main(){}\n'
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
    return {'scope': SCOPE if suite == 'same-run' else ZERO_SCOPE, 'commands': [argv], 'cwd': str(ROOT), 'environment': env, 'target': kani.PIN['target'],
        'execution_profile': {'harness_seconds': 90, 'unwind': 80 if suite == 'same-run' else 20,
                              'jobs': 1, 'default_safety_checks': True, 'unwinding_assertions': True}}


def manifest(suite):
    kani.require(suite in SUITES, 'Unknown Nyxus entry semantic population')
    declarations = {}
    for action, (name, callers, context) in SUITES.items():
        selectors = ['nyxus-allocator-entry/callers.rs::' + n for n in callers]
        selectors += ['nyxus-allocator-entry/context.rs::' + n for n in context]
        selectors += ['nyxus-allocator-entry/' + ('negative.rs' if action == 'zero-negative' else 'harnesses.rs') + '::' + name]
        declarations['nyxus-allocator-entry-' + action] = {'entry::' + name: selectors}
    return {'files': pin()['files'], 'suites': declarations}


def validate_stage(output, metadata, suite):
    expected = declaration(suite, output)
    keys = {'scope', 'commands', 'cwd', 'environment', 'target', 'execution_profile'}
    kani.require(set(metadata) & (keys | {'command'}) == keys
                 and all(metadata[key] == value for key, value in expected.items()), 'Canonical Nyxus entry declaration changed')
    files = staged_sources(output, suite)
    kani.require(metadata['staged'] == {name: hashlib.sha256(data).hexdigest() for name, data in files.items()}
        and all(run_receipt.regular(output / name) and (output / name).read_bytes() == data for name, data in files.items()),
        'Canonical complete Nyxus entry stage changed')
    validate_physical_inputs(output, files, suite)


def run(suite):
    original = run_receipt.checkout(ROOT)
    before = snapshot()
    tool = kani.kani_install.capture(kani.TEMP)
    kani.require(original == run_receipt.checkout(ROOT), 'Entry source identity changed during tool authentication')
    output = kani.TEMP / ('nyxus-allocator-entry-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                           + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    (output / 'temp').mkdir()
    files = staged_sources(output, suite)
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
    if suite == 'zero-negative': kani.NEGATIVE_CONTROLS[key] = NEGATIVE
    summary = kani.validate_run(output, key, process.returncode, manifest=authored)
    result = {'suite': suite, 'actual_exit': process.returncode, 'summary': summary,
              'authored_obligations': len(required[name])}
    unchanged()
    return seal(output, result)


def seal(output, result, external=None):
    (output / 'accepted.json').write_text(json.dumps(result, indent=2) + '\n')
    digest = checkpoint_seal.capture(output, kind='nyxus-allocator-entry-batch12', qualification=result, external=external)
    record = {**result, 'output': str(output), 'seal_sha256': digest}
    print(json.dumps(record), flush=True)
    return record


def native_compiler():
    compiler = native_witness.compiler_identity()
    tree = kani.kani_install.rust_inventory(Path(compiler['path']).parent.parent, kani.PIN['target'])
    return {**compiler, 'native_sysroot_sha256': kani.kani_install.digest(tree), 'native_sysroot_entries': len(tree)}


def auxiliary_declaration(action, output):
    env = {'PATH': BASE_PATH, 'LC_ALL': 'C', 'LANG': 'C', 'TZ': 'UTC',
           'RUSTUP_AUTO_INSTALL': '0', 'PYTHONDONTWRITEBYTECODE': '1'}
    scope, cwd = ZERO_SCOPE, ROOT
    if action == 'source-control':
        commands = [[str(Path('/run/current-system/sw/bin/python3').resolve()), str(Path(__file__)), '--probe-source', str(output)]]
        profile = {'kind': 'source-correspondence-child'}
    else:
        compiler = native_witness.equality_bridge.production_compiler().resolve()
        env.update(PATH=str(compiler.parent) + ':' + BASE_PATH, RUSTC=str(compiler))
        if action == 'empty-move':
            commands = [[str(compiler), '--edition=2024', '--target', kani.PIN['target'],
                         str(output / 'main.rs'), '-o', str(output / 'witness')]]
            profile = {'kind': 'consuming-empty-owner-compiler-control'}
        else:
            kani.require(action == 'native', 'Unknown auxiliary profile')
            scope, cwd = NATIVE_SCOPE, output / 'project'
            env.update(CARGO_HOME=str(kani.TEMP / 'product-cargo-home'), CARGO_TARGET_DIR=str(output / 'target'),
                TMPDIR=str(output / 'temp'), CARGO_NET_OFFLINE='true', CARGO_BUILD_TARGET=kani.PIN['target'],
                CARGO_UNSTABLE_CHECKSUM_FRESHNESS='true', CARGO_BUILD_FINGERPRINT='content',
                RUSTUP_HOME=str(compiler.parents[3]), RUSTDOC=str(compiler.parent / 'rustdoc'), RUSTFLAGS='-Cpanic=unwind')
            cargo, manifest = compiler.parent / 'cargo', cwd / 'Cargo.toml'
            commands = [[str(cargo), 'metadata', '--manifest-path', str(manifest), '--locked', '--offline', '--format-version', '1'],
                [str(cargo), 'build', '--manifest-path', str(manifest), '--locked', '--offline',
                 '--target', kani.PIN['target'], '--bin', 'nyxus-allocator-entry-witness'],
                [str(output / 'target' / kani.PIN['target'] / 'debug/nyxus-allocator-entry-witness')]]
            profile = {'kind': 'finite-actual-SDK-native', 'panic': 'unwind', 'process_seconds': [120, 180, 30],
                'cargo_configuration': 'absent in CARGO_HOME and cwd ancestors'}
    return {'scope': scope, 'commands': commands, 'cwd': str(cwd), 'environment': env,
            'target': kani.PIN['target'], 'execution_profile': profile}


def component_declaration(action, output):
    if action == 'cohort':
        return {'scope': 'separate qualified zero-size entry, generic selected tail state/metadata, controls and finite native SDK; '
                    'whole nonempty dispatch/backend ownership remains open',
            'commands': [], 'cwd': str(ROOT), 'environment': {}, 'target': kani.PIN['target'],
            'execution_profile': {'kind': 'artifact-aggregation', 'components': list(ACTIONS)}}
    if action in SUITES: return declaration(action, output)
    if action == 'tail' or action in TAIL_CONTROLS: return tail_declaration(output, None if action == 'tail' else action)
    return auxiliary_declaration(action, output)


def component_sources(action, output):
    if action == 'cohort':
        mapping = json.loads((output / 'cohort-map.json').read_text())
        entries = []
        for item in mapping['results']:
            directory = Path(item['output'])
            metadata = json.loads((directory / 'inputs.json').read_text())
            record = checkpoint_seal.verify(directory, item['seal_sha256'], factory=mapping['factory'],
                sdk=mapping['sdk'], tools=metadata['binaries'])
            entries.append({**record['qualification'], 'output': str(directory), 'seal_sha256': item['seal_sha256']})
        expected = {'factory': mapping['factory'], 'sdk': mapping['sdk'], 'factory_status': '', 'sdk_status': '', 'results': entries}
        return {'cohort-map.json': (json.dumps(expected, indent=2) + '\n').encode()}
    if action in SUITES: return staged_sources(output, action)
    if action == 'tail' or action in TAIL_CONTROLS: return tail_sources(output, None if action == 'tail' else action)
    if action == 'native':
        return {'project/' + name: data for name, data in stable_authority.native_sources(PROOFS / 'native').items()}
    if action == 'empty-move': return staged_sources(output, moved=True)
    kani.require(action == 'source-control', 'Unknown component stage')
    files = staged_sources(output)
    old, new = b'.write_bytes(0, new.size() - old.size())', b'.write_bytes(0, new.size())'
    kani.require(files['main.rs'].count(old) == 1, 'Source control anchor changed')
    files['main.rs'] = files['main.rs'].replace(old, new)
    return files


def validate_component(output, metadata, action):
    profile = component_declaration(action, output)
    keys = {'scope', 'commands', 'cwd', 'environment', 'target', 'execution_profile'}
    kani.require(set(metadata) & (keys | {'command'}) == keys and all(metadata[key] == value for key, value in profile.items()),
                 'Canonical allocator component profile differs')
    files = component_sources(action, output)
    kani.require(metadata['staged'] == {name: hashlib.sha256(data).hexdigest() for name, data in files.items()}
        and all(run_receipt.regular(output / name) and (output / name).read_bytes() == data for name, data in files.items()),
        'Canonical complete allocator component stage differs')
    validate_physical_inputs(output, files, action)


def validate_physical_inputs(output, files, action):
    """Cargo discovers some inputs without their appearing in an include graph."""
    if action == 'cohort': return
    if action == 'native' or action == 'tail' or action in TAIL_CONTROLS:
        kani.require(not any(path.exists() or path.is_symlink() for path in cargo_configuration_paths(output, action)),
                     'Unlisted Cargo configuration input')
    if action == 'native':
        base = output / 'project'
        actual = {path.relative_to(output).as_posix() for path in base.rglob('*') if path.is_file()}
        kani.require(not base.is_symlink() and not any(path.is_symlink() for path in base.rglob('*'))
            and actual == set(files), 'Unlisted native project input')
    elif action == 'tail' or action in TAIL_CONTROLS:
        base = output / 'src'
        actual = {path.relative_to(output).as_posix() for path in base.rglob('*') if path.is_file()}
        expected = {name for name in files if name.startswith('src/')}
        kani.require(not base.is_symlink() and not any(path.is_symlink() for path in base.rglob('*'))
            and actual == expected and not any((output / name).exists() or (output / name).is_symlink()
                for name in ('.cargo', 'build.rs', 'tests', 'examples', 'benches')),
            'Unlisted tail Cargo/source input')
    else:
        actual = {path.name for path in output.glob('*.rs')}
        kani.require(actual == {name for name in files if name.endswith('.rs')}, 'Unlisted standalone Rust input')


def cargo_configuration_paths(output, action):
    """Cargo reads cwd ancestors even when the manifest is in a child project."""
    native = action == 'native'
    cwd = output / 'project' if native else output
    home = kani.TEMP / 'product-cargo-home' if native else creusot.INSTALL / 'cargo-home'
    paths = {home / name for name in ('config', 'config.toml')}
    paths.update(root / '.cargo' / name for root in (cwd, *cwd.parents) for name in ('config', 'config.toml'))
    return sorted(paths)


def auxiliary(action):
    original = run_receipt.checkout(ROOT)
    before = snapshot(native=action == 'native')
    binaries = {} if action == 'source-control' else {'compiler': native_compiler()}
    output = kani.TEMP / ('nyxus-allocator-entry-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                          + '-' + action + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    files, profile = component_sources(action, output), component_declaration(action, output)
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    if action == 'native':
        supplied, external = native_sdk.native_environment(output, Path(binaries['compiler']['path']))
        for name in ('RUSTC', 'RUSTDOC', 'RUSTUP_HOME', 'CARGO_HOME', 'CARGO_TARGET_DIR', 'TMPDIR',
                     'CARGO_UNSTABLE_CHECKSUM_FRESHNESS', 'CARGO_BUILD_FINGERPRINT', 'RUSTFLAGS'):
            kani.require(supplied[name] == profile['environment'][name], 'Supplied SDK environment drift')
        binaries['environment_sources'] = external
    elif action == 'source-control':
        binaries = {'python': {'path': profile['commands'][0][0], 'sha256': kani.sha(Path(profile['commands'][0][0]))}}
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before,
        'staged': {name: kani.sha(output / name) for name in files}, 'binaries': binaries, 'suite': action, **profile})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot(native=action == 'native'), 'Auxiliary source closure changed')
        validate_component(output, json.loads(receipt.original), action)
        if action != 'source-control': kani.require(binaries['compiler'] == native_compiler(), 'Native compiler/sysroot drift')
    unchanged()
    if action == 'native':
        codes = []
        for index, (argv, seconds) in enumerate(zip(profile['commands'], [120, 180, 30])):
            prefix = ['metadata', 'compile', 'run'][index]
            with (output / (prefix + '.stdout')).open('w') as stdout, (output / (prefix + '.stderr')).open('w') as stderr:
                process = subprocess.run(argv, cwd=profile['cwd'], env=profile['environment'], stdout=stdout, stderr=stderr, timeout=seconds)
            codes.append(process.returncode)
            (output / 'execution.json').write_text(json.dumps({'actual_exits': codes}) + '\n')
            unchanged()
            kani.require(process.returncode == 0, 'Actual SDK native phase failed: ' + prefix)
            if index == 0:
                graph = json.loads((output / 'metadata.stdout').read_text())
                deps = native_sdk.dependency_snapshot(graph, output / 'project')
                (output / 'dependencies.json').write_text(json.dumps(deps, indent=2) + '\n')
            elif index == 1:
                creusot.require_no_fatal_diagnostics((output / 'compile.stderr').read_text(), ())
                artifact = output / 'target' / kani.PIN['target'] / 'debug/nyxus-allocator-entry-witness'
                artifact_sha = native_witness.executable_hash(artifact)
        kani.require((output / 'run.stdout').read_text() == 'NYXUS_ALLOCATOR_ENTRY_ACTUAL_NATIVE_OK\n'
            and not (output / 'run.stderr').read_text(), 'Wrong actual SDK native witness')
        kani.require(deps == native_sdk.dependency_snapshot(graph, output / 'project'), 'Native dependency drift')
        native_witness.executable_hash(artifact, artifact_sha)
        return seal(output, {'suite': action, 'actual_exits': codes, 'artifact_sha256': artifact_sha})
    with (output / 'run.log').open('w') as log:
        process = subprocess.run(profile['commands'][0], cwd=profile['cwd'], env=profile['environment'], stdout=log, stderr=subprocess.STDOUT)
    (output / 'execution.json').write_text(json.dumps({'actual_exit': process.returncode}) + '\n')
    unchanged()
    text = (output / 'run.log').read_text()
    if action == 'source-control':
        kani.require(process.returncode == 1 and text == 'Nyxus entry refused: Source body correspondence changed\n', 'Wrong source refusal')
    else:
        kani.require(process.returncode == 1 and text.count('error[') == 1
            and 'error[E0382]: use of moved value: `owner`' in text
            and str(PROOFS / 'moved.rs') + ':5:17' in text, 'Wrong consuming empty-owner rejection')
    return seal(output, {'suite': action, 'actual_exit': process.returncode})


def cohort(results):
    original = run_receipt.checkout(ROOT)
    output = kani.TEMP / ('nyxus-allocator-entry-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                          + '-cohort-' + uuid.uuid4().hex[:8])
    output.mkdir()
    tools, external = {}, {}
    for result in results:
        directory = Path(result['output'])
        metadata = json.loads((directory / 'inputs.json').read_text())
        kani.require(metadata['factory'] == original['factory'] and metadata['sdk'] == original['sdk'], 'Mixed cohort source identities')
        tools[result['suite']] = metadata['binaries']
        external[str(directory / checkpoint_seal.NAME)] = result['seal_sha256']
    (output / 'cohort-map.json').write_text(json.dumps({**original, 'results': results}, indent=2) + '\n')
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': snapshot(native=True),
        'staged': {'cohort-map.json': kani.sha(output / 'cohort-map.json')}, 'binaries': tools,
        **component_declaration('cohort', output)})
    receipt.verify()
    validate_component(output, json.loads(receipt.original), 'cohort')
    return seal(output, {'suite': 'cohort', 'components': len(results), 'actual_driver_exit': 0,
                        'whole_nonempty_dispatch': 'OPEN'}, external)


def reinventory(output):
    """Reprint original Coma inputs into a fresh ignored audit directory."""
    saved = json.loads((output / 'goal-inventory.json').read_text())
    root = output / 'verif/nyxus_allocator_tail_rlib'
    loads = [creusot.TOOL / 'share/why3find/packages/creusot']
    files = (creusot.TOOL / 'bin/why3', creusot.TOOL / 'creusot_why3.conf')
    before = creusot_report.input_hashes((root, *loads), files)
    kani.require(before == saved['inputs'], 'Original tail translation/import inputs changed')
    audit_output = kani.TEMP / ('nyxus-tail-audit-' + uuid.uuid4().hex)
    audit_output.mkdir()
    goals, originals = {}, {}
    for source in sorted(root.rglob('*.coma')):
        checked = source.is_relative_to(root / 'tail')
        relative = source.relative_to(root)
        printed = audit_output / relative.with_suffix('.why')
        printed.parent.mkdir(parents=True, exist_ok=True)
        argv = [str(files[0]), 'prove', '--print-theory', '--config=' + str(files[1]),
                '--warn-off=unused_variable,axiom_abstract,clone_not_abstract']
        for path in loads: argv += ['-L', str(path)]
        argv += [str(source)]
        with printed.open('w') as stdout, printed.with_suffix('.log').open('w') as stderr:
            result = subprocess.run(argv, cwd=output, env=tail_declaration(output)['environment'], stdout=stdout, stderr=stderr)
        kani.require(result.returncode == 0, 'Independent original goal re-enumeration failed')
        names = creusot_report.theory_goals(printed.read_text())
        if checked and names:
            key = (source.relative_to(root / 'tail').with_suffix('') / 'proof.json').as_posix()
            goals[key] = sorted(names)
        elif not checked: originals[relative.as_posix()] = sorted(names)
    kani.require(goals == saved['goals'] and originals == saved['originals']
        and set(goals) == set(TAIL_EXPECTED)
        and originals == {name: sorted(values) for name, values in TAIL_ORIGINAL.items()}, 'Independent complete goal inventory differs')
    kani.require(before == creusot_report.input_hashes((root, *loads), files), 'Goal imports changed during re-enumeration')
    return saved['goals']


def audit(output, digest, *, factory, sdk):
    output = Path(output)
    metadata = json.loads((output / 'inputs.json').read_text())
    record = checkpoint_seal.verify(output, digest, factory=factory, sdk=sdk, tools=metadata['binaries'])
    action = record['qualification']['suite']
    kani.require(json.loads((output / 'accepted.json').read_text()) == record['qualification'], 'Original accepted qualification differs')
    kani.require(metadata['sources'] == snapshot(native=action in ('native', 'cohort')), 'Original source/import closure differs')
    validate_component(output, metadata, action)
    if action == 'cohort':
        mapping = json.loads((output / 'cohort-map.json').read_text())
        kani.require(mapping['factory'] == factory and mapping['sdk'] == sdk and len(mapping['results']) == len(ACTIONS)
            and {r['suite'] for r in mapping['results']} == set(ACTIONS), 'Incomplete original component population')
        kani.require(record['qualification'] == {'suite': 'cohort', 'components': len(ACTIONS),
            'actual_driver_exit': 0, 'whole_nonempty_dispatch': 'OPEN'}, 'Different aggregate qualification')
        return [audit(r['output'], r['seal_sha256'], factory=factory, sdk=sdk) for r in mapping['results']]
    if action in SUITES:
        kani.kani_install.verify(metadata['binaries'], kani.TEMP)
        code = json.loads((output / 'execution.json').read_text())['actual_exit']
        name, key = 'entry::' + SUITES[action][0], 'nyxus-allocator-entry-' + action
        kani.EXPECTED_HARNESSES[key] = {name}
        if action == 'zero-negative': kani.NEGATIVE_CONTROLS[key] = NEGATIVE
        authored = manifest(action)
        summary = kani.validate_run(output, key, code, manifest=authored)
        clauses = kani_obligations.required(key, {name}, manifest=authored)
        kani.require(record['qualification'] == {'suite': action, 'actual_exit': code, 'summary': summary,
            'authored_obligations': len(clauses[name])}, 'Different original Kani qualification')
    elif action == 'tail' or action in TAIL_CONTROLS:
        creusot.validate_source()
        kani.require(metadata['binaries'] == creusot.validate_binaries(), 'Different original Creusot tools')
        exits = json.loads((output / 'execution.json').read_text())
        if action.startswith('tail-erasure-'):
            creusot.require_erasure_rejection((output / 'translate.log').read_text(), exits['translation_exit'], 'tail::resize_result_proof')
            expected = {'suite': action, 'actual_exit': exits['translation_exit'], 'strict_erasure_rejection': True}
        else:
            inventory = reinventory(output)
            validate_tail_diagnostics((output / 'translate.log').read_text())
            root = output / 'verif/nyxus_allocator_tail_rlib/tail'
            kani.require(exits['translation_exit'] == 0 and exits['proof_exit'] == record['qualification']['actual_exit'], 'Different original tail exits')
            if action == 'tail':
                kani.require(exits['proof_exit'] == 0, 'Original positive tail did not succeed')
                creusot.require_no_fatal_diagnostics((output / 'prove.log').read_text(), ())
                summary = creusot_report.validate_directory(root, inventory, expected=TAIL_EXPECTED)
            else:
                creusot.require_logical_rejection((output / 'prove.log').read_text(), exits['proof_exit'], 'vc_new_tail_witness')
                summary = creusot_report.validate_negative_directory(root, inventory, TAIL_EXPECTED, 'new_tail_witness/proof.json')
            expected = {'suite': action, 'translation_exit': 0, 'actual_exit': exits['proof_exit'], 'summary': summary}
        kani.require(record['qualification'] == expected, 'Different original tail qualification')
    elif action == 'native':
        kani.require(metadata['binaries']['compiler'] == native_compiler(), 'Different native compiler/sysroot')
        kani.require(all(kani.sha(Path(path)) == sha for path, sha in metadata['binaries']['environment_sources'].items()), 'Different SDK environment source')
        kani.require(json.loads((output / 'execution.json').read_text()) == {'actual_exits': [0, 0, 0]}
            and (output / 'run.stdout').read_text() == 'NYXUS_ALLOCATOR_ENTRY_ACTUAL_NATIVE_OK\n'
            and not (output / 'run.stderr').read_text(), 'Different actual SDK native outcomes')
        graph = json.loads((output / 'metadata.stdout').read_text())
        kani.require(json.loads((output / 'dependencies.json').read_text()) == native_sdk.dependency_snapshot(graph, output / 'project'), 'Different native dependencies')
        artifact = output / 'target' / kani.PIN['target'] / 'debug/nyxus-allocator-entry-witness'
        native_witness.executable_hash(artifact, record['qualification']['artifact_sha256'])
        creusot.require_no_fatal_diagnostics((output / 'compile.stderr').read_text(), ())
        kani.require(record['qualification'] == {'suite': action, 'actual_exits': [0, 0, 0],
            'artifact_sha256': kani.sha(artifact)}, 'Different original native qualification')
    else:
        text = (output / 'run.log').read_text()
        code = json.loads((output / 'execution.json').read_text())['actual_exit']
        kani.require(code == record['qualification']['actual_exit'] == 1, 'Different compiler/source control exit')
        if action == 'source-control':
            python = metadata['binaries']['python']
            kani.require(python == {'path': metadata['commands'][0][0], 'sha256': kani.sha(Path(metadata['commands'][0][0]))}, 'Different source-control interpreter')
            kani.require(text == 'Nyxus entry refused: Source body correspondence changed\n', 'Different source control')
        else:
            kani.require(action == 'empty-move' and metadata['binaries']['compiler'] == native_compiler()
                and text.count('error[') == 1 and 'error[E0382]: use of moved value: `owner`' in text
                and str(PROOFS / 'moved.rs') + ':5:17' in text, 'Different owner move control')
        kani.require(record['qualification'] == {'suite': action, 'actual_exit': 1}, 'Different auxiliary qualification')
    return {'suite': action, 'reconsumed': True, 'source': factory, 'seal_sha256': digest}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*ACTIONS, 'same-run', 'all'), nargs='?', default='all')
    parser.add_argument('--probe-source', type=Path, help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.probe_source:
        kani.require(all((args.probe_source / name).read_bytes() == data
            for name, data in staged_sources(args.probe_source).items()), 'Source body correspondence changed')
        raise RuntimeError('Changed source was accepted')
    with (kani.TEMP / '.nyxus-allocator-entry.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        results = []
        for suite in ACTIONS if args.suite == 'all' else (args.suite,):
            results.append(tail(None if suite == 'tail' else suite) if suite == 'tail' or suite in TAIL_CONTROLS
                else run(suite) if suite in SUITES else auxiliary(suite))
        group = cohort(results) if args.suite == 'all' else None
        print(json.dumps({'actual_driver_exit': 0, 'cohort': group}), flush=True)


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError, subprocess.SubprocessError, BlockingIOError) as error:
        print('Nyxus entry refused:', error, file=sys.stderr)
        sys.exit(1)
