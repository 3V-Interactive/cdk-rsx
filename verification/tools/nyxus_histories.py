#!/usr/bin/env python3
"""Probe a source-exact, permission-carrying Nyxus history component."""
from pathlib import Path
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
import kani
import kani_obligations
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
SCOPE = ('UNQUALIFIED feasibility probe: actual isolated live_spans increment/decrement statements, '
    'generic noncopy supplied byte-capability map and issued ledger; checked owning two-cell caller; '
    'one actual page-bin prepend with supplied distinct new/header permissions and opaque tail; '
    'NOT complete acquire/release, free forest, populated bins, PageSource/origin, '
    'whole page ownership/final-return or Rust alias/provenance theorem; original raw-target '
    'frontend rejection stays OPEN, uncalled no-contract bodies suppressed for erasure comparison only')


def pinned(): return tomllib.loads(PIN.read_text())


def inputs():
    return [PRODUCT, *sorted(p for p in PROOFS.rglob('*') if p.is_file()),
        *sorted(p for p in (ROOT / 'verification/tools').rglob('*') if p.is_file()
                and p.suffix in ('.py', '.toml', '.patch', '.nix'))]


def snapshot(): return {str(p.relative_to(ROOT)): kani.sha(p) for p in inputs()}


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


def sources():
    raw = PRODUCT.read_text()
    kani.require(kani.sha(PRODUCT) == pinned()['product_sha256'], 'History source changed')
    header = '#[repr(C)]\n' + provider_resource.complete_item(raw, 'struct PageHeader {')
    constants = '\n'.join(constant(raw, signature) for signature in
        ('pub const PAGE:', 'const MIN_BLOCK:', 'const CELLS:', 'const TREE_BITS:', 'const TREE_WORDS:',
         'const CLASSES:', 'const ORDERS:', 'const SLAB_RESERVED:'))
    bodies = {}
    for name, statement in (('issue_counter', '(*page).live_spans += 1;'), ('return_counter', '(*page).live_spans -= 1;')):
        kani.require(raw.count(statement) == 1, 'Counter statement changed or ambiguous')
        bodies[name] = ('#[creusot_std::prelude::trusted]\nunsafe fn ' + name
            + '(page: *mut PageHeader) { unsafe { ' + statement + ' } }\n')
    link = link_projection(raw)
    root = ('#![allow(dead_code,unused_imports)]\nuse core::ptr;\n' + constants + '\n' + header + '\n'
        + '#[repr(C, align(16))]\n' + provider_resource.complete_item(raw, 'struct Slab {') + '\n'
        + heap_projection(raw) + '\n'
        + constant(raw, 'pub type Heap =') + '\n' + ''.join(bodies.values())
        + 'impl Heap {\n#[creusot_std::prelude::trusted]\n' + link + '\n}\nmod ledger;\n')
    proof = '\n'.join((PROOFS / 'creusot' / name).read_text() for name in ('ledger.rs', 'lists.rs'))
    kani.require(not trusted_items.trusted_functions(proof) and all(word not in proof for word in
        ('Ghost::conjure', '#[trusted]', '#[ignore]', 'extern_spec!', 'kani::assume', 'requires(false)')),
        'Unregistered history assumption')
    ordinary = re.sub(r'#\[erasure\([^\n]+\)\]', '', proof)
    kani.require(not any(token.text in {*bodies, 'link_page'} for token in kani_obligations.tokens(ordinary)),
        'Checked history called an unproved original target')
    kani.require(trusted_items.trusted_functions(root) == ['issue_counter', 'return_counter', 'link_page']
        and all(word not in root for word in ('#[requires', '#[ensures')), 'Original erasure-only target contract changed')
    result = {'src/lib.rs': root.encode()}
    result.update({'src/' + name: (PROOFS / 'creusot' / name).read_bytes() for name in ('ledger.rs', 'lists.rs')})
    result.update({name: (PROOFS / 'creusot' / name).read_bytes() for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')})
    return result


def declaration(output):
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
    return {'scope': SCOPE, 'commands': commands, 'cwd': str(output), 'environment': env, 'target': kani.PIN['target'],
        'execution_profile': {'kind': 'unqualified-component-probe', 'why3_seconds': 5.0, 'why3_depth': 6,
            'jobs': 1, 'strict_erasure': True, 'cargo_configuration': 'absent in CARGO_HOME and cwd ancestors',
            'raw_source_bridge': 'OPEN raw frontend and direct indexed-place erasure; no-contract targets uncalled/erasure-only',
            'source_projection': 'one link_page raw LHS local and partial->partial_heads field label; exact reverses checked',
            'process_seconds': [180, 240], 'process_group': 'private session; kill group on deadline',
            'expected': EXPECTED, 'originals': ORIGINAL}}


def validate(output, metadata):
    profile, files = declaration(output), sources()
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


def probe():
    original, before = run_receipt.checkout(ROOT), snapshot()
    creusot.validate_source()
    tools = creusot.validate_binaries()
    kani.require(original == run_receipt.checkout(ROOT), 'Original history identity changed during authentication')
    output = creusot.TEMP / ('nyxus-histories-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-ledger-probe-' + uuid.uuid4().hex[:8])
    output.mkdir()
    files = sources()
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    profile = declaration(output)
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before,
        'staged': {name: kani.sha(output / name) for name in files}, 'binaries': tools, **profile})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot() and tools == creusot.validate_binaries(), 'History probe inputs changed')
        validate(output, json.loads(receipt.original))
    unchanged()
    print('UNQUALIFIED_HISTORY_PROBE', output, flush=True)
    translation = execute(profile['commands'][0], profile['cwd'], profile['environment'],
        profile['execution_profile']['process_seconds'][0], output / 'translate.log')
    (output / 'execution.json').write_text(json.dumps({'translation': translation}) + '\n')
    unchanged()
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
    kani.require(proof['actual_exit'] == 0 and not proof['timed_out'], 'History component proof remained open')
    print('UNQUALIFIED_COMPONENT_ONLY', creusot_report.validate_directory(root / 'ledger', inventory, expected=EXPECTED), flush=True)


if __name__ == '__main__':
    try:
        with (creusot.TEMP / '.nyxus-histories.lock').open('w') as lease:
            fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
            probe()
    except (RuntimeError, subprocess.SubprocessError, BlockingIOError) as error:
        print('Nyxus histories probe refused:', error, file=sys.stderr)
        sys.exit(1)
