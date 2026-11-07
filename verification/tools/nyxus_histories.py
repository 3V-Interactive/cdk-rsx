#!/usr/bin/env python3
"""Probe a source-exact, permission-carrying Nyxus history component."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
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
import stable_authority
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
SCOPE = ('UNQUALIFIED feasibility probe: actual isolated live_spans increment/decrement statements, '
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
NATIVE_SCOPE = ('finite actual complete SDK transient Heap<2,1> and HintedHeap<3,2>, two byte patterns and '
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


def pinned(): return tomllib.loads(PIN.read_text())


def inputs(native=False):
    paths = [PRODUCT, PRODUCT.with_name('allocation.rs'), *sorted(p for p in PROOFS.rglob('*') if p.is_file()),
        *sorted(p for p in (ROOT / 'verification/tools').rglob('*') if p.is_file()
                and p.suffix in ('.py', '.toml', '.patch', '.nix'))]
    if native: paths += [ROOT / 'tools/env.sh', ROOT / 'cdk-rsx/ver1/tools/env.sh']
    return paths


def snapshot(native=False): return {str(p.relative_to(ROOT)): kani.sha(p) for p in inputs(native)}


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
    root = ('#![allow(dead_code,unused_imports)]\nuse core::ptr;\n' + constants + '\n' + header + '\n'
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
    if action in ERASURES or action in FRONTIERS or action == 'ticket-move': commands = commands[:1]
    return {'scope': SCOPE, 'commands': commands, 'cwd': str(output), 'environment': env, 'target': kani.PIN['target'],
        'execution_profile': {'kind': 'history-permission-component', 'action': action, 'why3_seconds': 5.0, 'why3_depth': 6,
            'jobs': 1, 'strict_erasure': True, 'cargo_configuration': 'absent in CARGO_HOME and cwd ancestors',
            'raw_source_bridge': 'OPEN raw frontend and direct indexed-place erasure; no-contract targets uncalled/erasure-only',
            'source_projection': 'one link_page raw LHS local and partial->partial_heads field label; exact reverses checked',
            'process_seconds': [180, 240], 'process_group': 'private session; kill group on deadline',
            'expected': EXPECTED, 'originals': ORIGINAL}}


def validate(output, metadata, action='kernel'):
    profile, files = declaration(output, action), sources(action)
    keys = set(profile)
    kani.require(set(metadata) & (keys | {'command'}) == keys and all(metadata[k] == v for k,v in profile.items()),
        'Canonical history probe profile differs')
    kani.require(metadata['staged'] == {k: hashlib.sha256(v).hexdigest() for k,v in files.items()}
        and all(run_receipt.regular(output / k) and (output / k).read_bytes() == v for k,v in files.items()),
        'Canonical complete history stage differs')
    actual = {p.relative_to(output).as_posix() for p in (output / 'src').rglob('*') if p.is_file()}
    kani.require(actual == {k for k in files if k.startswith('src/')}
        and not any(p.is_symlink() for p in (output / 'src').rglob('*'))
        and not any((output / name).exists() or (output / name).is_symlink()
            for name in ('.cargo', 'build.rs', 'tests', 'examples', 'benches')), 'Unlisted history source input')
    candidates = [Path(profile['environment']['CARGO_HOME']) / name for name in ('config', 'config.toml')]
    candidates += [base / '.cargo' / name for base in (output, *output.parents) for name in ('config', 'config.toml')]
    kani.require(not any(p.exists() or p.is_symlink() for p in candidates), 'Unlisted effective Cargo configuration')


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
        kani.require(code == 1 and log.count('error:') == 2
            and 'Dereference of a raw pointer is forbidden in creusot' in log
            and '(*page).live_spans += 1;' in log, 'Different original raw-source frontier diagnostic')
    elif action == 'raw-place-open':
        creusot.require_erasure_rejection(log, code, ERASURES['erasure-prepend'][3])
        kani.require('#[erasure] expression (read)' in log and 'target expression (Assign(Plain))' in log,
            'Different indexed-place frontier diagnostic')
    else:
        kani.require(action == 'ticket-move', 'Unknown translation control')
        text = checked_texts(action)['ledger.rs']
        line = next(n for n, row in enumerate(text.splitlines(), 1) if 'let moved_twice = first_ticket;' in row)
        kani.require(code == 1 and log.count('error[') == 1
            and 'error[E0382]: use of moved value: `first_ticket`' in log
            and 'src/ledger.rs:' + str(line) + ':' in log, 'Different noncopy-ticket move diagnostic')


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
    print('UNQUALIFIED_HISTORY_PROBE', output, flush=True)
    translation = execute(profile['commands'][0], profile['cwd'], profile['environment'],
        profile['execution_profile']['process_seconds'][0], output / 'translate.log')
    (output / 'execution.json').write_text(json.dumps({'translation': translation}) + '\n')
    unchanged()
    if action in ERASURES or action in FRONTIERS or action == 'ticket-move':
        kani.require(not translation['timed_out'], 'Translation control timed out')
        validate_translation_control(output, action, translation['actual_exit'])
        print('UNQUALIFIED_EXPECTED_TRANSLATION_EXIT', action, translation['actual_exit'], flush=True)
        return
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
    print('UNQUALIFIED_COMPONENT_ONLY', action, summary, flush=True)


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
    root = ('#![allow(dead_code,unexpected_cfgs)]\nuse core::ptr;\n' + constants + '\n' + header + '\n'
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
    main = ('#![feature(allocator_ext)]\n#![allow(dead_code)]\nextern crate core;\n'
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
    profile = counter_declaration(action, output) if action in KANI_SUITES else native_declaration(output)
    files = counter_sources() if action in KANI_SUITES else native_sources()
    kani.require(all(metadata[k] == v for k,v in profile.items()) and 'command' not in metadata, 'Canonical complement profile differs')
    kani.require(metadata['staged'] == {k: hashlib.sha256(v).hexdigest() for k,v in files.items()}
        and all(run_receipt.regular(output / k) and (output / k).read_bytes() == v for k,v in files.items()),
        'Canonical complete complement stage differs')
    kani.require({p.name for p in output.glob('*.rs')} == set(files), 'Unlisted standalone Rust input')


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
    print('UNQUALIFIED_COUNTER_PROBE', output, flush=True)
    result = execute(profile['commands'][0], profile['cwd'], profile['environment'], 90, output / 'run.log')
    (output / 'execution.json').write_text(json.dumps(result) + '\n')
    unchanged(); kani.kani_install.verify(tool, kani.TEMP)
    kani.require(not result['timed_out'], 'Counter process timed out')
    suite, harness = 'nyxus-histories-' + action, 'witness::' + KANI_SUITES[action]
    kani.EXPECTED_HARNESSES[suite] = {harness}
    if action == 'counter-negative': kani.NEGATIVE_CONTROLS[suite] = NEGATIVE
    summary = kani.validate_run(output, suite, result['actual_exit'], manifest=manifest)
    print('UNQUALIFIED_COUNTER_ONLY', summary, flush=True)


def native_probe():
    original, before = run_receipt.checkout(ROOT), snapshot(native=True)
    compiler = native_compiler()
    kani.require(original == run_receipt.checkout(ROOT), 'Native identity changed during compiler authentication')
    output = kani.TEMP / ('nyxus-histories-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-native-' + uuid.uuid4().hex[:8])
    output.mkdir()
    files, profile = native_sources(), native_declaration(output)
    write_sources(output, files)
    supplied, external = stable_authority.native_environment(output, Path(compiler['path']))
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
    print('UNQUALIFIED_NATIVE_PROBE', output, flush=True)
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
    print('UNQUALIFIED_NATIVE_ONLY', {'exits': [r['actual_exit'] for r in results], 'artifact_sha256': artifact}, flush=True)


if __name__ == '__main__':
    try:
        parser = argparse.ArgumentParser(description=__doc__)
        parser.add_argument('action', choices=(*PROOF_ACTIONS, *KANI_SUITES, 'native'), nargs='?', default='kernel')
        args = parser.parse_args()
        with (creusot.TEMP / '.nyxus-histories.lock').open('w') as lease:
            fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
            if args.action in KANI_SUITES: counter_probe(args.action)
            elif args.action == 'native': native_probe()
            else: probe(args.action)
    except (RuntimeError, subprocess.SubprocessError, BlockingIOError) as error:
        print('Nyxus histories probe refused:', error, file=sys.stderr)
        sys.exit(1)
