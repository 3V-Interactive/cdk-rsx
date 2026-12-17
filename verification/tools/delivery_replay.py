#!/usr/bin/env python3
"""Compare installed PocketIC observations with an independent, finite TLA+ replay."""
import argparse
import base64
import binascii
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib

import async_delivery as tlc

ROOT = Path(__file__).resolve().parents[2]
PROOFS = ROOT / 'verification/proofs'
MODEL = PROOFS / 'delivery-replay/Replay.tla'
MANIFEST = MODEL.with_name('sources.toml')
MODULES = (MODEL, PROOFS / 'ic-protocol/ICRules.tla',
           PROOFS / 'async-delivery/ReactorFrame.tla', PROOFS / 'async-delivery/TaktRemote.tla')
PINS = ROOT / 'benches/ci/config.json'
RUNNERS = {k: ROOT / 'tests/pocketic' / p for k, p in {
    'chat': 'rrt-chat/delivery-pilot.mjs', 'callback': 'callback-safety.mjs',
    'timer': 'lifecycle/timer-recovery.mjs'}.items()}
GRAPH = ROOT / 'tests/canisters/rrt-chat/src/workflows/send/send.takt.json'
HISTORY = ROOT / 'tests/canisters/rrt-chat/src/chat/mod.rs'
NATIVE = ROOT / 'tests/canisters/rrt-callback-probe/src/flow.rs'
TIMERS = ROOT / 'tests/canisters/async-probe/src/timers.rs'
SOURCES = (GRAPH, GRAPH.with_name('operations.rs'), GRAPH.with_name('rules.rs'), HISTORY,
           HISTORY.parents[1] / 'lib.rs', HISTORY.parents[1] / 'wire.rs', NATIVE,
           NATIVE.with_name('lib.rs'), NATIVE.with_name('runtime.rs'), NATIVE.parent / 'root/mod.rs',
           TIMERS)
CHAT = ('ack', 'applied', 'malformed', 'retryDenied', 'keepDenied', 'interleaved',
        'reconciled', 'kept', 'fresh', 'retained', 'duplicate', 'evicted', 'redelivered')
ACK = ('ackCleanup', 'ackKeepDenied', 'ackReplay')
NATIVE_CALL = ('nativeCalling', 'nativeKeepDenied', 'nativeBlocked', 'nativeReconciled', 'nativeKept')
TRAPPED = ('handlerCalling', 'handlerBlocked', 'handlerReconciled')
EARLY = ('earlySucceeded', 'earlyKeepDenied', 'earlyCleanup')
MISSING = ('missingCalling', 'missingBlocked', 'missingReconciled', 'missingKept')
HANDLER = TRAPPED + EARLY + MISSING
RECOVERY = ('nativeRecovered',)
# The native slot reuse check consumes execution 1 before the first handler.
PROBES = {'native': (0, 1, NATIVE_CALL), 'handler': (2, 3, TRAPPED), 'early': (3, 4, EARLY),
          'missing': (4, 5, MISSING), 'recovery': (5, 2, RECOVERY)}
PROBE_ID = {step: name for name, (_, _, steps) in PROBES.items() for step in steps}
TIMER = ('declined', 'declinedAgain', 'funded', 'fired', 'quiet', 'serialTrap', 'serialResume', 'serialNext')
CONTROL = ('ack', 'applied', 'malformed', 'keepDenied', 'interleaved', 'retryDenied')
SCENARIOS = {'chat': CHAT, 'callback': ACK + NATIVE_CALL + HANDLER + RECOVERY, 'timer': TIMER}
FIXTURE = CHAT + SCENARIOS['callback'] + TIMER
# A host action may involve several messages. Each ends at a quiescent cut
# selected by its runner, or at a deliberately held callback or inbox.
HOST = {
    'ack': 'Pause peer processing, send, wait for ACK and pause the sender.',
    'applied': 'Resume peer processing and wait for the reverse reply in the sender inbox.',
    'malformed': 'Resume the sender and drain the malformed business reply.',
    'retryDenied': 'Request pilot_retry for the original blocked execution.',
    'keepDenied': 'Pause the sender and request KEEP while blocked.',
    'interleaved': 'Send from another user with the same nonce and reject its mismatched receipt.',
    'reconciled': 'Reconcile with the original receiver receipt.',
    'kept': 'Upgrade both drained canisters with KEEP.',
    'fresh': 'Send nonce 2 after KEEP.',
    'retained': 'Send nonces 3 through 299 and drain.',
    'duplicate': 'Resubmit the original message in a new execution.',
    'evicted': 'Send nonce 300 to fill the next slot.',
    'redelivered': 'Resubmit nonce 1 in another new execution after eviction.',
    'ackCleanup': 'Trap the ACK mapper and wait for cleanup and peer delivery.',
    'ackKeepDenied': 'Request KEEP with the original outgoing frame pending.',
    'ackReplay': 'Clear the fault, advance time and drain the saved packet.',
    'nativeCalling': 'Launch input 1 while the native peer holds its reply.',
    'nativeKeepDenied': 'Request KEEP with a live physical callback.',
    'nativeBlocked': 'Release the peer, trap the native mapper and wait for cleanup.',
    'nativeReconciled': 'Reconcile with result 101 and drain.',
    'nativeKept': 'Request KEEP on the drained sender.',
    'handlerCalling': 'Launch input 3 and hold the peer reply while the handler awaits it.',
    'handlerBlocked': 'Release the peer and trap before the handler supplies a result.',
    'handlerReconciled': 'Reconcile the blocked handler with result 103.',
    'earlySucceeded': 'Launch input 4, publish 104 through the sink and hold the peer reply.',
    'earlyKeepDenied': 'Request KEEP while the completed workflow still owns a live callback.',
    'earlyCleanup': 'Release the peer and trap after the committed sink result.',
    'missingCalling': 'Launch input 5 and hold the peer reply.',
    'missingBlocked': 'Release the peer and return normally without calling the sink.',
    'missingReconciled': 'Reconcile the blocked handler with result 105.',
    'missingKept': 'Upgrade the drained sender with KEEP and reread the saved result.',
    'nativeRecovered': 'Launch input 2 again after KEEP and await a fresh native result.',
    'declined': 'Limit liquid cycles and advance beyond the first one-shot deadline.',
    'declinedAgain': 'Advance through the 60-second retry delay.',
    'funded': 'Add cycles without advancing to the next retry.',
    'fired': 'Advance through the next retry.',
    'quiet': 'Advance one more second.',
    'serialTrap': 'Start a serial interval, await echo and trap in its callback.',
    'serialResume': 'Allow completion and advance one interval.',
    'serialNext': 'Advance one further interval.',
}
CHAT_FIELDS = ('revision paused phase attempts awaiting uncertain effects receipt pending logical physical '
               'outgoing incoming active completions permits sentRequests processedRequests peerIncoming '
               'receiverMessages copies retained evictions').split()
RESOURCES = 'pending logical physical active permits callbackUnits sentinel effects'.split()
CASES = {'Fixture': 'NeverComplete', 'Safe': None, 'BlindRetry': 'NoBlindRetry',
         'Reduce': 'NoBlindRetry', 'Eviction': 'PermanentDedup', 'HandlerSafe': None,
         'ReleaseOnSink': 'HandlerLifetime', 'AssumeSuccess': 'HandlerOutcome'}
HANDLER_FAULTS = {
    'ReleaseOnSink': ('earlySucceeded', dict(physical=0, permits=0, callbackUnits=0)),
    'AssumeSuccess': ('missingBlocked', dict(pending=0, status='Succeeded(105)', phase='',
                                            attempts=0, uncertain=False)),
}
require = tlc.require
digest = tlc.digest


def inputs():
    return [Path(__file__), Path(tlc.__file__), tlc.RESULTS, tlc.MANIFEST, MANIFEST, *MODULES, PINS,
            *SOURCES, *RUNNERS.values()]


def relative(path):
    return str(path.relative_to(ROOT))


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    require({relative(p): digest(p.read_bytes()) for p in (*MODULES, *SOURCES)}
            == manifest['files'], 'review replay model or fixture source change')
    require(tuple(HOST) == FIXTURE, 'missing host translation')
    for name, steps in [('Chat', CHAT), ('Ack', ACK), ('Native', NATIVE_CALL),
                        ('Handler', HANDLER), ('Recovery', RECOVERY),
                        ('Timer', TIMER), ('Control', CONTROL)]:
        script = re.search(rf'^{name} == <<(.*?)>>', MODEL.read_text(), re.M | re.S)
        require(script and json.loads('[' + script[1] + ']') == list(steps),
                f'{name}: model and checkpoint inventory disagree')
    return {relative(p): digest(p.read_bytes()) for p in inputs()}


def same(actual, expected, label):
    # JSON keeps true distinct from the number 1, including inside arrays.
    require(json.dumps(actual, sort_keys=True) == json.dumps(expected, sort_keys=True),
            f'{label}: got {actual!r}, expected {expected!r}')


def trace(output, plan):
    """Read the scalar view tuple from every state in a pinned TLC trace."""
    states = re.split(r'^State (\d+): <[^\n]+>\n', output, flags=re.M)
    rows = []
    for n, body in zip(states[1::2], states[2::2], strict=True):
        index = re.findall(r'^/\\ pc = (\d+)$', body, re.M)
        views = re.findall(r'^/\\ view = <<(.*?)>>', body, re.M | re.S)
        require(len(index) == len(views) == 1 and int(n) == len(rows) + 1,
                f'missing or ambiguous observation at state {n}')
        pc = int(index[0])
        require((not rows and pc == 0) or (rows and rows[-1][0] < pc <= len(plan)),
                f'invalid replay index {pc}')
        values = json.loads('[' + views[0].replace('TRUE', 'true').replace('FALSE', 'false') + ']')
        rows.append((pc, values))
    require(rows and rows[0] == (0, []) and rows[-1][0] == len(plan), 'incomplete replay trace')
    return [(plan[pc - 1], values) for pc, values in rows[1:]]


def check_model(jar, output):
    results, traces = {}, {}
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp)
        for path in MODULES:
            (stage / path.name).write_bytes(path.read_bytes())
        for name, expected in CASES.items():
            invariant = expected or ('HandlerSafety' if name == 'HandlerSafe' else 'NoBlindRetry')
            config = f'SPECIFICATION Spec\nCONSTANT Mode = "{name}"\nINVARIANT {invariant}\n'
            (stage / f'{name}.cfg').write_text(config)
            (output / f'{name}.cfg').write_text(config)
            command = ['java', f'-Djava.io.tmpdir={stage}', '-XX:+UseParallelGC', '-Xmx512m',
                       '-cp', str(jar), 'tlc2.TLC', '-workers', '1', '-fp', '0', '-seed', '1',
                       '-metadir', str(stage / name), '-config', f'{name}.cfg', MODEL.name]
            log = output / f'{name}.txt'
            with log.open('w') as stream:
                proc = subprocess.run(command, cwd=stage, stdout=stream, stderr=subprocess.STDOUT,
                                      timeout=120)
            body = log.read_text()
            results[name] = {**tlc.validate(name, expected, proc.returncode, body),
                             'command': command, 'configSha256': digest(config.encode()),
                             'traceSha256': digest(log.read_bytes())}
            if expected:
                plan = {'Fixture': FIXTURE, 'Eviction': CHAT}.get(name, CONTROL)
                if name in HANDLER_FAULTS:
                    plan = HANDLER[:HANDLER.index(HANDLER_FAULTS[name][0]) + 1]
                traces[name] = trace(body, plan)
                if name != 'Reduce':
                    same([step for step, _ in traces[name]], list(plan), f'{name} checkpoints')
            else:
                plan = HANDLER if name == 'HandlerSafe' else CONTROL
                same(results[name]['distinctStates'], len(plan) + 1, f'{name} control coverage')
    same(traces['Eviction'], traces['Fixture'][:len(CHAT)], 'receipt eviction counterexample')
    for name in HANDLER_FAULTS:
        results[name]['divergence'] = handler_fault(name, traces[name], traces['Fixture'])
    return results, traces


def handler_fault(name, mutant, fixture):
    """Require the same prefix and exactly the intended wrong projection at the fault."""
    fault, changes = HANDLER_FAULTS[name]
    reference = [row for row in fixture if row[0] in HANDLER][:HANDLER.index(fault) + 1]
    same(mutant[:-1], reference[:-1], f'{name} prefix')
    same(mutant[-1][0], fault, f'{name} step')
    good = visible(*reference[-1])
    bad = visible(*mutant[-1])
    require(all(good[k] != v for k, v in changes.items()), f'{name} missing divergence')
    same(bad, {**good, **changes}, f'{name} divergence')
    return dict(step=fault, changed=changes)


def principal(value):
    """Decode and check a textual principal before tying it to a byte snapshot."""
    require(isinstance(value, str) and re.fullmatch('[a-z2-7-]+', value), 'invalid principal')
    compact = value.replace('-', '').upper()
    data = base64.b32decode(compact + '=' * (-len(compact) % 8))
    require(4 <= len(data) <= 33 and int.from_bytes(data[:4]) == binascii.crc32(data[4:]),
            'principal checksum mismatch')
    return data[4:]


def raw_bytes(indexed):
    indices = range(len(indexed))
    same(sorted(map(int, indexed)), list(indices), 'byte positions')
    return bytes(indexed[str(i)] for i in indices)


def preflight(binary):
    # Fail before four Wasm builds. The host runners still check the binary
    # actually used for each observation after these preliminary checks.
    with binary.open('rb') as stream:
        actual = hashlib.file_digest(stream, "sha256").hexdigest()
    same(actual, json.loads(PINS.read_text())['pocketIcSha256'], 'PocketIC binary')
    env = os.environ.copy()
    env.pop('LD_LIBRARY_PATH', None)
    if 'POCKET_IC_LIBRARY_PATH' in env:
        env['LD_LIBRARY_PATH'] = env['POCKET_IC_LIBRARY_PATH']
    subprocess.run([binary, '--version'], check=True, env=env, timeout=30)


def validate_reports(reports):
    pin = json.loads(PINS.read_text())['pocketIcSha256']
    for name, plan in SCENARIOS.items():
        report = reports[name]
        same(report['status'], 'PASS', f'{name} execution')
        same(report['serverSha256'], pin, f'{name} PocketIC binary')
        same(report['runnerSha256' if name == 'chat' else 'runner_sha256'],
             digest(RUNNERS[name].read_bytes()), f'{name} runner')
        same([row['step'] for row in report['observations']], list(plan), f'{name} checkpoints')
        for build in ([report['baseline'], report['candidate']] if name == 'chat' else [report]):
            wasm = build['hashes']['.wasm'] if name == 'chat' else build['wasm_sha256']
            require(all(re.fullmatch('[0-9a-f]{64}', value) for value in (wasm, build['manifestSha256'])),
                    f'{name} missing artifact hashes')
    chat, callback, timer = [reports[k] for k in SCENARIOS]
    old, new = chat['baseline'], chat['candidate']
    for field in ('sourceSha256', 'compiler', 'target'):
        same(new[field], old[field], f'Chat KEEP {field}')
    same(old['features'], ['delivery-pilot'], 'Chat features')
    same(new['features'], ['delivery-pilot', 'delivery-pilot-v2'], 'Chat KEEP features')
    require(old['hashes']['.wasm'] != new['hashes']['.wasm'], 'Chat KEEP needs two distinct builds')
    same(old['hashes']['.wire.json'], new['hashes']['.wire.json'], 'Chat KEEP Wire')
    same(timer['intervalMillis'], 1000, 'timer cadence')
    same(timer['starvedRetryMillis'], 60000, 'timer retry delay')
    for start, end in [(0, 5), (5, 8)]:
        rows = timer['observations'][start:end]
        for field in (['source'] if start == 0 else ['source', 'peer']):
            principal(rows[0][field])
            for row in rows:
                same(row[field], rows[0][field], f'{row["step"]} {field}')
    require(timer['observations'][5]['source'] != timer['observations'][5]['peer'],
            'serial timer requires a distinct echo peer')
    for pair in (callback, chat['operation']):
        require(principal(pair['source']) != principal(pair['peer']), 'distinct canisters required')
    snapshots = callback['snapshots']
    for step in ('nativeCalling', 'nativeBlocked'):
        for field, role in [('caller', 'source'), ('canister', 'peer')]:
            require(principal(callback[role]) == raw_bytes(snapshots[step][field]),
                    f'{step} {role} mismatch')
        same(snapshots[step]['route'], 'native_echo', f'{step} route')
        same(snapshots[step]['key'], ['1', '0', '0', '0', '1'], f'{step} key')
        same(raw_bytes(snapshots[step]['request']).hex(), (1).to_bytes(8, 'little').hex(),
             f'{step} request')
    validate_operation(chat['operation'])


def validate_operation(operation):
    source = json.loads(GRAPH.read_text())
    remote = source['States']['DeliverRemote']
    signature = tomllib.loads(MANIFEST.read_text())['workflow_signature']
    fields = dict(workflow=source['Workflow']['Id'], version=source['Workflow']['Version'],
                  state='/States/DeliverRemote', step=list(source['States']).index('DeliverRemote'),
                  binding=remote['Operation'], signatureHex=signature, contract='chat.deliver.v1',
                  route='chat.deliver', readerVersion=1, key=['1', '0', '0', '1', '1'],
                  nonce='1', bodyHex='00017fff')
    for key, value in fields.items():
        same(operation[key], value, f'Chat operation {key}')
    same(int(operation['deadline']) - int(operation['timestamp']),
         source['Defaults']['TimeoutMillis'] * 1_000_000, 'Chat logical deadline')
    require(re.fullmatch('(?:[0-9a-f]{2})+', operation['requestHex']), 'missing saved request')
    same(operation['sender'], chat_user(operation['source'], 2), 'Chat sender')
    same(operation['target'], chat_user(operation['peer'], 2), 'Chat target')
    same(operation['address'], [operation['source'], '0'], 'Chat completion address')
    principal(operation['caller'])


def chat_user(canister, number):
    data = principal(canister)
    require(data[8:] == b'\x01\x01', 'expected a numbered Chat canister')
    value = int.from_bytes(data[:8])
    width = max(1, (value.bit_length() + 7) // 8)
    return str((((number << (8 * width)) | value) << 3) | (width - 1))


def visible(step, values):
    if step in CHAT:
        result = dict(zip(CHAT_FIELDS, values, strict=True))
        if result['receipt'] == 0:
            result['receipt'] = None
        return result
    if step in ACK:
        fields = RESOURCES + ['prepared', 'outgoing', 'cleanups', 'decodedAcks']
    elif step in PROBE_ID:
        fields = RESOURCES + ['status', 'phase', 'attempts', 'uncertain', 'handlerCleanups']
    elif step in TIMER[:2]:
        fields = ['hooks', 'executors', 'rejects']
    else:
        require(len(values) == 5, f'{step} incomplete timer reply')
        return {'counts': values}
    return dict(zip(fields, values, strict=True))


def bind_inputs(step, expected, reports):
    """Expand symbolic request/packet identities without consulting later observations."""
    op = reports['chat']['operation']
    callback = reports['callback']
    if step in CHAT:
        expected['requestHex'] = op['requestHex'] if expected['pending'] else None
        if step == 'retryDenied':
            expected['error'] = 'UnsafeRetry'
        if step == 'interleaved':
            expected.update(execution='1', sender=chat_user(op['source'], 4), nonce=op['nonce'], sequence=2)
        if step in ('duplicate', 'redelivered'):
            expected['execution'] = str(expected['sentRequests'] - 1)
    if step in ACK:
        packet = raw_bytes(callback['snapshots']['exchangeCleanup']['packet'])
        require(packet, 'empty original ACK packet')
        expected.update(kind='reactorAck', packetHex=packet.hex())
    if step in PROBE_ID:
        execution, value, _ = PROBES[PROBE_ID[step]]
        pending = expected['pending']
        expected.update(kind='handlerTakt' if step in HANDLER else 'nativeTakt',
                        execution=str(execution), input=str(value),
                        key=['1', str(execution), '0', '0', '1'] if pending else [],
                        requestHex=value.to_bytes(8, 'little').hex() if pending and step in NATIVE_CALL else '')
    if step in TIMER:
        first = reports['timer']['observations'][0 if step in TIMER[:5] else 5]
        expected['source'] = first['source']
        if step in TIMER[5:]:
            expected['peer'] = first['peer']


def probe_identity(callback, name):
    execution, value, steps = PROBES[name]
    result = dict(source=callback['source'], peer=callback['peer'], workflow='probe.callback',
                  document=relative(NATIVE), execution=str(execution), input=str(value))
    if value >= 3:
        result.update(method='native_echo', rustBinding='Flow::handler')
    else:
        result.update(route='native_echo', rustBinding='Flow::reply')
    # Early completion and the fresh native call have no observable live node.
    if steps in (NATIVE_CALL, TRAPPED, MISSING):
        result['key'] = ['1', str(execution), '0', '0', '1']
    return result


def identities(reports):
    op = reports['chat']['operation']
    callback = reports['callback']
    notification = raw_bytes(callback['snapshots']['exchangeCleanup']['packet'])
    graph = GRAPH.read_text()
    offset = graph.index('{', graph.index('"DeliverRemote":'))
    line = graph[:offset].count('\n') + 1
    column = offset - graph.rfind('\n', 0, offset)
    timer = reports['timer']['observations']
    return {
        'chat': {**op, 'document': relative(GRAPH), 'line': line, 'column': column,
                 'rustBinding': 'crate::workflows::send::operations::SendView::remote'},
        'ack': dict(source=callback['source'], peer=callback['peer'], workflow=None,
                    route='probe.notify', packetSha256=digest(notification)),
        **{name: probe_identity(callback, name) for name in PROBES},
        'once': dict(source=timer[0]['source'], workflow=None, method='timer_once',
                     document=relative(TIMERS)),
        'serial': dict(source=timer[5]['source'], peer=timer[5]['peer'], workflow=None,
                       method='timer_serial_with_trap_after_await', document=relative(TIMERS)),
    }


def check_step(reports, step, values, row):
    expected = visible(step, values)
    bind_inputs(step, expected, reports)
    same(row['step'], step, 'fixture step')
    same(sorted(row), sorted(['step', *expected]), f'{step} fields')
    for field, value in expected.items():
        same(row[field], value, f'{step}.{field}')
    return expected


def compare(reports, fixture):
    observations = [row for name in SCENARIOS for row in reports[name]['observations']]
    same([step for step, _ in fixture], list(FIXTURE), 'model checkpoints')
    previous, compared = {}, []
    for (step, values), row in zip(fixture, observations, strict=True):
        expected = check_step(reports, step, values, row)
        scenario = ('chat' if step in CHAT else 'ack' if step in ACK else
                    PROBE_ID[step] if step in PROBE_ID else 'once' if step in TIMER[:5] else 'serial')
        if not compared or scenario != compared[-1]['identity']:
            previous = {}
        changed = {k: v for k, v in expected.items() if k not in previous or v != previous[k]}
        compared.append(dict(step=step, hostAction=HOST[step], identity=scenario,
                             observed=expected, changed=changed))
        previous = expected
    return compared


def reduction(traces, fixture):
    """TLC breadth-first search in Reduce may omit actions, never transition guards."""
    full, small = traces['BlindRetry'], traces['Reduce']
    same([step for step, _ in full], list(CONTROL), 'full blind retry')
    same([step for step, _ in small], list(CHAT[:4]), 'minimal guarded blind retry')
    for history in (full, small):
        previous = visible(*history[-2])
        fault = visible(*history[-1])
        require(previous['uncertain'] and previous['phase'] == 'blocked' and previous['effects'] == 1
                and previous['attempts'] == 1 and fault['attempts'] == 2 and fault['phase'] == 'calling',
                'reduction changed the violated retry property')
    same(small[:-1], fixture[:3], 'reduced prefix differs from installed scenario')
    return dict(property='NoBlindRetry', identity='chat',
                full=[dict(step=s, model=visible(s, v)) for s, v in full],
                reduced=[dict(step=s, model=visible(s, v)) for s, v in small],
                installedStep='retryDenied', installedError='UnsafeRetry',
                divergence='The mutant clears uncertainty before the retry gate.')


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f'duplicate JSON key {key}')
        result[key] = value
    return result


def run(paths, jar, output):
    sources = audit_source()
    pin = tomllib.loads(tlc.MANIFEST.read_text())['jar_sha256']
    require(digest(jar.read_bytes()) == pin, 'TLC jar digest mismatch')
    records = {name: path.read_bytes() for name, path in paths.items()}
    reports = {name: json.loads(data, object_pairs_hook=unique) for name, data in records.items()}
    validate_reports(reports)
    output.mkdir(parents=True, exist_ok=False)
    (output / 'executions').mkdir()
    for name in SCENARIOS:
        (output / 'executions' / f'{name}.json').write_bytes(records[name])
    results, traces = check_model(jar, output)
    steps = compare(reports, traces['Fixture'])
    reduced = reduction(traces, traces['Fixture'])
    require(audit_source() == sources and digest(jar.read_bytes()) == pin
            and all(path.read_bytes() == records[k] for k, path in paths.items()),
            'source, TLC tool or execution report changed during replay')
    report = dict(
        schema='cdk-rsx-delivery-replay-v1', status='PASS',
        scope='Finite checkpoint agreement with installed executions. No Rust or Wasm refinement claim.',
        model=dict(jarSha256=pin, sourceSha256=sources, checks=results),
        executions={name: dict(path=f'executions/{name}.json', sha256=digest(records[name]),
                               runner=relative(RUNNERS[name])) for name in SCENARIOS},
        identities=identities(reports), checkpoints=steps, counterexample=reduced,
        refuted=dict(property='PermanentDedup', identity='chat', step='redelivered',
                     reason='After eviction a new execution using the old nonce produced a second effect.'),
        hostCannotForce=[
            'Clearing uncertainty to admit a second attempt on the same blocked key.',
            'The relative order of peer dispatch and sender cleanup inside one PocketIC round.',
            'A particular SYS_UNKNOWN timeout, pre-dispatch failure, or cleanup trap.',
        ])
    (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
    return report


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    if sys.argv[1:2] == ['preflight']:
        parser.add_argument('binary', type=Path)
        try:
            preflight(parser.parse_args(sys.argv[2:]).binary.resolve(strict=True))
        except (ValueError, OSError, subprocess.SubprocessError) as error:
            parser.exit(1, f'Delivery replay refused: {error}. Check POCKET_IC_BIN and POCKET_IC_LIBRARY_PATH.\n')
        parser.exit()
    for key in (*SCENARIOS, 'jar', 'output'):
        parser.add_argument(f'--{key}', type=Path, required=True)
    args = parser.parse_args()
    try:
        row = run({k: getattr(args, k).resolve() for k in SCENARIOS}, args.jar.resolve(), args.output.resolve())
        print(f'{len(row["checkpoints"])} installed checkpoints agree. '
              f'Blind retry reduced from {len(CONTROL)} to {len(row["counterexample"]["reduced"])} actions. '
              'Permanent deduplication refuted after receipt eviction.')
    except (ValueError, KeyError, TypeError, IndexError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Delivery replay refused: {error}. See {args.output}\n')
