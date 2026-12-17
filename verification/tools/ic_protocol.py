#!/usr/bin/env python3
"""Check bounded IC execution rules, delivery, native callback and lane accounting."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

import async_delivery as tlc
import tlc_result

ROOT = Path(__file__).resolve().parents[2]
PROOFS = ROOT / 'verification/proofs/ic-protocol'
MANIFEST = Path(__file__).with_suffix('.toml')
# Refresh only after reviewing the rule ranges, source correspondence and model.
REVIEWED = '8218e97324d956b04a8d46e06006642de721abf7c69f32fd5de402a37583d987'
MODULES = ('CallTurns', 'DeliveryCluster', 'NativeCallbacks', 'PriorityAcks')
TEMPORAL = {'AvailableProgress': None, 'SkippedDrain': 'SkippedDrain'}
MUTANTS = {
    'CallTurns': dict(LeakLoan='NoEscapedLoan', ReadyCommits='LocalAtomicity',
                      RollbackError='LocalAtomicity', CallbackOnRefusal='LocalAtomicity',
                      LeakedDispatch='LocalAtomicity', SecondCallback='OneResponse',
                      CleanupReadsTrap='CallbackIsolation', TopUpRunsCode='TimerRecovery',
                      FreeHook='TimerRecovery', RewindPeer='PeerCommit',
                      RedeliverLate='OneResponse', CleanupOnSkip='CallbackIsolation'),
    'DeliveryCluster': dict(Overbook='Accounting', EditRetry='ExactBytes',
                            LeakBatchLoan='ScopeClosed', ForgetPrefix='OrderedOnce',
                            KeepTrappedAck='AckRetained', CrossRoute='Ownership',
                            FreeOnDeadline='Accounting', UnsafeUpgrade='SafeUpgrade',
                            ForgetWatch='SafeUpgrade', CommitFailedUpgrade='SafeUpgrade'),
    'NativeCallbacks': dict(OverwriteWinner='OneWinner', UndoLosingMapper='MapperCommit',
                            Impure='MapperCommit', CommitTrappedMapper='OneWinner',
                            ExitOnSkip='PhysicalSlots', ResolveReleases='PhysicalSlots',
                            LogicalKeep='KeepGate', LogicalCapacity='PhysicalSlots',
                            RetrySkipped='AttemptLimit'),
    'PriorityAcks': dict(ReplaceBytes='SavedBytes', RewindCursor='LaneEffects',
                         ApplyDuplicate='LaneEffects', WholeFlight='LanePrefixes',
                         MixLanes='LanePrefixes', CommitAckOnTrap='LanePrefixes',
                         LeakOnLoss='OneExchange'),
}
require = tlc.require
digest = tlc.digest


def inputs():
    # The reference Chat mapping is optional in a standalone proof package.
    example = tomllib.loads(MANIFEST.read_text())['example']
    return [Path(__file__), Path(tlc.__file__), tlc.RESULTS, MANIFEST, PROOFS / 'ICRules.tla',
            *(PROOFS / f'{module}.{suffix}' for module in MODULES for suffix in ('cfg', 'tla')),
            *(ROOT / example[k] for k in ('file', 'binding') if (ROOT / example[k]).is_file())]


def witnesses(body):
    return re.findall(r'^(Never\w+) ==', body.decode(), re.M)


def variables(body):
    return set(re.findall(r'\w+', body.decode().split('VARIABLES', 1)[1].split('vars ==', 1)[0]))


def verify_spec(spec, directory, label='specification'):
    for name, expected in spec['sha256'].items():
        require(digest((directory / name).read_bytes()) == expected,
                f'IC {label} bytes differ for {name}')


def audit_source():
    data = MANIFEST.read_bytes()
    require(digest(data) == REVIEWED, 'Review and pin the IC protocol manifest')
    manifest = tomllib.loads(data.decode())
    files = {path.name: path.read_bytes() for path in inputs() if path.parent == PROOFS}
    require({p.name for p in PROOFS.iterdir() if p.suffix in ('.cfg', '.tla')} == set(files)
            and {n: digest(b) for n, b in files.items()} == manifest['files'],
            'IC model or configuration inventory or hashes changed')
    example = manifest['example']
    for key, sha in [('file', 'sha256'), ('binding', 'bindingSha256')]:
        path = ROOT / example[key]
        if path.is_file():
            require(digest(path.read_bytes()) == example[sha], f'Chat {key} correspondence changed')
    if (ROOT / example['file']).is_file():
        doc = json.loads((ROOT / example['file']).read_bytes())
        require(doc['Workflow']['Id'] == example['workflow']
                and doc['States']['DeliverRemote']['Operation'] == example['operation'],
                'Missing Chat remote operation')
    for module in MODULES:
        cfg = files[module + '.cfg'].decode().split()
        body = files[module + '.tla']
        require(cfg[:2] == ['SPECIFICATION', 'Spec'] and '"None"' in cfg,
                f'{module}: expected unmutated safety configuration')
        for bug, prop in MUTANTS[module].items():
            require(prop in cfg and f'"{bug}"' in body.decode(), f'{module}: missing control {bug}')
    for name, rule in manifest['rules'].items():
        reference = rule.get('source', 'spec')
        require(reference in ('spec', 'replica'), f'{name}: unknown IC source')
        modules = [m for m in MODULES if rule['witness'] in witnesses(files[m + '.tla'])]
        require(len(modules) == 1, f'{name}: missing or ambiguous witness')
        body = files[modules[0] + '.tla']
        first, last = rule['lines']
        require(0 < first <= last and rule['file'] in manifest[reference]['sha256']
                and rule['invariant'] in files[modules[0] + '.cfg'].decode().split()
                and set(rule['fields']) <= variables(body)
                and re.search(rf'^{rule["action"]}\b', body.decode(), re.M),
                f'{name}: broken rule correspondence')
    return files, manifest


def cases(files):
    for module in MODULES:
        cfg = files[module + '.cfg'].decode()
        tight = cfg.replace('Capacity = 4', 'Capacity = 2')
        yield module + 'Safety', module, cfg, None
        if module == 'DeliveryCluster':
            yield 'ContentionSafety', module, tight, None
        for name in witnesses(files[module + '.tla']):
            base = tight if name == 'NeverContended' else cfg
            yield name, module, base + f'  {name}\n', name
        for name, prop in MUTANTS[module].items():
            base = tight if name == 'Overbook' else cfg
            yield name, module, base.replace('"None"', f'"{name}"'), prop
        if module == 'NativeCallbacks':
            for name, expected in TEMPORAL.items():
                fair = cfg.replace('SPECIFICATION Spec', 'SPECIFICATION FairSpec')
                yield name, module, fair + f'PROPERTY {name}\n', expected


# TLC 1.7.4 prints the finite values used here as simple scalars and tuples.
# Reject other trace shapes instead of filling missing state from the model.
STATE = re.compile(r'^State (\d+): <(Initial predicate|(\w+) line (\d+), col \d+ '
                   r'to line \d+, col \d+ of module (\w+))>$', re.M)
ASSIGN = re.compile(r'^/\\ (\w+) = ', re.M)


def decode_state(block, names):
    fields = ASSIGN.split(block.strip())
    require(not fields[0] and len(fields) == 1 + 2 * len(names)
            and set(fields[1::2]) == names, 'Unexpected or missing state variables')
    state = {}
    for key, value in zip(fields[1::2], fields[2::2]):
        value = value.strip().replace('<<', '[').replace('>>', ']')
        state[key] = json.loads(value.replace('TRUE', 'true').replace('FALSE', 'false'))
    return state


def changed_index(old, new):
    changed = [i for i, (a, b) in enumerate(zip(old, new), 1) if a != b]
    require(len(changed) == 1, 'Expected exactly one affected key or peer')
    return changed[0]


def context(module, action, before, state):
    """Derive affected participants from the trace, including multi-frame batches."""
    actor, keys, result, fixture = 'sender', [], None, None
    if action == 'Init':
        return 'network', keys, result, fixture
    if module == 'NativeCallbacks':
        if action == 'PeerCommit':
            actor = 'peer-A'
        if action == 'SkipResponse':
            actor = 'IC'
        result = state['phase']
        if action in ('MapReply', 'Capture'):
            result = state['stage'][2]
        elif action in ('FinishCallback', 'SkipResponse', 'LateExit'):
            attempt = changed_index(before['net'], state['net'])
            result = state['net'][attempt - 1]
        elif action == 'ProbeKeep':
            result = 'allowed' if state['gate'][0] else 'denied'
        elif action == 'Compete':
            return actor, [2], state['other'], fixture
        return actor, [1], result, fixture
    if module == 'PriorityAcks':
        # Frame keys 1..3 are Control, 4..6 Interactive. Use positions
        # rather than payloads, which a negative control can corrupt.
        if action == 'Grow':
            return actor, [3, 6], 'appended', fixture
        packet = state['packet'] if action == 'Prepare' else before['packet']
        keys = [3 * lane + before['ack'][lane] + i + 1
                for lane, frames in enumerate(packet) for i in range(len(frames))]
        if action == 'Receive':
            actor = 'peer-A'
        return actor, keys, state['receipt'] if action == 'Receive' else state['ack'], fixture
    if module == 'CallTurns':
        if action in ('LateCommit', 'Peer', 'PeerSuspend', 'PeerCallbackTrap'):
            actor = 'peer-A'
        if action in ('Expire', 'ScheduleTimer', 'TopUp', 'SystemReject', 'SkipCallback'):
            actor = 'IC'
        if state['path'] != 'timer':
            keys = [1]
        result = {'Entry': state['path'], 'Handle': state['phase'], 'Peer': state['response'],
                  'Expire': state['response'], 'LateCommit': state['response'],
                  'SystemReject': state['response']}.get(action)
        if action in ('PeerSuspend', 'PeerCallbackTrap'):
            result = state['peer']
        if action == 'SkipCallback':
            result = state['phase']
        timer = 'tests/pocketic/lifecycle/timer-recovery.mjs#observations.'
        if action == 'DeclineSelfCall':
            fixture = timer + 'declined'
        elif action == 'TopUp' and before['phase'] == 'backoff':
            fixture = timer + 'funded'
        elif action == 'TimerCallback':
            fixture = timer + ('serialTrap' if state['started'] == 1 else 'serialResume')
        return actor, keys, result, fixture
    if action in ('Admit', 'Deadline', 'Complete', 'Apply', 'QueueReply'):
        field = {'Apply': 'effects', 'QueueReply': 'inbox'}.get(action, 'jobs')
        key = changed_index(before[field], state[field])
        keys = [key]
        if action == 'Apply':
            actor = 'peer-B' if key == 3 else 'peer-A'
        result = state['jobs'][key - 1]
    elif action in ('Launch', 'Accept', 'Finish', 'RetryTick'):
        field = {'Accept': 'received', 'RetryTick': 'retry'}.get(action, 'flight')
        peer = changed_index(before[field], state[field])
        if action == 'Accept':
            actor = 'peer-A' if peer == 1 else 'peer-B'
        packet = state['packet'] if action == 'Launch' else before['packet']
        lane = (1, 2) if peer == 1 else (3,)
        keys = [i for i in lane if packet[i - 1] or (
            action == 'RetryTick' and i > state['ack'][peer - 1] and state['jobs'][i - 1] != 'new')]
        if action == 'Finish':
            retry = state['retry'][peer - 1]
            result = retry[0] if retry else 'ack'
            if (result == 'trap' and len(keys) == 1 and state['units'] == 0
                    and state['effects'][keys[0] - 1] == 1):
                fixture = 'tests/pocketic/callback-safety.mjs#observations.ackCleanup'
    else:
        require(action in ('Pause', 'Upgrade', 'Resume'), f'Unmapped action {action}')
        keys = [i for i, owner in enumerate(before['watches'], 1) if owner]
        result = state['gate']
    return actor, keys, result, fixture


def decode_trace(module, log, files, manifest):
    name = module + '.tla'
    body = files[name]
    declarations = {match[1]: body[:match.start()].count(b'\n') + 1 for match in
                    re.finditer(r'^(\w+)(?:\([^)]*\))? ==', body.decode(), re.M)}
    trace, previous = [], {}
    headers = list(STATE.finditer(log))
    require(len(headers) == len(re.findall(r'^State ', log, re.M)), 'Malformed TLC state header')
    for step, match in enumerate(headers, 1):
        action = match[3] or 'Init'
        require(int(match[1]) == step and action in declarations
                and ((step == 1 and action == 'Init') or
                     (step > 1 and match[5] == module and int(match[4]) == declarations[action] + 1)),
                'Trace action disagrees with pinned model location or state order')
        end = log.find('\n\n', match.end())
        require(end >= 0, 'Truncated TLC trace')
        state = decode_state(log[match.end():end], variables(body))
        actor, keys, result, fixture = context(module, action, previous, state)
        source = dict(module=module, file=f'verification/proofs/ic-protocol/{name}',
                      line=declarations[action], sha256=manifest['files'][name])
        example = manifest['example'] if module == 'DeliveryCluster' else None
        if example:
            source.update(example=example, pointer=example['pointer'])
        trace.append(dict(step=step, action=action, outcome=result, canister=actor,
                          workflow=example['workflow'] if example else None, operationKey=keys,
                          source=source, changed=sorted(k for k in state if previous.get(k) != state[k]),
                          observations=state, pocketIC=fixture))
        previous = state
    return trace


def check_trace(row, module, log, files, manifest):
    if row['case'] == 'SkippedDrain':
        # Require the actual permanent loss of a slot. An unfair trace
        # ignoring a still-runnable callback would not establish this.
        end = f"State {len(row['actions']) + 2}: Stuttering"
        require(log.splitlines().count(end) == 1, 'Expected one terminal stuttering step')
        log = log.replace(end, '')
    trace = decode_trace(module, log, files, manifest)
    actions = [step['action'] for step in trace[1:]]
    require(actions == row['actions'] and bool(trace) == bool(row['expectedViolation']),
            'Unexpected or incomplete trace')
    if row['case'] == 'SkippedDrain':
        final = trace[-1]['observations']
        require({'PeerCommit', 'SkipResponse', 'Deadline', 'Reconcile', 'Consume',
                 'ProbeKeep', 'Compete'} <= set(actions)
                and final['net'] == ['skipped', 'new'] and final['effects'] == 1
                and final['phase'] == 'done' and final['published'] == 77
                and final['logical'] == 0 and final['units'] == 2
                and final['gate'] == [False, 2] and final['other'] == 'queued',
                'Missing reconciled operation with a stranded physical slot')
    for name, rule in manifest['rules'].items():
        if rule['witness'] == row['case']:
            require(rule['action'] in actions, f'{name}: witness missed required action')
    return trace


def run(jar, output, spec_source=None, replica_source=None):
    files, manifest = audit_source()
    require(digest(jar.read_bytes()) == manifest['jar_sha256'], 'TLC jar digest mismatch')
    if spec_source:
        verify_spec(manifest['spec'], spec_source)
    if replica_source:
        verify_spec(manifest['replica'], replica_source, 'replica')
    output.mkdir(parents=True, exist_ok=False)
    results = []
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp)
        for name, data in files.items():
            (stage / name).write_bytes(data)
        for name, module, cfg, expected in cases(files):
            filename = name + '.cfg'
            (stage / filename).write_text(cfg)
            (output / filename).write_text(cfg)
            command = ['java', f'-Djava.io.tmpdir={stage}', '-XX:+UseParallelGC', '-Xmx512m',
                       '-cp', str(jar), 'tlc2.TLC', '-workers', '1', '-fp', '0', '-seed', '1',
                       '-metadir', str(stage / name), '-config', filename, module + '.tla']
            log = output / (name + '.txt')
            with log.open('w') as stream:
                proc = subprocess.run(command, cwd=stage, stdout=stream, stderr=subprocess.STDOUT,
                                      timeout=120)
            text = log.read_text()
            row = tlc_result.validate(name, expected, proc.returncode, text,
                                      temporal=name in TEMPORAL)
            trace = check_trace(row, module, text, files, manifest)
            outcome = 'checked' if not expected else 'witness' if name.startswith('Never') else 'expected counterexample'
            results.append({**row, 'module': module, 'outcome': outcome, 'trace': trace,
                            'configSha256': digest(cfg.encode()), 'logSha256': digest(log.read_bytes())})
            print(f"{name}: {outcome}, {row['distinctStates']} distinct states", flush=True)
    require(audit_source() == (files, manifest) and digest(jar.read_bytes()) == manifest['jar_sha256'],
            'Model or tool changed during execution')
    if spec_source:
        verify_spec(manifest['spec'], spec_source)
    if replica_source:
        verify_spec(manifest['replica'], replica_source, 'replica')
    example = manifest['example']
    summary = dict(schema=1, scope='finite protocol models only', jarSha256=manifest['jar_sha256'],
                   pocketICScope='fixture observation references only, no execution or schedule equivalence',
                   spec=manifest['spec'], specBytesVerified=bool(spec_source),
                   replica=manifest['replica'], replicaBytesVerified=bool(replica_source),
                   exampleFilesVerified=all((ROOT / example[k]).is_file() for k in ('file', 'binding')),
                   sourceSha256=manifest['files'], rules=manifest['rules'],
                   manifestSha256=REVIEWED, results=results)
    (output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--spec-source', type=Path, help='Local directory containing the pinned Markdown files')
    parser.add_argument('--replica-source', type=Path, help='Local IC tree with the audited source bytes')
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve(), args.spec_source, args.replica_source)
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'IC protocol check refused: {error}. See {args.output}\n')
