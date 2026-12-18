#!/usr/bin/env python3
"""Check matched application edges against the exact inductive transition relation."""

import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import re
import subprocess
import sys

import app_kit
import induct
from induct import digest, require
import reducer_graph as rg


ROOT = Path(__file__).resolve().parents[2]
UNPINNED = object()


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f'Duplicate JSON key {key}')
        result[key] = value
    return result


def decode(data):
    return json.loads(data, object_pairs_hook=unique)


def same(left, right):
    # JSON coordinates distinguish 1, true and 1.0.
    return json.dumps(left, sort_keys=True) == json.dumps(right, sort_keys=True)


class Inputs:
    def __init__(self):
        self.hashes = {}

    def read(self, path, expected=UNPINNED):
        data = path.read_bytes()
        sha = digest(data)
        require(expected is UNPINNED or sha == expected, f'Stale digest for {path}')
        require(self.hashes.setdefault(path, sha) == sha, f'Input changed during check: {path}')
        return data

    def verify(self):
        for path in self.hashes:
            self.read(path)


def installed_trace(inputs, root, report, model):
    install = report['installation']
    records = {}
    for key in ('manifest', 'receipt', 'scenario', 'pocketIc'):
        record = install[key]
        path = Path(record['path'])
        require(path.is_absolute() and path.is_file(), f'Missing installed {key}')
        data = inputs.read(path, record['sha256'])
        require(type(record['bytes']) is int and len(data) == record['bytes'], f'Changed installed {key}')
        if key in ('manifest', 'receipt'):
            records[key] = decode(data)
    receipt = install['receipt']
    observed = records['receipt']
    require(receipt['path'] == str(root / 'installed-test.json')
            and report['files'][receipt['path']] == receipt['sha256']
            and observed['status'] == 'PASS' and observed['assertionsPassed'] is True
            and observed['phase'] == 'observation' and observed['comparison'] == 'not-run'
            and re.fullmatch('[0-9a-f]{64}', install['wasmSha256'])
            and observed['installedWasmSha256'] == install['wasmSha256'] == records['manifest']['wasmSha256'],
            'Incomplete installed evidence')
    trace = observed['graph']
    result = rg.compare_trace(model, trace, report['requiredOutcomes'])
    require(same(report['installed'], result), 'Installed census changed')
    return trace


def comparison(inputs, path, adapter, target):
    report = decode(inputs.read(path))
    installed = report['phase'] == 'installed'
    require(same(report['schema'], 1) and report['final'] is True and report['importable'] is False
            and report['status'] == 'bounded' and report['phase'] in ('native', 'installed')
            and report['target'] == target and report['native']['status'] == 'matched'
            and ('installed' in report) == ('installation' in report) == installed,
            'Expected a final matched comparison for the selected target')
    files = report['files']
    require(str(adapter) in files, 'Pin the adapter with --input during model compare')
    bundled = [Path(rg.__file__), rg.HELPER, rg.HERE / 'ReducerGraph.tla', *app_kit.inputs(target),
               *app_kit.standard_paths(report['standards'], target)]
    require(all(str(p.resolve().relative_to(ROOT)) in files for p in bundled),
            'Incomplete comparison inputs')
    _, jar = app_kit.audit_source(target)
    require(jar in files.values() and any(
        Path(name).is_absolute() and Path(name).name == report['module'] + '.tla' for name in files),
        'Missing pinned TLC jar or application model')
    for name, sha in files.items():
        location = ROOT / name
        require(str(location.resolve()) == str(location) and isinstance(sha, str),
                f'Invalid comparison input {name}')
        inputs.read(location, sha)

    root = path.parent
    directory = root / 'comparison' if installed else root
    model = rg.model_graph(inputs.read(directory / 'tlc.log').decode(),
                           report['requiredOutcomes'], report['minStates'])
    raw = inputs.read(directory / 'native.graph').decode()
    native, overflow = rg.native_graph(raw, raw.splitlines()[0].split('|')[2])
    rg.compare(model, native, overflow)
    edges = report['matchedEdges']
    require(same(edges['schema'], 1) and same(edges['initial'], model.initial)
            and same(report['loadedModules'], model.loaded_modules)
            and {report['module'], 'ReducerGraph'} <= set(model.loaded_modules)
            and ('installed' in edges) == installed and report['graphSha256'] == model.fingerprint()
            and same(report['transitions'], len(model.edges)) and same(report['actions'], len(model.actions))
            and same(report['states'], len(model.paths()))
            and same(report['outcomes'], Counter(edge.kind for edge in model.edges.values())),
            'Graph initial state, digest or census changed')

    def load(phase, expected):
        item = edges[phase]
        file = directory / f'{phase}.ndjson'
        require(item['file'] == str(file.relative_to(root)) and isinstance(item['sha256'], str),
                f'Unexpected {phase} observation file')
        data = inputs.read(file, item['sha256'])
        rows = [decode(line) for line in data.splitlines()]
        require(same(len(rows), item['rows']) and same(rows, expected),
                f'Missing, reordered or changed {phase} observations')
        return rows

    rows = [dict(before=s, action=a, kind=e.kind, reply=e.reply, after=e.after)
            for (s, a), e in sorted(model.edges.items())]
    phases = {'native': load('native', rows)}
    if installed:
        require(app_kit.target_spec(target)['installed'], 'Target does not support installed evidence')
        trace = installed_trace(inputs, root, report, model)
        previous = trace['initial']
        rows = []
        for step in trace['steps']:
            rows.append(dict(before=previous, **step))
            previous = step['after']
        phases['installed'] = load('installed', rows)
    return report, phases


def induction(inputs, path, target, boundary, out):
    proof = decode(inputs.read(path))
    require(proof['status'] == 'inductive' and proof['importable'] is False,
            'Expected a successful inductive result')
    if target != proof['target']:
        require(target == 'ic' and proof['target'] == 'portable' and boundary and boundary.strip(),
                'Use --boundary to explain the IC projection into a portable induction')
    require(proof['solver'] == induct.identity(), 'Induction solver changed')
    inputs.read(Path(induct.__file__), proof['runnerSha256'])
    sources = {Path(item['path']): inputs.read(Path(item['path']), item['sha256'])
               for item in proof['inputs']}
    composition = induct.Composition(**proof['composition'])
    source = induct.definitions(sources, induct.cover_goals(proof['covers']), composition)
    for result in proof['results']:
        for evidence in (result, result.get('witness', {})):
            for kind in ('query', 'log', 'values'):
                if kind in evidence:
                    inputs.read(path.parent / evidence[kind], evidence[kind + 'Sha256'])

    # Rebuild every obligation and run it again. A modified composition or
    # a fabricated successful log cannot turn a failed induction into evidence.
    *modules, model = sources
    fresh = induct.run(model, modules, proof['covers'], out / 'induction', composition)
    require(fresh['status'] == 'inductive', f'Induction replay failed: {fresh.get("error", fresh["status"])}')
    require(same(fresh, dict(proof, target=target)), 'Induction result or evidence differs on replay')
    return proof, composition, source


# Run the trusted projection outside the verifier process. The runner owns
# row enumeration and checks that even an in-place mutation cannot change it.
DRIVER = """
import json, runpy, sys
from pathlib import Path
sys.path.insert(0, str(Path(sys.argv[1]).parent))
module = runpy.run_path(sys.argv[1])
rows = json.load(sys.stdin)
mapped = [dict(row=row, mapping=module['project'](row)) for row in rows]
json.dump(dict(abstractions=module['ABSTRACTIONS'], mapped=mapped), sys.stdout, allow_nan=False)
"""


def label(value):
    return isinstance(value, str) and bool(value.strip())


def project(adapter, rows):
    process = subprocess.run([sys.executable, '-B', '-E', '-s', '-c', DRIVER, str(adapter)],
                             input=json.dumps(rows), text=True, capture_output=True, timeout=60)
    require(process.returncode == 0, f'Adapter failed: {process.stderr[-2000:]}')
    data = decode(process.stdout)
    items = data['mapped']
    require(isinstance(data['abstractions'], list) and all(map(label, data['abstractions'])),
            'Declare ABSTRACTIONS as a list of omitted effects or fields')
    require(len(items) == len(rows) and same([item['row'] for item in items], rows),
            'Adapter changed, reordered or skipped observations')
    return data['abstractions'], {key(item['row']): item['mapping'] for item in items}


def key(row):
    return tuple(row['before']), tuple(row['action'])


def term(value):
    require(label(value), 'Expected an SMT-LIB term')
    parsed = list(induct.forms('(' + value + ')'))
    require(len(parsed) == 1 and len(parsed[0][0]) == 1, 'Expected exactly one SMT-LIB term')
    tokens = parsed[0][1][1:-1]
    require(all(not word.strip('|').startswith(induct.PREFIX) for word in tokens),
            'Reserved runner name in projection')
    return ' '.join(tokens)


def map_row(row, mapping, composition, states):
    require(isinstance(mapping, dict), 'Return a projection or an explicit exclusion')
    if 'exclude' in mapping:
        require(set(mapping) == {'exclude'} and label(mapping['exclude']), 'Expected an exclusion reason')
        return mapping
    required = {'projection', 'operation', 'actions', 'reply', 'before', 'after'}
    require(required <= mapping.keys() <= required | {'cases', 'stutter'}
            and label(mapping['projection']) and label(mapping['operation'])
            and isinstance(mapping['actions'], list), 'Malformed step projection')
    require(same(mapping['reply'], row['reply']), f'Wrong {row["kind"]} reply')
    actions = [term(a) for a in mapping['actions']]
    cases = mapping.get('cases', [None] * len(actions))
    require(isinstance(cases, list) and len(cases) == len(actions)
            and all(name is None or name in composition.cases for name in cases),
            'Cases must align with actions and name proved case predicates')
    if actions:
        require('stutter' not in mapping, 'Stuttering cannot have actions')
    else:
        require(label(mapping.get('stutter')) and row['before'] == row['after'],
                'Zero actions require unchanged state and a stutter reason')
    result = dict(mapping, actions=actions, cases=cases)
    for field in ('before', 'after'):
        state = tuple(row[field])
        value = result[field] = term(mapping[field])
        require(states.setdefault(state, value) == value, 'State splice in projection')
    return result


def select(phase, rows, mappings, states, composition, initial, entry, required):
    stats = dict(rows=len(rows), projections=Counter(), operations=Counter(), outcomes=Counter(),
                 exclusions=Counter(), stutters=Counter(), committedCases=Counter(), actions=0,
                 selectedCommits=0)
    selected = []
    ledger = []
    for index, row in enumerate(rows, 1):
        try:
            mapping = map_row(row, mappings[key(row)], composition, states)
        except (ValueError, KeyError) as error:
            raise ValueError(f'{phase} row {index}: {error}') from error
        item = dict(phase=phase, index=index, row=row, mapping=mapping)
        ledger.append(item)
        if 'exclude' in mapping:
            stats['exclusions'][mapping['exclude']] += 1
            continue
        selected.append(item)
        stats['projections'][mapping['projection']] += 1
        stats['operations'][mapping['operation']] += 1
        stats['outcomes'][row['kind']] += 1
        stats['actions'] += len(mapping['actions'])
        if 'stutter' in mapping:
            stats['stutters'][mapping['stutter']] += 1
        elif row['kind'] == 'commit':
            stats['selectedCommits'] += 1
            stats['committedCases'].update(name for name in mapping['cases'] if name)
    require(stats['selectedCommits'], f'{phase}: no selected commit with an action')
    missing = set(required) - stats['committedCases'].keys()
    require(not missing, f'{phase}: no committed action for required cases {sorted(missing)}')
    if phase == 'installed':
        first, last = selected[0]['index'], selected[-1]['index']
        require(last - first + 1 == len(selected), 'Gap in selected installed history')
        require(entry != 'initial' or first == 1, 'Installed setup requires --entry invariant')
        stats.update(first=first, last=last, entryState=selected[0]['row']['before'])
    elif entry == 'initial':
        successors = defaultdict(set)
        for item in selected:
            successors[tuple(item['row']['before'])].add(tuple(item['row']['after']))
        reached, pending = {tuple(initial)}, [tuple(initial)]
        while pending:
            for state in successors.get(pending.pop(), ()):
                if state not in reached:
                    reached.add(state)
                    pending.append(state)
        require(successors.keys() <= reached,
                'Selected graph disconnected from Initial, include setup or use --entry invariant')
    return stats, selected, ledger


def assertions(selected, composition, initial, entry):
    # All observations share the model's free constants. Repeated raw states
    # already have identical terms. Fresh middle states occur exactly between
    # adjacent subactions of a row and receive the same joint predicates.
    checked = set()
    for number, item in enumerate(selected):
        p = item['mapping']
        lines = []

        def state(value):
            if value not in checked:
                checked.add(value)
                for name in ('Invariant', *composition.components, 'Safety'):
                    lines.append(f'(assert ({name} {value}))')

        before = p['before']
        if entry == 'initial' and item['row']['before'] == initial:
            lines.append(f'(assert (Initial {before}))')
        state(before)
        for index, (action, case) in enumerate(zip(p['actions'], p['cases'])):
            if index + 1 == len(p['actions']):
                after = p['after']
            else:
                after = f'{induct.PREFIX}middle{number}_{index}'
                lines.append(f'(declare-const {after} State)')
            state(after)
            for name in ('Next', *composition.guarantees, case):
                if name:
                    lines.append(f'(assert ({name} {before} {action} {after}))')
            before = after
        yield '\n'.join(lines) + '\n'


def check_steps(solver, out, source, selected, assertions, result):
    checks = result['checks'] = []

    def compatible(count):
        query = source + ''.join(assertions[:count]) + '(check-sat)\n'
        text, evidence = induct.solve(solver, out, f'prefix-{count}', query)
        checks.append(dict(rows=count, answer=text.strip(), **evidence))
        require(text in ('sat\n', 'unsat\n'), f'Inconclusive Z3 result, see {evidence["log"]}')
        return text == 'sat\n'

    if compatible(len(selected)):
        return 'bounded'
    # Find the first incompatible extension. Installed rows precede the
    # remaining graph checks so a failing observed prefix is identifiable.
    low, high = 0, len(selected)
    while high > low + 1:
        middle = (low + high) // 2
        if compatible(middle):
            low = middle
        else:
            high = middle
    result['incompatiblePrefixEndsAt'] = selected[high - 1]
    return 'refuted'


def run(args, out, result):
    target = app_kit.target_name()
    inputs = Inputs()
    result.update(target=target, entry=args.entry, boundary=args.boundary, requiredCases=args.require_case,
                  runnerSha256=digest(inputs.read(Path(__file__))))
    comparison_path = args.comparison.resolve()
    induction_path = args.induction.resolve()
    adapter = args.adapter.resolve()
    report, phases = comparison(inputs, comparison_path, adapter, target)
    proof, composition, source = induction(inputs, induction_path, target, args.boundary, out)
    require(len(set(args.require_case)) == len(args.require_case)
            and set(args.require_case) <= set(composition.cases), 'Expected distinct proved --case names')
    initial = report['matchedEdges']['initial']
    result.update(comparisonSha256=inputs.hashes[comparison_path], graphSha256=report['graphSha256'],
                  matchedEdges=report['matchedEdges'], inductionSha256=inputs.hashes[induction_path],
                  inductionTarget=proof['target'], inductionInputs=proof['inputs'], solver=proof['solver'],
                  composition=proof['composition'], adapter=str(adapter), adapterSha256=inputs.hashes[adapter],
                  standards=report['standards'], phases={})
    if 'installed' in phases:
        result['installation'] = report['installation']
    try:
        result['abstractions'], mappings = project(adapter, phases['native'])
        states, selected = {}, []
        ledger = out / 'projection.ndjson'
        with ledger.open('x') as stream:
            for phase in ('installed', 'native'):
                if phase not in phases:
                    continue
                stats, items, records = select(phase, phases[phase], mappings, states, composition,
                                                initial, args.entry, args.require_case)
                result['phases'][phase] = stats
                selected.extend(items)
                for record in records:
                    stream.write(json.dumps(record) + '\n')
        result['projectionSha256'] = digest(inputs.read(ledger))
        blocks = list(assertions(selected, composition, initial, args.entry))
        return check_steps(proof['solver'], out, source, selected, blocks, result)
    finally:
        inputs.verify()
        require(target == app_kit.target_name() and proof['solver'] == induct.identity(),
                'Target or solver changed during check')


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    for name in ('comparison', 'induction', 'adapter', 'out-dir'):
        parser.add_argument('--' + name, required=True, type=Path)
    parser.add_argument('--entry', choices=['initial', 'invariant'], default='initial')
    parser.add_argument('--boundary')
    parser.add_argument('--require-case', action='append', default=[])
    args = parser.parse_args()
    result = dict(schema=1, final=True, importable=False, status='unresolved',
                  scope='Compatibility of selected observations with the proved relation. '
                        'Trusted comparison, adapter and abstraction. No universal implementation claim.')
    out = args.out_dir.resolve()
    try:
        out.mkdir(parents=True, exist_ok=False)
    except OSError as error:
        parser.error(f'Use a fresh --out-dir: {error}')
    try:
        result['status'] = run(args, out, result)
    except (ValueError, KeyError, TypeError, IndexError, OSError, subprocess.SubprocessError) as error:
        result.pop('incompatiblePrefixEndsAt', None)
        result['reason'] = str(error)
    path = out / 'result.json'
    path.write_text(json.dumps(result, indent=2) + '\n')
    print(f'Step compatibility {result["status"]}. See {path}')
    if 'reason' in result:
        print(result['reason'], file=sys.stderr)
    return {'bounded': 0, 'refuted': 1, 'unresolved': 2}[result['status']]


if __name__ == '__main__':
    sys.exit(main())
