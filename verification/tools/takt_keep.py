#!/usr/bin/env python3
"""Check two queued replies with the SDK's Takt and Reactor admission predicates."""
import argparse
import fcntl
import json
from pathlib import Path
import subprocess
import tempfile
import tomllib

import checkpoint_seal
import kani
import run_receipt
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/takt-keep'
MANIFEST = Path(__file__).with_suffix('.toml')
CRATES = ROOT / 'cdk-rsx/crates'
ENGINE = CRATES / 'cdk-rsx-takt/src/engine.rs'
RUNTIME = ENGINE.with_name('runtime.rs')
TRANSPORT = CRATES / 'cdk-rsx-reactor/src/transport.rs'
MEMORY = TRANSPORT.parent / 'transport/memory/v1.rs'
PRODUCTS = (ENGINE, RUNTIME, TRANSPORT, MEMORY)
SUITES = {'positive': 'two_namespace_queued_keep', 'negative': 'negative_two_replies_are_enough'}
NEGATIVE = 'NEGATIVE_TWO_REPLIES_IGNORE_ROUTE'
SCOPE = ('Native64 cold check, two calling nodes in different namespaces, one shared Reactor, '
         'two peer traversal orders. Actual Takt pending_upgrade, runtime drain, count and pause '
         'guards and Reactor queued reply checks. Constructed read-only state, two-slot maps and '
         'finite producer/route identities. No history, storage, retry, restore, Wasm or IC claim.')


def inputs():
    helpers = [p for p in (ROOT / 'verification/tools').iterdir()
               if p.is_file() and p.suffix in ('.py', '.toml', '.patch', '.nix')]
    return [*PRODUCTS, *sorted(PROOFS.glob('*.rs')), *sorted(helpers)]


def snapshot():
    return {str(p.relative_to(ROOT)): kani.sha(p) for p in inputs()}


def fragments():
    engine, runtime, transport, memory = (path.read_text() for path in PRODUCTS)
    pending = complete_item(runtime, 'fn check_pending_upgrade(')
    check = complete_item(runtime, 'pub fn check_queued_reply_upgrade(')
    pause = complete_item(check, 'if !replies.is_empty()')
    hook = 'cdk_rsx::dispatch::is_paused()'
    kani.require(pause.count(hook) == 1, 'Takt dispatch observation changed')
    return {
        'ENGINE': '\n'.join(complete_item(engine, s) for s in (
            'fn key(namespace:', 'fn work(e:', 'pub(crate) fn pending_upgrade(')),
        'OUTBOUND': complete_item(transport, 'fn has_outbound_or_event_work('),
        'PRIORITY': complete_item(memory, 'pub enum Priority {') + '\n' + complete_item(memory, 'impl Priority {'),
        'REACTOR': '\n'.join(complete_item(transport, s) for s in (
            'pub fn check_queued_reply_upgrade(', "fn check_queued_replies<'a>(")),
        'DRAIN': complete_item(pending, 'if (upgrade.is_none()'),
        'ACCOUNTING': '\n'.join(complete_item(pending, s) for s in (
            'if pending != counts.pending {', 'if upgrade.is_some_and(')),
        'PAUSE': pause.replace(hook, 'paused'),
    }


def source():
    code = (PROOFS / 'context.rs').read_text()
    for name, body in fragments().items():
        marker = '// SDK_' + name
        kani.require(code.count(marker) == 1, 'Takt KEEP staging anchor changed: ' + name)
        code = code.replace(marker, body)
    return code + '\ninclude!(' + json.dumps(str(PROOFS / 'cases.rs')) + ');\n'


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    kani.require(manifest['products'] == {str(p.relative_to(ROOT)): kani.sha(p) for p in PRODUCTS},
                 'Takt KEEP SDK source changed')
    kani.require(manifest['files'] == {str(p.relative_to(PROOFS.parent)): kani.sha(p)
                                      for p in PROOFS.glob('*.rs')}, 'Takt KEEP fixture changed')
    source()
    for suite, harness in SUITES.items():
        kani.kani_obligations.required('takt-keep-' + suite, {harness}, manifest=manifest)
    return manifest


def command(out, suite):
    # The 16 u32 retry counters use the backend's byte-wise memcmp. Include
    # its terminating iteration while keeping ordinary unwind checks enabled.
    return list(map(str, [kani.LAUNCHER / 'kani', out / 'main.rs', '--target-dir', out / 'target',
                          '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact',
                          '--harness', SUITES[suite], '--export-json', out / 'result.json',
                          '--cbmc-args', '--unwindset', 'memcmp.0:65']))


def environment(out):
    selected = kani.environment()
    env = {key: selected[key] for key in ('KANI_HOME', 'RUSTUP_HOME', 'RUSTC', 'CARGO', 'RUSTUP_TOOLCHAIN')}
    env.update(PATH=str(kani.KANI / 'toolchain/bin') + ':/run/current-system/sw/bin:/usr/bin:/bin',
               RUSTUP_AUTO_INSTALL='0', CARGO_NET_OFFLINE='true', CARGO_HOME=str(out / 'cargo-home'),
               CARGO_TARGET_DIR=str(out / 'target'), TMPDIR=str(out / 'temp'),
               RUSTFLAGS='--edition=2024 -A dead_code', LANG='C', LC_ALL='C', TZ='UTC')
    return env


def register(suite):
    key = 'takt-keep-' + suite
    kani.EXPECTED_HARNESSES[key] = {SUITES[suite]}
    if suite == 'negative':
        kani.NEGATIVE_CONTROLS[key] = NEGATIVE
    return key


def run(suite):
    checkout = run_receipt.checkout(ROOT)
    before = snapshot()
    manifest = audit_source()
    tool = kani.kani_install.capture(kani.TEMP)
    out = Path(tempfile.mkdtemp(prefix='takt-keep-' + suite + '-', dir=kani.TEMP))
    (out / 'temp').mkdir()
    main = out / 'main.rs'
    main.write_text(source())
    args, env = command(out, suite), environment(out)
    receipt = run_receipt.write(ROOT, out, {**checkout, 'sources': before, 'staged': {'main.rs': kani.sha(main)},
        'binaries': tool, 'suite': suite, 'scope': SCOPE, 'command': args, 'environment': env})
    print('TAKT_KEEP_RUN', suite, out, flush=True)
    with (out / 'run.log').open('w') as log:
        proc = subprocess.run(args, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    kani.require(before == snapshot() and main.read_text() == source(), 'Takt KEEP sources changed')
    kani.kani_install.verify(tool, kani.TEMP)
    key = register(suite)
    summary = kani.validate_run(out, key, proc.returncode, manifest=manifest)
    result = {'suite': suite, 'exit': proc.returncode, 'summary': summary, 'status': kani.result_status(key)}
    seal = checkpoint_seal.capture(out, kind='takt-keep', qualification=result)
    print('TAKT_KEEP_RESULT', result, out, seal, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*SUITES, 'all'))
    suite = parser.parse_args().suite
    with (kani.TEMP / '.takt-keep.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        for action in (SUITES if suite == 'all' else [suite]):
            run(action)


if __name__ == '__main__':
    main()
