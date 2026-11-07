#!/usr/bin/env python3
"""Probe a source-exact, permission-carrying Nyxus history component."""
import native_sdk
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import math
import os
import re
import signal
import subprocess
import sys
import time
import tomllib
import uuid

import creusot
import creusot_report
import checkpoint_seal
import kani
import kani_obligations
import native_witness
import provider_resource
import run_receipt
import trusted_items

ROOT = creusot.ROOT
PROOFS = ROOT / 'verification/proofs/nyxus-histories'
PRODUCT = kani.PLATFORM / 'transient.rs'
PIN = Path(__file__).with_suffix('.toml')
EXPECTED = {name + '/proof.json': 'vc_' + name for name in
    ('issue_counter_checked', 'return_counter_checked', 'owning_ledger', 'owning_witness')}
EXPECTED.update({'lists/' + name + '/proof.json': 'vc_' + name for name in
    ('owning_prepend', 'populated_witness', 'empty_witness')})
EXPECTED['lists/impl_AllocatorHeap/link_page_checked/proof.json'] = 'vc_link_page_checked'
ORIGINAL = {}
SCOPE = ('native64 little-endian conditional Perm-based component for isolated live_spans increment/decrement statements, '
    'generic noncopy supplied byte-capability map and issued-identity metadata ledger; '
    'caller count==metadata.len premise, no authoritative all-outstanding-ticket invariant; checked owning two-cell caller; '
    'one actual page-bin prepend with supplied distinct new/header permissions and opaque tail; '
    'NOT complete acquire/release, free forest, populated bins, PageSource/origin, '
    'whole page ownership/final-return or Rust alias/provenance theorem; original raw-target '
    'frontend rejection stays OPEN, uncalled no-contract bodies suppressed for erasure comparison only')
BASE_PATH = '/run/current-system/sw/bin:/usr/bin:/bin'
KANI_SCOPE = ('native64 isolated actual counter statements and actual PageHeader, all valid u16 increments '
    'then decrement, arbitrary bitmap/summaries/band and null links framed; actual stack header origin; '
    'default Kani bounds/safety/unwind checks, not Rust alias validity, physical page/forest or history theorem')
NATIVE_SCOPE = ('finite actual complete SDK transient AllocatorHeap<2,1> and AllocatorHeap<3,2> (Heap/HintedHeap), two byte patterns and '
    'all three hinted priorities; 16 histories of page-list middle/tail unlink/rebin/final return and '
    'full/partial/reused slab slots, exact observed live/free/reserved and slab live/free/bump partitions '
    'and exactly-once active memberships; real noncopy Global page provider, only requested prefixes '
    'initialized/read, no initialization-state oracle; native/compiler/std/allocator/OS TCB, no universal proof')
KANI_SUITES = {'counter': 'counter_native', 'counter-negative': 'counter_negative'}
NEGATIVE = 'NEGATIVE_CONTROL_NYXUS_HISTORY_COUNTER'
SEMANTICS = {
    'count-negative': ('ledger.rs', '    proof_assert!((**header_token).val().live_spans == 2u16);',
        '    proof_assert!((**header_token).val().live_spans == 3u16);', 'owning_ledger'),
    'issued-negative': ('ledger.rs', '    proof_assert!((**header_token).val().live_spans == 1u16 && pool.issued.contains(3usize));',
        '    proof_assert!(pool.issued.is_empty());', 'owning_ledger'),
    'reuse-negative': ('ledger.rs', '    proof_assert!((**header_token).val().live_spans == 2u16 && pool.issued.contains(2usize) && pool.issued.contains(3usize));',
        '    proof_assert!(pool.free.contains(2usize));', 'owning_ledger'),
    'image-negative': ('ledger.rs', '    proof_assert!(image[0]@ == Some(0x51u8));',
        '    proof_assert!(image[0]@ == Some(0xffu8));', 'owning_witness'),
    'prepend-negative': ('lists.rs', '    proof_assert!(metadata(*initial_page, (**page_token).val()));',
        '    proof_assert!(!populated || (**page_token).val().next.is_null_logic());', 'lists/owning_prepend'),
    'tail-negative': ('lists.rs', '    proof_assert!((**head_token).val().next == tail);',
        '    proof_assert!(!populated || (**head_token).val().next != tail);', 'lists/owning_prepend'),
}
ERASURES = {
    'erasure-issue': ('ledger.rs', ').live_spans += 1;', ').live_spans += 2;', 'ledger::issue_counter_checked'),
    'erasure-return': ('ledger.rs', ').live_spans -= 1;', ').live_spans -= 2;', 'ledger::return_counter_checked'),
    'erasure-prepend': ('lists.rs', ').next = self.pages[band][order];', ').next = core::ptr::null_mut();',
        'ledger::lists::<impl AllocatorHeap<2, 1>>::link_page_checked'),
}
FRONTIERS = ('raw-source-open', 'raw-place-open')
PROOF_ACTIONS = ('kernel', *SEMANTICS, *ERASURES, 'ticket-move', *FRONTIERS)
ACTIONS = (*KANI_SUITES, *PROOF_ACTIONS, 'source-control', 'native')
NATIVE64 = '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little-endian required");\n'


def pinned(): return tomllib.loads(PIN.read_text())


def inputs(native=False):
    paths = [PRODUCT, PRODUCT.with_name('allocation.rs'), *sorted(p for p in PROOFS.rglob('*') if p.is_file()),
        *sorted(p for p in (ROOT / 'verification/tools').rglob('*') if p.is_file()
                and p.suffix in ('.py', '.toml', '.patch', '.nix'))]
    if native: paths += [ROOT / 'tools/env.sh', ROOT / 'cdk-rsx/ver1/tools/env.sh']
    return paths


def snapshot(native=False): return {str(p.relative_to(ROOT)): kani.sha(p) for p in inputs(native)}


def same_json(actual, expected):
    """Canonical declarations keep JSON booleans distinct from numeric flags."""
    try:
        return json.dumps(actual, sort_keys=True, allow_nan=False) == json.dumps(expected, sort_keys=True, allow_nan=False)
    except (TypeError, ValueError):
        return False


def constant(raw, signature):
    kani.require(raw.count(signature) == 1, 'Ambiguous history constant')
    start = raw.index(signature)
    item = raw[start:raw.index(';', start) + 1]
    kani.require('\n' not in item and '{' not in item and '}' not in item, 'History constant is no longer a scalar declaration')
    return item


def link_projection(raw):
    original = provider_resource.complete_item(raw, '    unsafe fn link_page(')
    old = '                (*self.pages[band][order]).previous = page;'
    new = '                let existing_head = self.pages[band][order];\n                (*existing_head).previous = page;'
    kani.require(original.count(old) == 1 and 'existing_head' not in original, 'Page-link projection anchor changed')
    projected = original.replace(old, new)
    kani.require(projected.count(new) == 1 and projected.replace(new, old) == original,
        'Page-link projection is not exactly reversible')
    return projected


def heap_projection(raw):
    original = provider_resource.complete_item(raw, 'pub struct AllocatorHeap<')
    old, new = '    partial:', '    partial_heads:'
    kani.require(original.count(old) == 1 and 'partial_heads' not in original, 'Heap field projection changed')
    projected = original.replace(old, new)
    kani.require(projected.replace(new, old) == original, 'Heap field projection is not reversible')
    return projected


def checked_texts(action='kernel'):
    texts = {name: (PROOFS / 'creusot' / name).read_text() for name in ('ledger.rs', 'lists.rs')}
    if action in SEMANTICS:
        name, anchor, statement, _ = SEMANTICS[action]
        kani.require(texts[name].count(anchor) == 1, 'Semantic control anchor changed')
        texts[name] = texts[name].replace(anchor, anchor + '\n' + statement)
    elif action in ERASURES:
        name, old, new, _ = ERASURES[action]
        kani.require(texts[name].count(old) == 1, 'Erasure control anchor changed')
        texts[name] = texts[name].replace(old, new)
    elif action == 'ticket-move':
        anchor = '    let second_ticket = unsafe { issue_counter_checked('
        kani.require(texts['ledger.rs'].count(anchor) == 1, 'Ticket move anchor changed')
        texts['ledger.rs'] = texts['ledger.rs'].replace(anchor,
            '    let moved_once = first_ticket;\n    let moved_twice = first_ticket;\n    let first_ticket = moved_twice;\n' + anchor)
    elif action == 'raw-place-open':
        old = '                let existing_head = self.pages[band][order];\n'
        kani.require(texts['lists.rs'].count(old) == 1, 'Direct-place diagnostic anchor changed')
        texts['lists.rs'] = texts['lists.rs'].replace(old, '').replace(
            'Perm::as_mut(existing_head,', 'Perm::as_mut(self.pages[band][order],')
    else: kani.require(action in ('kernel', 'raw-source-open'), 'Unknown history proof mode')
    return texts


def sources(action='kernel'):
    raw = PRODUCT.read_text()
    kani.require(kani.sha(PRODUCT) == pinned()['product_sha256'], 'History source changed')
    header = '#[repr(C)]\n' + provider_resource.complete_item(raw, 'struct PageHeader {')
    constants = '\n'.join(constant(raw, signature) for signature in
        ('pub const PAGE:', 'const MIN_BLOCK:', 'const CELLS:', 'const TREE_BITS:', 'const TREE_WORDS:',
         'const CLASSES:', 'const ORDERS:', 'const SLAB_RESERVED:'))
    bodies = {}
    for name, statement in (('issue_counter', '(*page).live_spans += 1;'), ('return_counter', '(*page).live_spans -= 1;')):
        kani.require(raw.count(statement) == 1, 'Counter statement changed or ambiguous')
        annotation = '' if action == 'raw-source-open' else '#[creusot_std::prelude::trusted]\n'
        bodies[name] = (annotation + 'unsafe fn ' + name
            + '(page: *mut PageHeader) { unsafe { ' + statement + ' } }\n')
    link = provider_resource.complete_item(raw, '    unsafe fn link_page(') if action == 'raw-place-open' else link_projection(raw)
    root = ('#![allow(dead_code,unused_imports)]\n' + NATIVE64 + 'use core::ptr;\n' + constants + '\n' + header + '\n'
        + '#[repr(C, align(16))]\n' + provider_resource.complete_item(raw, 'struct Slab {') + '\n'
        + heap_projection(raw) + '\n'
        + constant(raw, 'pub type Heap =') + '\n' + ''.join(bodies.values())
        + 'impl Heap {\n' + annotation + link + '\n}\nmod ledger;\n')
    texts = checked_texts(action)
    proof = '\n'.join(texts.values())
    kani.require(not trusted_items.trusted_functions(proof) and all(word not in proof for word in
        ('Ghost::conjure', '#[trusted]', '#[ignore]', 'extern_spec!', 'kani::assume', 'requires(false)')),
        'Unregistered history assumption')
    ordinary = re.sub(r'#\[erasure\([^\n]+\)\]', '', proof)
    kani.require(not any(token.text in {*bodies, 'link_page'} for token in kani_obligations.tokens(ordinary)),
        'Checked history called an unproved original target')
    allowed = [] if action == 'raw-source-open' else ['issue_counter', 'return_counter', 'link_page']
    kani.require(trusted_items.trusted_functions(root) == allowed
        and all(word not in root for word in ('#[requires', '#[ensures')), 'Original erasure-only target contract changed')
    result = {'src/lib.rs': root.encode()}
    result.update({'src/' + name: text.encode() for name, text in texts.items()})
    result.update({name: (PROOFS / 'creusot' / name).read_bytes() for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')})
    return result


def declaration(output, action='kernel'):
    identity = creusot.TOOL.resolve().name
    env = {'PATH': str(creusot.TOOL / 'bin') + ':/run/current-system/sw/bin:/usr/bin:/bin',
        'LC_ALL': 'C', 'LANG': 'C', 'TZ': 'UTC', 'RUSTUP_AUTO_INSTALL': '0', 'PYTHONDONTWRITEBYTECODE': '1',
        'CARGO_NET_OFFLINE': 'true', 'CARGO_HOME': str(creusot.INSTALL / 'cargo-home'),
        'CARGO_TARGET_DIR': str(creusot.INSTALL / 'targets' / identity),
        'XDG_CACHE_HOME': str(creusot.INSTALL / 'cache' / identity), 'XDG_CONFIG_HOME': str(creusot.INSTALL / 'config')}
    commands = [[str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error', '-j', '1',
            'ledger', '--only=coma', '--', '--locked', '--offline'],
        [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove', '-j', '1',
            'ledger', '--', '--locked', '--offline']]
    short = action in ERASURES or action in FRONTIERS or action == 'ticket-move'
    if short: commands = commands[:1]
    scope = SCOPE
    if action == 'raw-source-open':
        scope = 'OPEN diagnostic: actual original raw counter body without contracts/body suppression; expected frontend raw-dereference rejection; no semantic export'
    elif action == 'raw-place-open':
        scope = 'OPEN diagnostic: direct original indexed assignment-place comparison; contractless uncalled raw bodies, supplied Perms, field-label-only projection; no semantic export'
    projection = ('DIRECT original indexed LHS; only partial->partial_heads field-label reverse checked'
        if action == 'raw-place-open' else 'one link_page raw LHS local and partial->partial_heads field label; exact reverses checked')
    return {'scope': scope, 'commands': commands, 'cwd': str(output), 'environment': env, 'target': kani.PIN['target'],
        'execution_profile': {'kind': 'history-permission-component', 'action': action, 'why3_seconds': 5.0, 'why3_depth': 6,
            'jobs': 1, 'strict_erasure': True, 'cargo_configuration': 'absent in CARGO_HOME and cwd ancestors',
            'raw_source_bridge': 'OPEN raw frontend and direct indexed-place erasure; no-contract targets uncalled/erasure-only',
            'source_projection': projection,
            'process_seconds': [180] if short else [180, 240], 'process_group': 'private session; kill group on deadline',
            'expected': EXPECTED, 'originals': ORIGINAL}}


def validate(output, metadata, action='kernel'):
    validate_component(output, metadata, action)


def execute(argv, cwd, environment, seconds, log_path):
    record = {'argv': list(argv), 'cwd': str(Path(cwd).resolve()), 'environment': dict(environment),
        'seconds_limit': seconds, 'timed_out': False}
    started = time.monotonic()
    with log_path.open('w') as log:
        process = subprocess.Popen(argv, cwd=cwd, env=environment, stdin=subprocess.DEVNULL,
            stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            process.wait(timeout=seconds)
        except subprocess.TimeoutExpired:
            record['timed_out'] = True
            try: os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError: pass
            process.wait()
    record.update(actual_exit=process.returncode, elapsed_seconds=time.monotonic() - started)
    return record


def validate_translation_control(output, action, code):
    log = (output / 'translate.log').read_text()
    if action in ERASURES:
        creusot.require_erasure_rejection(log, code, ERASURES[action][3])
    elif action == 'raw-source-open':
        designated_compiler_rejection(log, code, 'error: Dereference of a raw pointer is forbidden in creusot: '
            'use `creusot_std::ghost::perm::Perm<*const T>` instead')
        kani.require('(*page).live_spans += 1;' in log, 'Different original raw-source frontier diagnostic')
    elif action == 'raw-place-open':
        creusot.require_erasure_rejection(log, code, ERASURES['erasure-prepend'][3])
        kani.require('#[erasure] expression (read)' in log and 'target expression (Assign(Plain))' in log,
            'Different indexed-place frontier diagnostic')
    else:
        kani.require(action == 'ticket-move', 'Unknown translation control')
        text = checked_texts(action)['ledger.rs']
        line = next(n for n, row in enumerate(text.splitlines(), 1) if 'let moved_twice = first_ticket;' in row)
        designated_compiler_rejection(log, code, 'error[E0382]: use of moved value: `first_ticket`')
        kani.require('src/ledger.rs:' + str(line) + ':' in log, 'Different noncopy-ticket move diagnostic')


def designated_compiler_rejection(log, code, designated):
    log = creusot.diagnostic_text(log)
    errors = [line.strip() for line in log.splitlines() if re.match(r'\s*(?:error(?:\[[^]]+\])?:|Error:)', line)]
    kani.require(type(code) is int and code == 1 and len(errors) == 3 and errors[0] == designated
        and errors[1].startswith('error: could not compile `nyxus-histories` (lib) due to 1 previous error')
        and creusot.one_error_compiler_summary(errors[1]) and errors[2] == 'Error: Compilation failed',
        'Different complete designated compiler diagnostics')
    creusot.require_no_fatal_diagnostics(log, errors)


def probe(action='kernel'):
    original, before = run_receipt.checkout(ROOT), snapshot()
    creusot.validate_source()
    tools = creusot.validate_binaries()
    kani.require(original == run_receipt.checkout(ROOT), 'Original history identity changed during authentication')
    output = creusot.TEMP / ('nyxus-histories-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-' + action + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    files = sources(action)
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    profile = declaration(output, action)
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'suite': action,
        'staged': {name: kani.sha(output / name) for name in files}, 'binaries': tools, **profile})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot() and tools == creusot.validate_binaries(), 'History probe inputs changed')
        validate(output, json.loads(receipt.original), action)
    unchanged()
    print('Nyxus history', action, output, flush=True)
    translation = execute(profile['commands'][0], profile['cwd'], profile['environment'],
        profile['execution_profile']['process_seconds'][0], output / 'translate.log')
    (output / 'execution.json').write_text(json.dumps({'translation': translation}) + '\n')
    unchanged()
    if action in ERASURES or action in FRONTIERS or action == 'ticket-move':
        kani.require(not translation['timed_out'], 'Translation control timed out')
        validate_translation_control(output, action, translation['actual_exit'])
        result = {'suite': action, 'actual_exit': translation['actual_exit']}
        result.update(frontier='OPEN' if action in FRONTIERS else 'designated rejection')
        return seal(output, result)
    kani.require(translation['actual_exit'] == 0 and not translation['timed_out'], 'History strict translation failed')
    creusot.require_no_fatal_diagnostics((output / 'translate.log').read_text(), ())
    root = output / 'verif/nyxus_histories_rlib'
    inventory = creusot_report.goal_inventory(root / 'ledger', EXPECTED, creusot.TOOL / 'bin/why3',
        translation_root=root, original_source_goals=ORIGINAL,
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output, env=profile['environment'], output_dir=output / 'goal-inventory')
    (output / 'goal-inventory.json').write_text(json.dumps({'goals': {k: sorted(v) for k,v in inventory.goals.items()},
        'inputs': inventory.hashes, 'originals': {k: sorted(v) for k,v in inventory.original_source_goals.items()}}, indent=2) + '\n')
    proof = execute(profile['commands'][1], profile['cwd'], profile['environment'],
        profile['execution_profile']['process_seconds'][1], output / 'prove.log')
    (output / 'execution.json').write_text(json.dumps({'translation': translation, 'proof': proof}) + '\n')
    unchanged(); inventory.verify()
    kani.require(not proof['timed_out'], 'History proof process timed out')
    if action in SEMANTICS:
        expected = SEMANTICS[action][3]
        creusot.require_logical_rejection((output / 'prove.log').read_text(), proof['actual_exit'], 'vc_' + expected.rsplit('/',1)[-1])
        summary = creusot_report.validate_negative_directory(root / 'ledger', inventory, EXPECTED, expected + '/proof.json')
    else:
        kani.require(proof['actual_exit'] == 0, 'History component proof remained open')
        creusot.require_no_fatal_diagnostics((output / 'prove.log').read_text(), ())
        summary = creusot_report.validate_directory(root / 'ledger', inventory, expected=EXPECTED)
    return seal(output, {'suite': action, 'translation_exit': translation['actual_exit'],
        'actual_exit': proof['actual_exit'], 'summary': summary, 'raw_source_bridge': 'OPEN'})


def counter_sources():
    raw = PRODUCT.read_text()
    kani.require(kani.sha(PRODUCT) == pinned()['product_sha256'], 'Counter source changed')
    constants = '\n'.join(constant(raw, signature) for signature in
        ('pub const PAGE:', 'const MIN_BLOCK:', 'const CELLS:', 'const TREE_BITS:', 'const TREE_WORDS:'))
    header = '#[repr(C)]\n' + provider_resource.complete_item(raw, 'struct PageHeader {')
    targets = ''
    for name, statement in (('issue_counter', '(*page).live_spans += 1;'), ('return_counter', '(*page).live_spans -= 1;')):
        kani.require(raw.count(statement) == 1, 'Changed counter body')
        targets += 'unsafe fn ' + name + '(page:*mut PageHeader){unsafe{' + statement + '}}\n'
    root = ('#![allow(dead_code,unexpected_cfgs)]\n' + NATIVE64 + 'use core::ptr;\n' + constants + '\n' + header + '\n'
        + targets + 'mod witness { include!(' + json.dumps(str(PROOFS / 'kani.rs')) + '); }\nfn main(){}\n')
    return {'main.rs': root.encode()}


def counter_declaration(action, output):
    toolchain = kani.KANI / 'toolchain/bin'
    env = {'PATH': str(toolchain) + ':' + BASE_PATH, 'LC_ALL': 'C', 'LANG': 'C', 'TZ': 'UTC',
        'RUSTUP_AUTO_INSTALL': '0', 'PYTHONDONTWRITEBYTECODE': '1', 'CARGO_NET_OFFLINE': 'true',
        'KANI_HOME': str(kani.TEMP / kani.PIN['home_dir']), 'RUSTUP_HOME': str(kani.TEMP / 'rustup'),
        'RUSTUP_TOOLCHAIN': kani.PIN['rust_toolchain'], 'RUSTC': str(toolchain / 'rustc'), 'CARGO': str(toolchain / 'cargo'),
        'CARGO_HOME': str(kani.TEMP / 'nyxus-histories-cargo-home'), 'CARGO_INCREMENTAL': '0',
        'RUSTFLAGS': '--edition=2024 -A dead_code --check-cfg=cfg(test)', 'TMPDIR': str(output / 'temp')}
    command = [str(kani.LAUNCHER / 'kani'), str(output / 'main.rs'), '--target-dir', str(output / 'target'),
        '-Z', 'unstable-options', '--harness-timeout', '90s', '--export-json', str(output / 'result.json'),
        '--jobs', '1', '--output-format', 'terse', '--exact', '--harness', 'witness::' + KANI_SUITES[action]]
    return {'scope': KANI_SCOPE, 'commands': [command], 'cwd': str(ROOT), 'environment': env, 'target': kani.PIN['target'],
        'execution_profile': {'harness_seconds': 90, 'process_seconds': [90], 'unwind': 4, 'jobs': 1,
            'default_safety_checks': True, 'unwinding_assertions': True, 'process_group': 'private session; kill group on deadline'}}


def counter_manifest(action):
    name = KANI_SUITES[action]
    return {'files': pinned()['kani_files'], 'suites': {'nyxus-histories-' + action: {
        'witness::' + name: ['nyxus-histories/kani.rs::counter_pair', 'nyxus-histories/kani.rs::' + name]}}}


def native_sources():
    body = PRODUCT.read_bytes()
    kani.require(kani.sha(PRODUCT) == pinned()['product_sha256'], 'Native actual source changed')
    appended = b'\npub mod native_cases { include!("native_fixture.rs"); }\n'
    main = ('#![feature(allocator_ext)]\n#![allow(dead_code)]\n' + NATIVE64 + 'extern crate core;\n'
        'mod allocation;\nmod transient;\nfn main(){transient::native_cases::native_all();}\n')
    return {'main.rs': main.encode(), 'transient.rs': body + appended,
        'allocation.rs': PRODUCT.with_name('allocation.rs').read_bytes(), 'native_fixture.rs': (PROOFS / 'native.rs').read_bytes()}


def native_compiler():
    compiler = native_witness.compiler_identity()
    inventory = kani.kani_install.rust_inventory(Path(compiler['path']).parent.parent, kani.PIN['target'])
    return {**compiler, 'native_sysroot_sha256': kani.kani_install.digest(inventory), 'native_sysroot_entries': len(inventory)}


def native_declaration(output):
    compiler = native_witness.equality_bridge.production_compiler().resolve()
    env = {'PATH': str(compiler.parent) + ':' + BASE_PATH, 'LC_ALL': 'C', 'LANG': 'C', 'TZ': 'UTC',
        'RUSTUP_AUTO_INSTALL': '0', 'PYTHONDONTWRITEBYTECODE': '1', 'RUSTC': str(compiler),
        'RUSTDOC': str(compiler.parent / 'rustdoc'), 'RUSTUP_HOME': str(compiler.parents[3]),
        'CARGO_HOME': str(kani.TEMP / 'product-cargo-home'), 'CARGO_TARGET_DIR': str(output / 'target'),
        'CARGO_NET_OFFLINE': 'true', 'CARGO_UNSTABLE_CHECKSUM_FRESHNESS': 'true', 'CARGO_BUILD_FINGERPRINT': 'content',
        'RUSTFLAGS': '-Cpanic=unwind', 'TMPDIR': str(output / 'temp')}
    commands = [[str(compiler), '--edition=2024', '--target', kani.PIN['target'], '-Cpanic=unwind',
        str(output / 'main.rs'), '-o', str(output / 'witness')], [str(output / 'witness')]]
    return {'scope': NATIVE_SCOPE, 'commands': commands, 'cwd': str(output), 'environment': env, 'target': kani.PIN['target'],
        'execution_profile': {'kind': 'finite-native-source-complement', 'process_seconds': [180, 30],
            'histories': 16, 'process_group': 'private session; kill group on deadline'}}


def write_sources(output, files):
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)


def validate_simple(output, metadata, action):
    validate_component(output, metadata, action)


def counter_probe(action):
    original, before = run_receipt.checkout(ROOT), snapshot()
    tool = kani.kani_install.capture(kani.TEMP)
    kani.require(original == run_receipt.checkout(ROOT), 'Counter source identity changed during authentication')
    output = kani.TEMP / ('nyxus-histories-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-' + action + '-' + uuid.uuid4().hex[:8])
    output.mkdir(); (output / 'temp').mkdir()
    files, profile, manifest = counter_sources(), counter_declaration(action, output), counter_manifest(action)
    write_sources(output, files)
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'suite': action,
        'staged': {name: kani.sha(output / name) for name in files}, 'binaries': tool, 'authored_inventory': manifest, **profile})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot(), 'Counter sources/imports changed')
        validate_simple(output, json.loads(receipt.original), action)
    unchanged(); kani.environment()
    print('Nyxus counter', action, output, flush=True)
    result = execute(profile['commands'][0], profile['cwd'], profile['environment'], 90, output / 'run.log')
    (output / 'execution.json').write_text(json.dumps(result) + '\n')
    unchanged(); kani.kani_install.verify(tool, kani.TEMP)
    kani.require(not result['timed_out'], 'Counter process timed out')
    suite, harness = 'nyxus-histories-' + action, 'witness::' + KANI_SUITES[action]
    kani.EXPECTED_HARNESSES[suite] = {harness}
    if action == 'counter-negative': kani.NEGATIVE_CONTROLS[suite] = NEGATIVE
    summary = kani.validate_run(output, suite, result['actual_exit'], manifest=manifest)
    clauses = kani_obligations.required(suite, {harness}, manifest=manifest)
    return seal(output, {'suite': action, 'actual_exit': result['actual_exit'], 'summary': summary,
        'authored_obligations': len(clauses[harness])})


def native_probe():
    original, before = run_receipt.checkout(ROOT), snapshot(native=True)
    compiler = native_compiler()
    kani.require(original == run_receipt.checkout(ROOT), 'Native identity changed during compiler authentication')
    output = kani.TEMP / ('nyxus-histories-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-native-' + uuid.uuid4().hex[:8])
    output.mkdir()
    files, profile = native_sources(), native_declaration(output)
    write_sources(output, files)
    supplied, external = native_sdk.native_environment(output, Path(compiler['path']))
    for key in ('RUSTC', 'RUSTDOC', 'RUSTUP_HOME', 'CARGO_HOME', 'CARGO_TARGET_DIR', 'TMPDIR',
            'CARGO_UNSTABLE_CHECKSUM_FRESHNESS', 'CARGO_BUILD_FINGERPRINT', 'RUSTFLAGS'):
        kani.require(supplied[key] == profile['environment'][key], 'Supplied native environment differs')
    binaries = {'compiler': compiler, 'environment_sources': external}
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'suite': 'native',
        'staged': {name: kani.sha(output / name) for name in files}, 'binaries': binaries, **profile})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot(native=True) and compiler == native_compiler(), 'Native source/tool closure changed')
        validate_simple(output, json.loads(receipt.original), 'native')
    unchanged()
    print('Nyxus native', output, flush=True)
    results = []
    for index, (command, seconds) in enumerate(zip(profile['commands'], [180, 30])):
        result = execute(command, profile['cwd'], profile['environment'], seconds, output / ('compile.log' if index == 0 else 'run.log'))
        results.append(result)
        (output / 'execution.json').write_text(json.dumps(results, indent=2) + '\n')
        unchanged()
        kani.require(result['actual_exit'] == 0 and not result['timed_out'], 'Actual native phase failed')
        if index == 0: artifact = native_witness.executable_hash(output / 'witness')
    kani.require((output / 'run.log').read_text() == 'NYXUS_HISTORY_ACTUAL_NATIVE_OK\n', 'Wrong actual native witness')
    native_witness.executable_hash(output / 'witness', artifact)
    creusot.require_no_fatal_diagnostics((output / 'compile.log').read_text(), ())
    return seal(output, {'suite': 'native', 'actual_exits': [r['actual_exit'] for r in results],
        'artifact_sha256': artifact, 'histories': 16})


def component_declaration(action, output):
    if action in PROOF_ACTIONS: return declaration(output, action)
    if action in KANI_SUITES: return counter_declaration(action, output)
    if action == 'native': return native_declaration(output)
    if action == 'source-control':
        python = str(Path('/run/current-system/sw/bin/python3').resolve())
        return {'scope': 'independent child rejects an altered selected original counter body before compilation',
            'commands': [[python, str(Path(__file__)), '--probe-source', str(output)]], 'cwd': str(ROOT),
            'environment': {'PATH': BASE_PATH, 'LC_ALL': 'C', 'LANG': 'C', 'TZ': 'UTC',
                'PYTHONDONTWRITEBYTECODE': '1', 'RUSTUP_AUTO_INSTALL': '0'}, 'target': kani.PIN['target'],
            'execution_profile': {'kind': 'source-correspondence-child', 'process_seconds': [30],
                'process_group': 'private session; kill group on deadline'}}
    kani.require(action == 'cohort', 'Unknown component declaration')
    return {'scope': 'separate conditional supplied-permission/identity-metadata counter kernel, local prepend, native complements and controls; complete allocator history/raw semantic bridge OPEN',
        'commands': [], 'cwd': str(ROOT), 'environment': {}, 'target': kani.PIN['target'],
        'execution_profile': {'kind': 'artifact-aggregation', 'components': list(ACTIONS)}}


def component_sources(action, output):
    if action in PROOF_ACTIONS: return sources(action)
    if action in KANI_SUITES: return counter_sources()
    if action == 'native': return native_sources()
    if action == 'source-control':
        files = sources()
        old, new = b'(*page).live_spans += 1;', b'(*page).live_spans += 2;'
        kani.require(files['src/lib.rs'].count(old) == 1, 'Source control anchor changed')
        files['src/lib.rs'] = files['src/lib.rs'].replace(old, new)
        return files
    kani.require(action == 'cohort', 'Unknown component stage')
    mapping = json.loads((output / 'cohort-map.json').read_text())
    entries = []
    for item in mapping['results']:
        directory = Path(item['output'])
        metadata = json.loads((directory / 'inputs.json').read_text())
        record = checkpoint_seal.verify(directory, item['seal_sha256'], factory=mapping['factory'],
            sdk=mapping['sdk'], tools=metadata['binaries'])
        entries.append({**record['qualification'], 'output': str(directory), 'seal_sha256': item['seal_sha256']})
    value = {'factory': mapping['factory'], 'sdk': mapping['sdk'], 'factory_status': '', 'sdk_status': '', 'results': entries}
    return {'cohort-map.json': (json.dumps(value, indent=2) + '\n').encode()}


def cohort_binaries(results, *, factory, sdk):
    kani.require([item['suite'] for item in results] == list(ACTIONS), 'Noncanonical complete cohort actions')
    binaries = {}
    for item in results:
        directory = Path(item['output'])
        metadata = json.loads((directory / 'inputs.json').read_text())
        record = checkpoint_seal.verify(directory, item['seal_sha256'], factory=factory, sdk=sdk, tools=metadata['binaries'])
        kani.require(record['qualification']['suite'] == metadata['suite'] == item['suite'], 'Cohort child action differs')
        binaries[item['suite']] = metadata['binaries']
    return binaries


def validate_component(output, metadata, action):
    output = Path(output)
    kani.require(output.is_dir() and all(not parent.is_symlink() for parent in (output, *output.parents)),
        'Symlinked history component directory')
    profile = component_declaration(action, output)
    kani.require(metadata.get('suite') == action, 'Recorded component action differs')
    if action in KANI_SUITES:
        kani.require(same_json(metadata.get('authored_inventory'), counter_manifest(action)),
            'Recorded authored counter inventory differs')
    keys = set(profile)
    kani.require(set(metadata) & (keys | {'command'}) == keys and all(same_json(metadata[k], v) for k,v in profile.items()),
        'Canonical complete history component profile differs')
    files = component_sources(action, output)
    kani.require(metadata['staged'] == {k: hashlib.sha256(v).hexdigest() for k,v in files.items()}
        and all(run_receipt.regular(output / k) and (output / k).read_bytes() == v for k,v in files.items()),
        'Canonical complete history component stage differs')
    if action in PROOF_ACTIONS or action == 'source-control':
        kani.require((output / 'src').is_dir() and not (output / 'src').is_symlink(), 'Symlinked history source directory')
        actual = {p.relative_to(output).as_posix() for p in (output / 'src').rglob('*') if p.is_file()}
        kani.require(actual == {k for k in files if k.startswith('src/')}
            and not any(p.is_symlink() for p in (output / 'src').rglob('*'))
            and not any((output / name).exists() or (output / name).is_symlink()
                for name in ('.cargo', 'build.rs', 'tests', 'examples', 'benches')), 'Unlisted history source input')
        # Source controls invoke Python, not Cargo; retain the same project/config boundary.
        home = creusot.INSTALL / 'cargo-home'
        candidates = [home / name for name in ('config', 'config.toml')]
        candidates += [base / '.cargo' / name for base in (output, *output.parents) for name in ('config', 'config.toml')]
        candidates += [base / name for base in (output, *output.parents) for name in ('rust-toolchain', 'rust-toolchain.toml')]
        kani.require(not any(p.exists() or p.is_symlink() for p in candidates), 'Unlisted effective Cargo configuration')
    elif action != 'cohort':
        kani.require({p.name for p in output.glob('*.rs')} == set(files), 'Unlisted standalone Rust input')
    else:
        mapping = json.loads((output / 'cohort-map.json').read_text())
        kani.require(same_json(metadata['binaries'], cohort_binaries(mapping['results'], factory=mapping['factory'], sdk=mapping['sdk'])),
            'Recorded aggregate tool map differs')


def verify_execution(record, profile, index):
    keys = {'argv', 'cwd', 'environment', 'seconds_limit', 'timed_out', 'actual_exit', 'elapsed_seconds'}
    kani.require(set(record) == keys and record['argv'] == profile['commands'][index]
        and record['cwd'] == str(Path(profile['cwd']).resolve()) and record['environment'] == profile['environment']
        and same_json(record['seconds_limit'], profile['execution_profile']['process_seconds'][index])
        and type(record['timed_out']) is bool and not record['timed_out'] and type(record['actual_exit']) is int
        and type(record['elapsed_seconds']) in (int, float) and math.isfinite(record['elapsed_seconds'])
        and record['elapsed_seconds'] >= 0, 'Original actual execution record differs or timed out')


def validate_execution_stages(output, profile, action):
    execution = json.loads((output / 'execution.json').read_text())
    if action in PROOF_ACTIONS:
        short = action in ERASURES or action in FRONTIERS or action == 'ticket-move'
        keys = {'translation'} if short else {'translation', 'proof'}
        kani.require(type(execution) is dict and set(execution) == keys, 'Complete original process-stage inventory differs')
        for index, key in enumerate(('translation',) if short else ('translation', 'proof')):
            verify_execution(execution[key], profile, index)
    elif action == 'native':
        kani.require(type(execution) is list and len(execution) == 2, 'Complete original native-stage inventory differs')
        for index, record in enumerate(execution): verify_execution(record, profile, index)
    else: verify_execution(execution, profile, 0)
    return execution


def seal(output, result, external=None):
    metadata = json.loads((output / 'inputs.json').read_text())
    validate_component(output, metadata, result['suite'])
    if result['suite'] != 'cohort':
        validate_execution_stages(output, component_declaration(result['suite'], output), result['suite'])
    (output / 'accepted.json').write_text(json.dumps(result, indent=2) + '\n')
    digest = checkpoint_seal.capture(output, kind='nyxus-histories-batch12', qualification=result, external=external)
    record = {**result, 'output': str(output), 'seal_sha256': digest}
    print(json.dumps(record), flush=True)
    return record


def source_control():
    original, before = run_receipt.checkout(ROOT), snapshot()
    output = kani.TEMP / ('nyxus-histories-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-source-control-' + uuid.uuid4().hex[:8])
    output.mkdir()
    action = 'source-control'
    files, profile = component_sources(action, output), component_declaration(action, output)
    write_sources(output, files)
    python = profile['commands'][0][0]
    tools = {'python': {'path': python, 'sha256': kani.sha(Path(python))}}
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'suite': action,
        'staged': {k: kani.sha(output / k) for k in files}, 'binaries': tools, **profile})
    receipt.verify(); validate_component(output, json.loads(receipt.original), action)
    result = execute(profile['commands'][0], profile['cwd'], profile['environment'], 30, output / 'run.log')
    (output / 'execution.json').write_text(json.dumps(result) + '\n')
    receipt.verify(); validate_component(output, json.loads(receipt.original), action)
    kani.require(before == snapshot() and kani.sha(Path(python)) == tools['python']['sha256'], 'Source control closure changed')
    verify_execution(result, profile, 0)
    kani.require(result['actual_exit'] == 1 and (output / 'run.log').read_text()
        == 'Nyxus histories refused: Changed original source body\n', 'Different independent source refusal')
    return seal(output, {'suite': action, 'actual_exit': 1})


def cohort(results):
    original = run_receipt.checkout(ROOT)
    output = kani.TEMP / ('nyxus-histories-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-cohort-' + uuid.uuid4().hex[:8])
    output.mkdir()
    tools = cohort_binaries(results, factory=original['factory'], sdk=original['sdk'])
    external = {str(Path(result['output']) / checkpoint_seal.NAME): result['seal_sha256'] for result in results}
    (output / 'cohort-map.json').write_text(json.dumps({**original, 'results': results}, indent=2) + '\n')
    receipt = run_receipt.write(ROOT, output, {**original, 'suite': 'cohort', 'sources': snapshot(native=True),
        'staged': {'cohort-map.json': kani.sha(output / 'cohort-map.json')}, 'binaries': tools,
        **component_declaration('cohort', output)})
    receipt.verify()
    return seal(output, {'suite': 'cohort', 'components': len(ACTIONS), 'actual_driver_exit': 0,
        'full_allocator_history': 'OPEN', 'raw_source_bridge': 'OPEN'}, external)


def reinventory(output):
    saved = json.loads((output / 'goal-inventory.json').read_text())
    root = output / 'verif/nyxus_histories_rlib'
    loads = [creusot.TOOL / 'share/why3find/packages/creusot']
    files = (creusot.TOOL / 'bin/why3', creusot.TOOL / 'creusot_why3.conf')
    before = creusot_report.input_hashes((root, *loads), files)
    kani.require(before == saved['inputs'], 'Original history translation/import closure differs')
    audit_dir = kani.TEMP / ('nyxus-histories-audit-' + uuid.uuid4().hex)
    audit_dir.mkdir()
    goals, originals = {}, {}
    for source in sorted(root.rglob('*.coma')):
        checked = source.is_relative_to(root / 'ledger')
        relative = source.relative_to(root)
        printed = audit_dir / relative.with_suffix('.why')
        printed.parent.mkdir(parents=True, exist_ok=True)
        argv = [str(files[0]), 'prove', '--print-theory', '--config=' + str(files[1]),
            '--warn-off=unused_variable,axiom_abstract,clone_not_abstract']
        for path in loads: argv += ['-L', str(path)]
        argv += [str(source)]
        # A fresh read-only goal print; its original solver reports are untouched.
        profile = declaration(output)
        with printed.open('w') as stdout, printed.with_suffix('.log').open('w') as stderr:
            result = subprocess.run(argv, cwd=output, env=profile['environment'], stdout=stdout, stderr=stderr, timeout=60)
        kani.require(result.returncode == 0, 'Fresh original history goal enumeration failed')
        names = creusot_report.theory_goals(printed.read_text())
        if checked and names:
            goals[(source.relative_to(root / 'ledger').with_suffix('') / 'proof.json').as_posix()] = sorted(names)
        elif not checked: originals[relative.as_posix()] = sorted(names)
    kani.require(goals == saved['goals'] and originals == saved['originals'] == ORIGINAL
        and set(goals) == set(EXPECTED), 'Independent complete history goal inventory differs')
    kani.require(before == creusot_report.input_hashes((root, *loads), files), 'History imports changed during audit')
    return goals


def audit(output, digest, *, factory, sdk):
    output = Path(output)
    metadata = json.loads((output / 'inputs.json').read_text())
    record = checkpoint_seal.verify(output, digest, factory=factory, sdk=sdk, tools=metadata['binaries'])
    kani.require(record['kind'] == 'nyxus-histories-batch12' and type(record['format']) is int,
        'Different history checkpoint kind or format')
    action = record['qualification']['suite']
    kani.require(metadata.get('factory_status') == metadata.get('sdk_status') == '', 'Original producer was not clean')
    kani.require(metadata['sources'] == snapshot(native=action in ('native', 'cohort')), 'Original history source/import closure differs')
    validate_component(output, metadata, action)
    kani.require(same_json(json.loads((output / 'accepted.json').read_text()), record['qualification']),
        'Original accepted history result differs')
    profile = component_declaration(action, output)
    if action == 'cohort':
        mapping = json.loads((output / 'cohort-map.json').read_text())
        kani.require(mapping['factory'] == factory and mapping['sdk'] == sdk and len(mapping['results']) == len(ACTIONS)
            and {r['suite'] for r in mapping['results']} == set(ACTIONS), 'Incomplete history cohort population')
        expected = {'suite': 'cohort', 'components': len(ACTIONS), 'actual_driver_exit': 0,
            'full_allocator_history': 'OPEN', 'raw_source_bridge': 'OPEN'}
        kani.require(same_json(record['qualification'], expected), 'Different aggregate history result')
        return [audit(r['output'], r['seal_sha256'], factory=factory, sdk=sdk) for r in mapping['results']]
    execution = validate_execution_stages(output, profile, action)
    if action in PROOF_ACTIONS:
        creusot.validate_source()
        kani.require(metadata['binaries'] == creusot.validate_binaries(), 'Original Creusot tools differ')
        verify_execution(execution['translation'], profile, 0)
        translation = execution['translation']['actual_exit']
        if action in ERASURES or action in FRONTIERS or action == 'ticket-move':
            kani.require(set(execution) == {'translation'}, 'Unexpected control proof stage')
            validate_translation_control(output, action, translation)
            expected = {'suite': action, 'actual_exit': translation,
                'frontier': 'OPEN' if action in FRONTIERS else 'designated rejection'}
        else:
            kani.require(set(execution) == {'translation', 'proof'} and translation == 0, 'Incomplete original history phases')
            creusot.require_no_fatal_diagnostics((output / 'translate.log').read_text(), ())
            verify_execution(execution['proof'], profile, 1)
            code, inventory = execution['proof']['actual_exit'], reinventory(output)
            root = output / 'verif/nyxus_histories_rlib/ledger'
            if action in SEMANTICS:
                name = SEMANTICS[action][3]
                creusot.require_logical_rejection((output / 'prove.log').read_text(), code, 'vc_' + name.rsplit('/',1)[-1])
                summary = creusot_report.validate_negative_directory(root, inventory, EXPECTED, name + '/proof.json')
            else:
                kani.require(code == 0, 'Original history kernel failed')
                creusot.require_no_fatal_diagnostics((output / 'prove.log').read_text(), ())
                summary = creusot_report.validate_directory(root, inventory, expected=EXPECTED)
            expected = {'suite': action, 'translation_exit': translation, 'actual_exit': code,
                'summary': summary, 'raw_source_bridge': 'OPEN'}
    elif action in KANI_SUITES:
        kani.kani_install.verify(metadata['binaries'], kani.TEMP)
        verify_execution(execution, profile, 0)
        code, key = execution['actual_exit'], 'nyxus-histories-' + action
        name, manifest = 'witness::' + KANI_SUITES[action], counter_manifest(action)
        kani.EXPECTED_HARNESSES[key] = {name}
        if action == 'counter-negative': kani.NEGATIVE_CONTROLS[key] = NEGATIVE
        summary = kani.validate_run(output, key, code, manifest=manifest)
        clauses = kani_obligations.required(key, {name}, manifest=manifest)
        expected = {'suite': action, 'actual_exit': code, 'summary': summary, 'authored_obligations': len(clauses[name])}
    elif action == 'native':
        kani.require(metadata['binaries']['compiler'] == native_compiler(), 'Original native compiler/sysroot differs')
        kani.require(all(kani.sha(Path(path)) == sha for path,sha in metadata['binaries']['environment_sources'].items()),
            'Original supplied SDK environment differs')
        kani.require(type(execution) is list and len(execution) == 2, 'Incomplete actual native phases')
        for index, result in enumerate(execution):
            verify_execution(result, profile, index)
            kani.require(result['actual_exit'] == 0, 'Original actual native failure')
        creusot.require_no_fatal_diagnostics((output / 'compile.log').read_text(), ())
        kani.require((output / 'run.log').read_text() == 'NYXUS_HISTORY_ACTUAL_NATIVE_OK\n', 'Wrong original actual native output')
        artifact = native_witness.executable_hash(output / 'witness', record['qualification']['artifact_sha256'])
        expected = {'suite': 'native', 'actual_exits': [0, 0], 'artifact_sha256': artifact, 'histories': 16}
    else:
        kani.require(action == 'source-control', 'Unknown original component')
        verify_execution(execution, profile, 0)
        python = profile['commands'][0][0]
        kani.require(metadata['binaries'] == {'python': {'path': python, 'sha256': kani.sha(Path(python))}}
            and execution['actual_exit'] == 1 and (output / 'run.log').read_text()
            == 'Nyxus histories refused: Changed original source body\n', 'Different original source control')
        expected = {'suite': action, 'actual_exit': 1}
    kani.require(same_json(record['qualification'], expected), 'Original complete history qualification differs')
    return {'suite': action, 'reconsumed': True, 'source': factory, 'seal_sha256': digest}


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            parser = argparse.ArgumentParser(description=__doc__)
            parser.add_argument('action', choices=(*ACTIONS, 'all'), nargs='?', default='all')
            parser.add_argument('--probe-source', type=Path, help=argparse.SUPPRESS)
            args = parser.parse_args()
            if args.probe_source:
                kani.require(all(run_receipt.regular(args.probe_source / name) and (args.probe_source / name).read_bytes() == data
                    for name,data in sources().items()), 'Changed original source body')
                raise RuntimeError('Changed original source was accepted')
            with (creusot.TEMP / '.nyxus-histories.lock').open('w') as lease:
                fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
                results = []
                for action in ACTIONS if args.action == 'all' else (args.action,):
                    results.append(counter_probe(action) if action in KANI_SUITES else native_probe() if action == 'native'
                        else source_control() if action == 'source-control' else probe(action))
                aggregate = cohort(results) if args.action == 'all' else None
                print(json.dumps({'actual_driver_exit': 0, 'cohort': aggregate}), flush=True)
    except (RuntimeError, subprocess.SubprocessError, BlockingIOError) as error:
        print('Nyxus histories refused:', error, file=sys.stderr)
        sys.exit(1)
