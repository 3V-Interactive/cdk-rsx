#!/usr/bin/env python3
"""Exercise the CLI's bundled TLA+ kit and generated Rechain app offline."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[2]
SDK = ROOT / 'cdk-rsx'


def require(ok, message):
    if not ok:
        raise ValueError(message)


def local_dependencies(app):
    # Keep the generated version constraints. Resolve only the app's slice of
    # the SDK lockfile, using the same offline Cargo seed as the CLI build.
    manifest = app / 'Cargo.toml'
    deps = tomllib.loads(manifest.read_text())['dependencies']
    patches = {name: SDK / 'crates' / name for name in deps if name.startswith('cdk-rsx')}
    patches['ic-certification'] = SDK / 'vendor/ic-certification'
    with manifest.open('a') as stream:
        print('\n[patch.crates-io]', file=stream)
        for name, path in patches.items():
            print(f'{name} = {{ path = {json.dumps(str(path))} }}', file=stream)
    shutil.copyfile(SDK / 'Cargo.lock', app / 'Cargo.lock')
    metadata = subprocess.check_output(['cargo', 'metadata', '--offline', '--format-version', '1'],
                                       cwd=app)
    for package in json.loads(metadata)['packages']:
        if package['name'] in patches:
            require(Path(package['manifest_path']).parent == patches[package['name']],
                    f"Expected a local dependency for {package['name']}")


def edge_replay(cli, jar, out):
    # Two distinct operations reach the same end state. Its self-loop and
    # both incoming transitions must survive a typed export.
    folder = out / 'replay'
    folder.mkdir()
    (folder / 'Rules.tla').write_text(r"""---- MODULE Rules ----
EXTENDS Naturals
VARIABLE number
Init == number = 0
Left == number = 0 /\ number' = 1
Right == number = 0 /\ number' = 1
Done == number = 1 /\ UNCHANGED number
Next == Left \/ Right \/ Done
Small == number \in 0..1
NeverDone == number # 1
====
""")
    (folder / 'Design.tla').write_text("""---- MODULE Design ----
EXTENDS Rules
Show == [before |-> number, reply |-> <<number', "ok">>, changed |-> number # number']
Unsupported == {number, number'}
====
""")
    (folder / 'Design.cfg').write_text('INIT Init NEXT Next INVARIANT Small\n')
    command = [cli, 'model', 'check', '--target', 'portable', '--model', 'Design.tla',
               '--module', 'Rules.tla', '--tlc-jar', jar]
    good = folder / 'good'
    subprocess.run([*command, '--witness', 'NeverDone', '--edges', 'Show', '--out-dir', good],
                   cwd=folder, check=True)
    report = json.loads((good / 'summary.json').read_text())
    replay = report['edges']
    data = (good / 'edges.ndjson').read_bytes()
    require(report['importable'] is False and 'Rules' in report['loadedModules']
            and report['stagedModules'].count('Rules') == 1
            and [case['outcome'] for case in report['results']] == ['bounded', 'witness']
            and replay['sha256'] == hashlib.sha256(data).hexdigest()
            and replay['operator'] == 'Show' and replay['file'] == 'edges.ndjson'
            and (replay['rows'], replay['initialRows'], replay['transitions'], replay['distinctStates'])
            == (4, 1, 3, 2), 'Incorrect replay identity or coverage')
    first, *steps = map(json.loads, data.splitlines())
    require(first == {'from': None, 'to': 0, 'action': 'Init', 'observation': None}
            and sorted(step['action'] for step in steps) == ['Done', 'Left', 'Right'],
            f'Lost parallel edges or self-loop in {data}')
    for step in steps:
        before = int(step['action'] == 'Done')
        require(step['from'] == before and step['to'] == 1
                and step['observation'] == dict(before=before, reply=[1, 'ok'], changed=not before)
                and isinstance(step['observation']['changed'], bool), f'Wrong observation in {step}')
    bad = folder / 'bad'
    failure = subprocess.run([*command, '--edges', 'Unsupported', '--out-dir', bad],
                             cwd=folder, text=True, capture_output=True)
    require(failure.returncode != 0 and 'Unsupported projection value' in failure.stderr
            and not (bad / 'summary.json').exists() and not (bad / 'edges.ndjson').exists(),
            f'Unsupported observation published a replay or lost its diagnostic: {failure.stderr}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cli', type=Path, required=True)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    cli, jar, out = args.cli.resolve(), args.jar.resolve(), args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    os.environ['CARGO_NET_OFFLINE'] = 'true'
    os.environ['RUSTUP_AUTO_INSTALL'] = '0'

    def design(cwd, model, witness, imports=(), *, target='ic'):
        result = out / f'{target}-{Path(model).stem}'
        subprocess.run([cli, 'model', 'check', '--target', target, '--model', model, '--witness', witness,
                        '--tlc-jar', jar, '--out-dir', result], cwd=cwd, check=True)
        report = json.loads((result / 'summary.json').read_text())
        cases = [(row['case'], row['outcome']) for row in report['results']]
        require(report['importable'] is False and report['target'] == target
                and set(imports) <= set(report['loadedModules'])
                and cases == [('Safety', 'bounded'), (witness, 'witness')],
                f'Expected bounded safety and a reachable witness in {result}')

    def compare(cwd, name, model, inputs, command, *, status='bounded', required=(), min_states=None,
                target='ic'):
        destination = out / name
        flags = [arg for path in inputs for arg in ('--input', path)]
        flags += [arg for kind in required for arg in ('--require-outcome', kind)]
        if min_states is not None:
            flags += ['--min-states', str(min_states)]
        if status != 'bounded':
            print(f'Expecting {status} for {name}', flush=True)
        run = subprocess.run([cli, 'model', 'compare', '--target', target, '--model', model, '--tlc-jar', jar,
                              '--out-dir', destination, *flags, '--', *command], cwd=cwd)
        report = json.loads((destination / 'report.json').read_text())
        require(report['final'] is True and report['status'] == status
                and report['importable'] is False and report['target'] == target
                and (run.returncode == 0) == (status == 'bounded'),
                f'Expected {status} in {destination}')
        if status == 'bounded':
            require(report['requiredOutcomes'] == list(required), 'Required outcomes changed')
            require(report['minStates'] == (min_states or 2), 'State coverage requirement changed')
            for path in inputs:
                digest = hashlib.sha256((cwd / path).read_bytes()).hexdigest()
                require(report['files'][str(cwd / path)] == digest,
                        f'Missing or stale input digest for {path}')
        return report

    catalog = json.loads(subprocess.check_output([cli, 'model', 'targets', '--json'], cwd=out))
    targets = {target['id']: target for target in catalog['targets']}
    require(catalog['default'] == 'ic' and targets['ic']['installed'] and 'icrc' in targets['ic']['standards']
            and not targets['portable']['installed'] and 'icrc' not in targets['portable']['standards'],
            'Incorrect proof target capabilities')
    # Exercise exactly the command advertised for each starter, including
    # targets added by a catalog change. Also cover the implicit default.
    for name, spec in targets.items():
        folder = 'starter-' + name
        flags = [] if name == catalog['default'] else ['--target', name]
        subprocess.run([cli, 'model', 'init', folder, *flags], cwd=out, check=True)
        model = Path(folder) / Path(spec['starter'][0]).name
        design(out, model, spec['witness'], target=name)
    subprocess.run([cli, 'model', 'export', 'portable', '--target', 'portable'], cwd=out, check=True)
    portable = out / 'portable/verification'
    edge_replay(cli, jar, out)
    subprocess.run(['node', ROOT / 'tests/verification/edge-path.mjs', portable / 'tools/edge-path.mjs'],
                   cwd=out / 'replay', check=True)
    require((portable / 'contracts/selected-target.txt').read_bytes() == b'portable\n'
            and not (portable / 'targets/ic').exists() and not (portable / 'tools/async_delivery.py').exists()
            and not list(portable.rglob('IC*.tla')), 'Portable export includes platform assumptions')
    subprocess.run(['python3', '-EB', portable / 'tools/app_kit.py', '--jar', jar,
                    '--output', out / 'standalone'], cwd=out, check=True)
    report = json.loads((out / 'standalone/summary.json').read_text())
    # Each of the seven (last, count) pairs is reachable with either
    # value of the last-refusal flag. GraphProject omits that flag.
    require(report['target'] == 'portable' and report['module'] == 'Notices'
            and report['results'][0]['outcome'] == 'bounded'
            and report['results'][0]['distinctStates'] == 14
            and report['results'][1]['outcome'] == 'witness', 'Portable export cannot run on its own')
    # These three mistakes all used to report only an empty state search.
    # Exercise the exported runner, including errors in a sibling module.
    broken = out / 'broken'
    broken.mkdir()
    (broken / 'Example.cfg').write_text('INIT Init\nNEXT Next\nINVARIANT Small\n')
    (broken / 'Example.tla').write_text('---- MODULE Example ----\nEXTENDS Rules\n====\n')
    for case, initial, rule, diagnostic, location in (
        ('parse', '0', r'x <= 2 * 3 \div 2', 'Precedence conflict', 'line 6,'),
        ('semantic', '0', 'missing(x)', 'Unknown operator', 'line 6,'),
        ('evaluation', 'x + 1', 'x < 2', 'identifier x', 'line 4,'),
    ):
        (broken / 'Rules.tla').write_text(
            '---- MODULE Rules ----\nEXTENDS Naturals\nVARIABLE x\n'
            f"Init == x = {initial}\nNext == x' = 1 - x\nSmall == {rule}\n====\n")
        dest = out / case
        failure = subprocess.run([cli, 'model', 'check', '--model', 'Example.tla',
                                  '--tlc-jar', jar, '--out-dir', dest],
                                 cwd=broken, text=True, capture_output=True)
        require(failure.returncode != 0 and not (dest / 'summary.json').exists()
                and diagnostic in (dest / 'Safety.log').read_text()
                and all(part in failure.stderr for part in
                        ('Safety.log', diagnostic, location, 'module Rules')),
                f'Missing {case} diagnostic or accepted invalid design: {failure.stderr}')
    subprocess.run([cli, 'model', 'export', 'sdk'], cwd=out, check=True)
    # An IC service example depends on libraries outside the portable kit.
    invalid = out / 'incompatible'
    query = 'sdk/verification/targets/ic/examples/QueryDesk.tla'
    check = subprocess.run([cli, 'model', 'check', '--target', 'portable', '--model', query,
                            '--tlc-jar', jar, '--out-dir', invalid], cwd=out, capture_output=True)
    require(check.returncode != 0 and not (invalid / 'summary.json').exists()
            and 'ICQuery' in (invalid / 'Safety.log').read_text(), 'Expected a missing ICQuery dependency')
    for model, witness, imports in (
        ('StopDuringHttp', 'NeverTrapStop', ['ICManagement', 'ICHttpOutcall', 'ICRules']),
        ('GatewayDesk', 'NeverAfterConfirmation', ['ICHttpGateway']),
        ('ContextDesk', 'NeverLateWrite', ['ICContext', 'ICCycles', 'ICRules']),
        ('ApiDesk', 'NeverTransform', ['ICSystemAPI']),
        ('BuilderDesk', 'NeverBusy', ['ICCallBuilder', 'ICSystemAPI', 'ICContext']),
        ('UpgradeDesk', 'NeverLate', ['ICInstall', 'ICManagement']),
        ('QueryDesk', 'NeverBounded', ['ICQuery', 'ICCycles', 'ICRules']),
        ('SnapshotDesk', 'NeverReplay', ['ICSnapshot', 'ICManagement']),
        ('ImageDesk', 'NeverPartial', ['ICImageTransfer', 'ICSnapshot', 'ICStable', 'ICChunks']),
        ('FleetDesk', 'NeverBusy', ['ICObservations', 'ICManagement']),
        ('ClockDesk', 'NeverLate', ['ICClock']),
    ):
        design(out, f'sdk/verification/targets/ic/examples/{model}.tla', witness, imports)
    subprocess.run([cli, 'new', 'road', '--example', 'rechain'], cwd=out, check=True)
    app = out / 'road'
    for name in ('NoticeRules.tla', 'Notices.tla', 'Notices.cfg', 'notices.rs', 'reducer_graph.rs'):
        source = Path('verification/proofs/reducer-graph') / name
        require((app / 'proof' / name).read_bytes() == (out / 'sdk' / source).read_bytes()
                == (ROOT / source).read_bytes(), f'Stale packaged starter file {name}')
    design(app, 'proof/Notices.tla', 'NeverPublished')
    local_dependencies(app)
    subprocess.run(['cargo', 'test', '--offline', '--locked', '--lib', 'challenge_alternate_prefixes',
                    '--', '--ignored', '--nocapture'], cwd=app, check=True)
    inputs = ['src/notices/mod.rs', 'src/root/mod.rs', 'src/history.rs',
              'proof/notices.rs', 'proof/reducer_graph.rs', 'Cargo.lock']
    command = ['cargo', 'test', '--offline', '--locked', '--lib',
               'notice_correspondence', '--', '--ignored']
    result = compare(app, 'matching', 'proof/NoticeRules.tla', inputs, command,
                     required=['refusal'], min_states=7)
    require((result['states'], result['actions'], result['transitions']) == (7, 24, 168)
            and result['outcomes'] == {'commit': 14, 'refusal': 154}, 'Notice coverage changed')

    wrapper = 'proof/AppRules.tla'
    (app / wrapper).write_text('---- MODULE AppRules ----\nEXTENDS NoticeRules\n====\n')
    portable = compare(app, 'portable-match', wrapper, inputs, command,
                       required=['refusal'], min_states=7, target='portable')
    require({'AppRules', 'NoticeRules'} <= set(portable['loadedModules'])
            and 'Notices' in portable['stagedModules']
            and 'Notices' not in portable['loadedModules']
            and str(app / 'proof/NoticeRules.tla') in portable['files']
            and all(portable[k] == result[k] for k in ('graphSha256', 'transitions', 'outcomes')),
            'Host-independent reducer graph changed across targets')

    # The serial stays the same on replay, but the mutant appends a second record.
    mutated = shutil.copytree(app, out / 'road-mutant', ignore=shutil.ignore_patterns('target'))
    reducer = mutated / inputs[0]
    original = reducer.read_text()
    guard = 'action.number <= state.last_number'
    require(original.count(guard) == 1, 'Expected one duplicate notice guard')
    reducer.write_text(original.replace(guard, 'action.number < state.last_number'))
    bad = compare(mutated, 'mutant', 'proof/NoticeRules.tla', inputs, command,
                  status='refuted', required=['refusal'], min_states=7)
    require(bad['counterexample'] == {
        'prefix': [[1, 0]], 'before': [1, 1], 'action': [1, 0],
        'expected': {'kind': 'refusal', 'reply': [2], 'after': [1, 1]},
        'observed': {'kind': 'commit', 'reply': [1], 'after': [1, 2]},
    }, 'Expected the duplicate notice counterexample')

    # An app can supply its own native driver and an infallible action domain.
    (out / 'Toggle.tla').write_text(r"""-------------------- MODULE Toggle --------------------
EXTENDS Naturals
GraphInitial == 0
GraphActions == {1}
GraphLabel(a) == <<a>>
GraphProject(s) == <<s>>
GraphInvariant(s) == s \in 0..1
GraphResult(r) == <<>>
GraphStep(s, a) == [kind |-> "commit", state |-> 1-s]
======================================================
""")
    (out / 'toggle.rs').write_text("""#[allow(dead_code)]
mod graph {
    include!("sdk/verification/proofs/reducer-graph/reducer_graph.rs");
}
fn main() {
    let locked = std::env::args().nth(1).as_deref() == Some("locked");
    graph::explore(|| 0, &[1], |a| vec![*a], |s| vec![*s], |s, _| {
        if locked { return (graph::Outcome::Refusal, vec![]); }
        *s = 1 - *s;
        (graph::Outcome::Commit, vec![])
    })
}
""")
    subprocess.run(['rustc', '--edition=2024', 'toggle.rs'], cwd=out, check=True)
    toggle = compare(out, 'toggle-match', 'Toggle.tla', ['toggle.rs'], ['./toggle'])
    require(toggle['outcomes'] == {'commit': 2}, 'Expected two infallible transitions')
    missing = compare(out, 'unreachable', 'Toggle.tla', ['toggle.rs'], ['./toggle'],
                      status='unresolved', required=['refusal'])
    require(missing['reason'] == "Unreachable required outcomes: ['refusal']",
            'Expected missing refusal')
    # A frozen account can deliberately refuse every update with no state change.
    locked = (out / 'Toggle.tla').read_text().replace('MODULE Toggle', 'MODULE Locked')
    (out / 'Locked.tla').write_text(locked.replace('"commit", state |-> 1-s', '"refusal", state |-> s'))
    command = ['./toggle', 'locked']
    compare(out, 'locked-default', 'Locked.tla', ['toggle.rs'], command, status='unresolved')
    refusal = compare(out, 'locked-match', 'Locked.tla', ['toggle.rs'], command,
                      min_states=1, required=['refusal'])
    require(refusal['outcomes'] == {'refusal': 1}, 'Expected a single refused update')
    print('CLI model starter passed, including duplicate replay and unreachable refusal controls.')


if __name__ == '__main__':
    main()
