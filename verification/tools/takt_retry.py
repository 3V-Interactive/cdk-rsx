#!/usr/bin/env python3
"""Check bounded Takt retry, binding, reconciliation and saved-call transitions."""
import argparse
import contextlib
import fcntl
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

# The downstream CLI invokes the authenticated script with -I -S -B and a
# fresh pycache prefix. Never search the checkout for arbitrary modules,
# packages, native extensions or bytecode during this invocation.
if sys.flags.isolated and __name__ == '__main__':
    class Support:
        @staticmethod
        def find_spec(name, path=None, target=None):
            if name in {'checkpoint_seal', 'kani', 'run_receipt', 'rust_source', 'kani_install',
                        'kani_obligations', 'proof_admission', 'buddy_fragments'}:
                return importlib.util.spec_from_file_location(name, Path(__file__).with_name(name + '.py'))

    sys.meta_path.append(Support)

import checkpoint_seal
import kani
import run_receipt
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/takt-retry'
GUARD = PROOFS / 'TaktManualGuard.tla'
MANIFEST = Path(__file__).with_suffix('.toml')
TAKT = ROOT / 'cdk-rsx/crates/cdk-rsx-takt/src'
ENGINE, TYPES, MEMORY, DRIVER = PRODUCTS = tuple(
    TAKT / name for name in ('engine.rs', 'types.rs', 'memory/v1.rs', 'driver.rs'))
SUITES = {
    'positive': ('manual_admission', 'automatic_admission', 'saved_retry', 'reconcile', 'address_binding'),
    'manual-negative': ('negative_blind_replay',),
    'manual-refinement': ('manual_refinement',),
    'scheduled-negative': ('negative_inclusive_deadline',),
}
NEGATIVES = {
    'manual-negative': 'NEGATIVE_BLIND_REPLAY_BEFORE_RESOLUTION',
    'scheduled-negative': 'NEGATIVE_SCHEDULE_AT_EXPIRY',
}
SCOPE = ('Native64, one remote task, one outstanding wake, one tracked native call, eight saved '
         'argument bytes. Generated-rule output supplied, 16 retry slots, unit backoff multiplier, '
         'pause on exhaustion. Read/write projections and finite identities. No peer receipt, '
         'storage, allocator, generated policy, transport execution, IC, Wasm or induction claim.')


def inputs():
    return sorted({*PRODUCTS, *PROOFS.glob('*.rs'), GUARD, Path(__file__), MANIFEST,
                   Path(checkpoint_seal.__file__), Path(kani.__file__), Path(kani.buddy_fragments.__file__),
                   *kani.kani_install.INPUTS, *kani.kani_obligations.INPUTS, *run_receipt.INPUTS})


def snapshot():
    return {str(p.relative_to(ROOT)): kani.sha(p) for p in inputs()}


def manual_guard(accepted):
    names = {'ReadOnly': 'READ_ONLY', 'Idempotent': 'IDEMPOTENT', 'Reconcile': 'RECONCILE'}
    kani.require(accepted.keys() == names.keys(), 'Takt manual safety modes changed')
    declarations = []
    for mode, name in names.items():
        slots = accepted[mode]
        kani.require(type(slots) is list and all(type(i) is int and i in range(8) for i in slots)
                     and slots == sorted(set(slots)), 'Invalid Takt manual guard slots')
        table = json.dumps([i in slots for i in range(8)])
        declarations.append(f'const ACCEPT_{name}: [bool; 8] = {table};')
    return '\n'.join(declarations)


def fragments():
    engine, types, memory, driver = (p.read_text() for p in PRODUCTS)
    process = complete_item(engine, 'fn process<F:')
    ready = complete_item(process, 'Phase::Ready => {')
    address = complete_item(engine, 'pub fn receive_address<F:')

    def span(original, start, end):
        kani.require(original.count(start) == original.count(end) == 1, 'ambiguous Takt retry span')
        a, b = original.index(start), original.index(end)
        kani.require(a < b, 'reordered Takt retry span')
        return original[a:b].rstrip()

    def declarations(text, names):
        return '\n'.join('#[derive(Clone, Copy, PartialEq, Eq)]\n' + complete_item(text, name)
                         for name in names)

    option = '#[repr(C, u8)]\n#[derive(Clone, Copy, Default, PartialEq, Eq)]\n' + complete_item(
        memory, 'pub(crate) enum StoredOption<T>')
    for item in ('impl<T> StoredOption<T> {', 'impl<T> From<Option<T>> for StoredOption<T> {',
                 'impl<T> From<StoredOption<T>> for Option<T> {'):
        option += '\n' + complete_item(memory, item)
    return {
        'MANUAL_GUARD': manual_guard(tomllib.loads(MANIFEST.read_text())['manual']['accept']),
        'OPTION': option,
        'ROWS': declarations(memory, (
            'pub struct Key {', 'pub enum Safety {', 'pub enum BlockReason {', 'pub enum Transport {',
            'pub enum Priority {', 'pub struct ExternalAddress {', 'pub enum EventKind {',
            'pub(crate) struct SavedRequest {', 'pub(crate) struct Work {', 'pub(crate) struct WakeKey {',
            'pub(crate) struct CallIdentity {', 'pub(crate) struct Task<')),
        'VARIANTS': '\n'.join('#[repr(C, u8)]\n' + declarations(memory, [name]) for name in (
            'pub enum Failure<E>', 'pub enum Phase {', 'pub(crate) enum Wake {',
            'pub(crate) enum SharedOutcome<', 'pub(crate) enum SharedStatus<')),
        'TYPES': declarations(types, ('pub enum Known<', 'pub enum Reply<', 'pub struct Context {',
            'pub struct Backoff {', 'pub enum Exhausted {', 'pub struct TaskPolicy {',
            'pub enum NodeKind {', 'pub enum Problem {')) + '\n' + complete_item(types, 'impl Backoff {'),
        'REQUEST': declarations(types, ['pub struct Request {']) + '\n' + complete_item(types, 'impl Request {'),
        'TARGET': declarations(driver, ['pub struct Target {']),
        'TICKETS': declarations(engine, ('pub struct CallTicket {', 'pub struct HandlerTicket {', 'pub enum Run {')),
        'TRANSPORT': complete_item(complete_item(engine, 'impl PreparedRequest {'), 'pub fn transport('),
        'ENGINE': '\n'.join(complete_item(engine, name) for name in (
            'fn key(namespace:', 'fn work(e:', 'fn context<F:', 'fn replay_allowed(', 'fn locate_visit(',
            'fn locate_key(', 'fn retry_candidate(', 'pub(crate) fn resolution_task(', 'fn resume_node(',
            'pub fn resume(', 'fn load_failure(', 'fn blocked(', 'fn cancel_wake(', 'fn wake(&self,',
            'fn shared_failure(', 'fn fail<F:', 'fn expire_attempt<F:',
            'fn queue(e:', 'fn queue_call(', 'fn consume<F:', 'fn pop_call(', 'fn start_call<F:',
            'fn wake_node(', 'fn logical_finished(', 'fn exit_physical(', 'pub fn attach_address(',
            'pub fn clear_address(', 'fn apply_reply(', 'fn apply_reply_to<const', 'pub fn resolve(',
            'pub(crate) fn apply_resolution(')),
        'PREPARE': span(ready, 'if n.task.is_none() {', 'if kind == NodeKind::Remote && t.reply.is_some()'),
        'RETAIN': span(ready, 'let coordinated = request.transport == Transport::Reactor;',
                       '                            false\n                        }\n                    }\n                    Step::RemoteReply'),
        'BIND': span(address, 'let signature =', 'let Some(outcome) = reactor.shared_result('),
    }


def source():
    code = (PROOFS / 'context.rs').read_text()
    for name, body in fragments().items():
        marker = '// SDK_' + name
        kani.require(code.count(marker) == 1, 'Takt retry staging anchor changed: ' + name)
        code = code.replace(marker, body)
    kani.require('// SDK_' not in code, 'unfilled Takt retry anchor')
    return code + '\ninclude!(' + json.dumps(str(PROOFS / 'cases.rs')) + ');\n'


def register(suite):
    key = 'takt-retry-' + suite
    kani.EXPECTED_HARNESSES[key] = set(SUITES[suite])
    if suite in NEGATIVES:
        kani.NEGATIVE_CONTROLS[key] = NEGATIVES[suite]
    return key


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    kani.require(manifest['products'] == {str(p.relative_to(ROOT)): kani.sha(p) for p in PRODUCTS},
                 'Takt retry SDK source changed')
    kani.require(manifest['files'] == {str(p.relative_to(PROOFS.parent)): kani.sha(p)
                                      for p in (*PROOFS.glob('*.rs'), GUARD)}, 'Takt retry fixture changed')
    kani.require(set(manifest['suites']) == {'takt-retry-' + s for s in SUITES}, 'Takt retry suite changed')
    source()
    for suite, harnesses in SUITES.items():
        kani.kani_obligations.required('takt-retry-' + suite, set(harnesses), manifest=manifest)
    return manifest


def command(out, suite):
    # The backend may implement a 16-u32 counter equality as a bytewise comparison.
    names = [arg for name in SUITES[suite] for arg in ('--harness', name)]
    # The full reconciliation path checks stale resolution and a late
    # callback in one harness. Keep the downstream manual pair on its own budget.
    timeout = '360s' if suite == 'positive' else '180s'
    return list(map(str, [kani.LAUNCHER / 'kani', out / 'main.rs', '--target-dir', out / 'target',
                          '-Z', 'unstable-options', '--harness-timeout', timeout, '--exact', *names,
                          '--export-json', out / 'result.json', '--cbmc-args', '--unwindset', 'memcmp.0:65']))


def environment(out):
    selected = kani.environment()
    env = {key: selected[key] for key in ('KANI_HOME', 'RUSTUP_HOME', 'RUSTC', 'CARGO', 'RUSTUP_TOOLCHAIN')}
    env.update(PATH=str(kani.KANI / 'toolchain/bin') + ':/run/current-system/sw/bin:/usr/bin:/bin',
               RUSTUP_AUTO_INSTALL='0', CARGO_NET_OFFLINE='true', CARGO_HOME=str(out / 'cargo-home'),
               CARGO_TARGET_DIR=str(out / 'target'), TMPDIR=str(out / 'temp'),
               RUSTFLAGS='--edition=2024 -A dead_code -A dropping_copy_types', LANG='C', LC_ALL='C', TZ='UTC')
    return env


def declaration(out, suite):
    return {**run_receipt.checkout(ROOT), 'sdk_tree': kani.git(ROOT, 'rev-parse', 'HEAD:cdk-rsx'),
            'sources': snapshot(), 'staged': {'main.rs': kani.sha(out / 'main.rs')},
            'binaries': kani.kani_install.capture(kani.TEMP), 'suite': suite, 'scope': SCOPE,
            'command': command(out, suite), 'environment': environment(out)}


def qualify(out, suite, code):
    manifest = audit_source()
    kani.require((out / 'main.rs').read_text() == source(), 'Takt retry staged code differs')
    key = register(suite)
    summary = kani.validate_run(out, key, code, manifest=manifest)
    return {'suite': suite, 'exit': code, 'summary': summary, 'status': kani.result_status(key)}


def revalidate(out, suite, digest):
    """Reconsume the original report with the supplied reviewed checkpoint digest."""
    out = Path(out)
    expected = declaration(out, suite)
    seal = checkpoint_seal.verify(out, digest, factory=expected['factory'], sdk=expected['sdk'],
                                  tools=expected['binaries'])
    kani.require(seal['kind'] == 'takt-retry' and not seal['external'] and
                 json.loads((out / 'inputs.json').read_text()) == expected, 'Takt retry producer differs')
    result = qualify(out, suite, seal['qualification']['exit'])
    kani.require(seal['qualification'] == result, 'Takt retry revalidation differs')
    return result


def run(suite):
    audit_source()
    out = Path(tempfile.mkdtemp(prefix='takt-retry-' + suite + '-', dir=kani.TEMP))
    (out / 'temp').mkdir()
    (out / 'main.rs').write_text(source())
    metadata = declaration(out, suite)
    receipt = run_receipt.write(ROOT, out, metadata)
    print('TAKT_RETRY_RUN', suite, out, flush=True)
    with (out / 'run.log').open('w') as log:
        proc = subprocess.run(metadata['command'], cwd=ROOT, env=metadata['environment'],
                              stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    kani.require(metadata['sources'] == snapshot(), 'Takt retry source closure changed')
    kani.kani_install.verify(metadata['binaries'], kani.TEMP)
    result = qualify(out, suite, proc.returncode)
    seal = checkpoint_seal.capture(out, kind='takt-retry', qualification=result)
    revalidate(out, suite, seal)
    print('TAKT_RETRY_RESULT', result, out, seal, flush=True)
    return out, seal


def compose():
    """Run now, then recheck both original results before returning any claim."""
    kani.require(Path(kani.git(ROOT, 'rev-parse', '--show-toplevel')) == ROOT, 'Wrong producer root')
    checkout = run_receipt.checkout(ROOT)
    with contextlib.redirect_stdout(sys.stderr):
        runs = {suite: run(suite) for suite in ('manual-negative', 'manual-refinement')}
    records = {}
    for suite, (out, digest) in runs.items():
        result = revalidate(out, suite, digest)
        expected = 'EXPECTED_COUNTEREXAMPLE' if suite == 'manual-negative' else 'PASS'
        kani.require(result['status'] == expected, 'Unqualified Takt manual proof')
        records[suite] = {**result, 'output': str(out), 'sealSha256': digest}
    kani.require(run_receipt.checkout(ROOT) == checkout, 'Takt producer changed between checks')
    return {'commit': checkout['factory'], 'sdkTree': kani.git(ROOT, 'rev-parse', 'HEAD:cdk-rsx'),
            'sources': snapshot(), 'tools': kani.kani_install.capture(kani.TEMP), 'runs': records}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*SUITES, 'all', 'compose'))
    suite = parser.parse_args().suite
    with (kani.TEMP / '.takt-retry.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | (fcntl.LOCK_NB if suite == 'compose' else 0))
        if suite == 'compose':
            print(json.dumps(compose()))
            return
        for action in (SUITES if suite == 'all' else [suite]):
            run(action)


if __name__ == '__main__':
    main()
