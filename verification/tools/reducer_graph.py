#!/usr/bin/env python3
"""Compare a finite TLC transition graph with freshly observed native reducer edges."""
import argparse
from collections import Counter, deque
from dataclasses import asdict, dataclass
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import subprocess
import sys

import app_kit
import tlc_result

PROOFS = Path(__file__).resolve().parents[1] / 'proofs'
HERE = PROOFS / 'reducer-graph'
HELPER = HERE / 'reducer_graph.rs'
KINDS = ('commit', 'refusal', 'trap', 'busy')
Vector = tuple[int, ...]


def require(ok, message):
    if not ok:
        raise ValueError(message)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def vector(raw):
    require(re.fullmatch(r'<<(?:-?[0-9]+(?:, *-?[0-9]+)*)?>>', raw), f'Invalid tuple {raw!r}')
    row = tuple(map(int, raw[2:-2].split(','))) if raw != '<<>>' else ()
    require(all(-(2**31) <= x < 2**31 for x in row), 'Coordinate outside i32')
    return row


@dataclass(frozen=True)
class Edge:
    kind: str
    reply: Vector
    after: Vector


@dataclass
class Graph:
    initial: Vector
    actions: set[Vector]
    edges: dict[tuple[Vector, Vector], Edge]
    loaded_modules: tuple[str, ...] = ()
    staged_modules: tuple[str, ...] = ()

    def fingerprint(self):
        """Stable across exploration order and fresh-run challenges."""
        h = hashlib.sha256()
        h.update(json.dumps(self.initial).encode())
        for key, edge in sorted(self.edges.items()):
            h.update(json.dumps([key, edge.kind, edge.reply, edge.after]).encode())
        return h.hexdigest()

    def paths(self):
        """One shortest input prefix per state. Check totality and exclude unreachable rows."""
        reached = {self.initial: ()}
        queue = deque([self.initial])
        actions = sorted(self.actions)
        while queue:
            s = queue.popleft()
            for a in actions:
                edge = self.edges.get((s, a))
                require(edge is not None, f'Missing transition from {s} for {a}')
                require(edge.kind == 'commit' or edge.after == s, f'{edge.kind} changed {s} for {a}')
                if edge.after not in reached:
                    reached[edge.after] = (*reached[s], a)
                    queue.append(edge.after)
        require(len(self.edges) == len(reached) * len(actions), 'Unreachable graph edges')
        return reached


def parse(lines):
    initial, actions, edges, count = None, set(), {}, None
    for line in lines:
        match line.split('|'):
            case ['RG', 'initial', row, n] if initial is None and n.isascii() and n.isdigit():
                initial, count = vector(row), int(n)
            case ['RG', 'action', raw]:
                a = vector(raw)
                require(a and a not in actions, f'Empty or duplicate action label {a}')
                actions.add(a)
            case ['RG', 'step', before, label, kind, reply, after] if kind in KINDS:
                key = vector(before), vector(label)
                require(key[0] and after != '<<>>', 'Empty state projection')
                require(key not in edges, f'Duplicate transition or aliased projection {key}')
                edges[key] = Edge(kind, vector(reply), vector(after))
            case _:
                raise ValueError(f'Unexpected graph record {line!r}')
    require(initial and actions and count == len(actions), 'Missing initial state or action census')
    require(all(a in actions for _, a in edges), 'Undeclared input')
    return Graph(initial, actions, edges)


def model_graph(log, required=(), min_states=2):
    tlc_result.check_updates(log)
    counts = re.findall(r'^(\d+) states generated, (\d+) distinct states found, '
                        r'(\d+) states left on queue\.$', log, re.M)
    require(len(counts) == 1 and 'Model checking completed. No error has been found.' in log
            and not re.search(r'^Error:', log, re.M), 'Missing successful TLC search')
    graph = parse(line[1:-1] for line in log.splitlines() if line.startswith('"RG|'))
    graph.loaded_modules = tuple(app_kit.loaded_modules(log))
    n = len(graph.paths())
    require(tuple(map(int, counts[0])) == (len(graph.edges) + 1, n, 0), 'Incomplete TLC census')
    require(min_states >= 1, 'Minimum state count must be positive')
    require(n >= min_states, f'Reachable state count {n}, expected at least {min_states}')
    missing = set(required) - {edge.kind for edge in graph.edges.values()}
    require(not missing, f'Unreachable required outcomes: {sorted(missing)}')
    return graph


def native_graph(data, nonce):
    rows = data.splitlines()
    require(len(rows) >= 2 and rows.pop(0) == f'RG|begin|{nonce}', 'Missing or stale native output')
    end = rows.pop()
    require(end in (f'RG|end|{nonce}', f'RG|overflow|{nonce}'), 'Incomplete native output')
    return parse(rows), end == f'RG|overflow|{nonce}'


class Mismatch(ValueError):
    """The model and native graph disagree on a concrete observation."""

    def __init__(self, message, **details):
        super().__init__(message)
        self.details = details


def compare(model, actual, overflow=False):
    if model.initial != actual.initial:
        raise Mismatch(f'Initial state differs: expected {model.initial}, observed {actual.initial}',
                       expectedInitial=model.initial, observedInitial=actual.initial)
    require(model.actions == actual.actions,
            f'Action domain differs: missing {sorted(model.actions - actual.actions)}, '
            f'extra {sorted(actual.actions - model.actions)}')
    # Compare complete edge values before checking closure. A runaway concrete
    # state space still gives a counterexample at the first new projection.
    for state, prefix in model.paths().items():
        for action in sorted(model.actions):
            want = model.edges[state, action]
            got = actual.edges.get((state, action))
            if got is not None and got != want:
                raise Mismatch(f'After {prefix}, at {state} for action {action}: '
                               f'expected {want}, observed {got}', prefix=prefix, before=state,
                               action=action, expected=asdict(want), observed=asdict(got))
    require(not overflow, 'Native state count exceeded model')
    actual.paths()
    require(model.edges == actual.edges, 'Edge census differs')


def compare_trace(model, trace, required):
    """Follow a single installed path. Never extrapolate it to unvisited edges."""
    def coords(value, *, empty=False):
        require(isinstance(value, list) and (empty or len(value) > 0) and all(
            type(x) is int and -(2**31) <= x < 2**31 for x in value),
            'Invalid installed graph coordinates')
        return tuple(value)

    require(isinstance(trace, dict) and set(trace) == {'initial', 'steps'}
            and isinstance(trace['steps'], list) and trace['steps'], 'Missing installed trace')
    state = coords(trace['initial'])
    steps = []
    for row in trace['steps']:
        require(isinstance(row, dict) and set(row) == {'action', 'kind', 'reply', 'after'}
                and row['kind'] in KINDS, 'Malformed installed observation')
        action = coords(row['action'])
        require(action in model.actions, f'Installed action {action} outside graph')
        steps.append((action, Edge(row['kind'], coords(row['reply'], empty=True), coords(row['after']))))
    if state != model.initial:
        raise Mismatch('Installed initial state differs', stage='installed',
                       expectedInitial=model.initial, observedInitial=state)
    prefix, visited, outcomes = [], set(), Counter()
    for action, observed in steps:
        expected = model.edges[state, action]
        if expected != observed:
            raise Mismatch(f'Installed step {len(prefix) + 1} differs for action {action}',
                           stage='installed', prefix=prefix, before=state, action=action,
                           expected=asdict(expected), observed=asdict(observed))
        visited.add((state, action))
        outcomes[observed.kind] += 1
        prefix.append(action)
        state = observed.after
    missing = set(required) - set(outcomes)
    require(not missing, f'Unobserved required installed outcomes: {sorted(missing)}')
    return dict(status='matched', steps=len(prefix), distinctTransitions=len(visited),
                outcomes=outcomes, scope='Only the observed path. The app maps Wire calls and selectors.')


def export_edges(out, graph, trace):
    """Serialize only the validated projections. The final report owns the verdict."""
    # Installed runs stage the candidate in comparison/ below the CLI's report.
    root = out if trace is None else out.parent

    def write(name, rows):
        path = out / name
        sha = hashlib.sha256()
        count = 0
        with path.open('xb') as stream:
            for row in rows:
                data = (json.dumps(row, separators=(',', ':')) + '\n').encode()
                stream.write(data)
                sha.update(data)
                count += 1
        return dict(file=path.relative_to(root).as_posix(), rows=count, sha256=sha.hexdigest())

    def installed_rows():
        before = trace['initial']
        for step in trace['steps']:
            yield dict(before=before, **step)
            before = step['after']

    native = (dict(before=before, action=action, kind=edge.kind, reply=edge.reply, after=edge.after)
              for (before, action), edge in sorted(graph.edges.items()))
    exports = dict(schema=1, initial=graph.initial, native=write('native.ndjson', native))
    if trace is not None:
        exports['installed'] = write('installed.ndjson', installed_rows())
    return exports


def execute(command, log, *, cwd=None, env=None):
    with log.open('xb') as stream:
        run = subprocess.run(command, cwd=cwd, env=env, stdout=stream, stderr=subprocess.STDOUT,
                             timeout=600)
    require(run.returncode == 0, f'Command exited {run.returncode}, see {log}')


def check_model(model, modules, jar, out, required=(), min_states=2, *, target=None,
                standards=(), adjacent=()):
    kit, pin = app_kit.audit_source(target)
    stage = out / 'model'
    stage.mkdir()
    libraries = {name: kit[name] for name in app_kit.libraries(target)}
    libraries['ReducerGraph.tla'] = (HERE / 'ReducerGraph.tla').read_bytes()
    sources = app_kit.stage_modules(libraries, model, modules, standards, adjacent)
    jar_bytes = jar.read_bytes()
    require(app_kit.digest(jar_bytes) == pin, 'Expected the pinned TLC jar')
    sources['ReducerGraph.tla'] = libraries['ReducerGraph.tla'].replace(b'RG_APP_MODULE', model.stem.encode())
    for name, body in sources.items():
        (stage / name).write_bytes(body)
    (stage / 'ReducerGraph.cfg').write_text('INIT Init\nNEXT Next\nINVARIANT Invariant\n')
    log = out / 'tlc.log'
    staged_jar = stage / 'tlc.jar'
    staged_jar.write_bytes(jar_bytes)
    try:
        execute(['java', '-XX:+UseParallelGC', '-Xmx512m', f'-Djava.io.tmpdir={stage}',
                 '-cp', staged_jar.name, 'tlc2.TLC', '-workers', '1', '-fp', '0', '-seed', '1',
                 '-metadir', 'states', '-config', 'ReducerGraph.cfg', 'ReducerGraph.tla'], log, cwd=stage,
                env={'PATH': os.environ['PATH']})
    except ValueError as error:
        missing = re.search(r'^Cannot find source file for module .+$', log.read_text(), re.M)
        if missing:
            raise ValueError(f'{missing[0]} Supply --module and, for installed comparisons, '
                             f'include it in the build with --source-file. See {log}') from error
        raise
    finally:
        staged_jar.unlink()
    graph = model_graph(log.read_text(), required, min_states)
    graph.staged_modules = tuple(app_kit.staged_modules(sources))
    return graph


def observe(command, out, tag, model, env):
    nonce = secrets.token_hex(16)
    path = out / f'{tag}.graph'
    try:
        execute(command, out / f'{tag}.log', env=dict(
            env, CDK_RSX_GRAPH_OUT=str(path), CDK_RSX_GRAPH_NONCE=nonce,
            CDK_RSX_GRAPH_LIMIT=str(len(model.edges) // len(model.actions))))
    except (ValueError, subprocess.SubprocessError) as error:
        # An application assertion can fire on the *next* call after a bad
        # write. Surface earlier complete observations, without admitting
        # partial results as either a successful check or a negative control.
        if path.is_file() and not path.is_symlink():
            try:
                rows = path.read_text().splitlines()
                if rows and rows[0] == f'RG|begin|{nonce}':
                    compare(model, parse(row for row in rows[1:] if not row.startswith('RG|end|')))
            except Mismatch as mismatch:
                raise ValueError(f'{error}. Partial native graph: {mismatch}') from error
            except (OSError, ValueError):
                pass
        raise
    require(path.is_file() and not path.is_symlink(), f'No fresh native graph from {tag}')
    return native_graph(path.read_text(), nonce)


def target_inputs(args):
    target = app_kit.target_name(args.target)
    if args.installed_report:
        require(app_kit.target_spec(target)['installed'],
                f'Target {target} does not support --installed-report')
    return target, app_kit.standard_paths(args.standard, target)


def adjacent_modules(args):
    # For an installed comparison the CLI supplies only siblings admitted
    # by the build. Never expand the source closure from the live directory.
    if args.example:
        return ()
    if args.installed_report:
        return getattr(args, 'sibling', ())
    return app_kit.siblings(args.model, args.module)


def source_hashes(args, selection=None):
    # CLI exports live in a fresh temporary directory for each invocation.
    # Identify packaged inputs by their inventory names, and preserve the
    # actual resolved locations of caller-selected files.
    target, standards = selection or target_inputs(args)
    bundled = [Path(__file__), HELPER, HERE / 'ReducerGraph.tla', *app_kit.inputs(target), *standards]
    if args.example:
        bundled.extend([HERE / 'Bank.tla', HERE / 'bank.rs'])
    external = [args.jar] if args.example else [args.jar, args.model, *args.module, *args.input]
    if args.installed_report:
        external.append(args.installed_report)
    seen = set()
    for path in external:
        require(path.is_file() and path.resolve() not in seen, f'Missing or duplicate input {path}')
        seen.add(path.resolve())
    # An explicit --input may already cover an implicitly staged sibling.
    external.extend(p for p in adjacent_modules(args) if p.resolve() not in seen)
    return {
        **{p.resolve().relative_to(PROOFS.parents[1]).as_posix(): digest(p) for p in bundled},
        **{str(p.resolve()): digest(p) for p in external},
    }


def check(args, out, result=None):
    # Accumulate evidence as each phase completes. In particular a bad
    # installed edge must not erase the already matched native graph.
    if result is None:
        result = {}
    selection = target_inputs(args)
    hashes = source_hashes(args, selection)
    result.update(phase='model', files=hashes)
    try:
        matched = run(args, out, result, *selection)
    finally:
        # Two targets can share all their files. Recheck the selection itself too.
        phase = result['phase']
        result['phase'] = 'verification'
        require(selection == target_inputs(args) and hashes == source_hashes(args, selection),
                'Input changed during check')
        result['phase'] = phase
    result['matchedEdges'] = export_edges(out, *matched)
    return result


def run(args, out, result, target, standards):
    model_path = HERE / 'Bank.tla' if args.example else args.model
    command = args.native[1:] if args.native[:1] == ['--'] else args.native
    required = KINDS if args.example else sorted(set(args.require_outcome))
    result.update(module=model_path.stem, command=command, cwd=str(Path.cwd()),
                  requiredOutcomes=required, minStates=args.min_states)
    model = check_model(model_path, args.module, args.jar, out, required, args.min_states,
                        target=target, standards=standards, adjacent=adjacent_modules(args))
    require({'ReducerGraph', model_path.stem} <= set(model.loaded_modules),
            f'Missing TLA+ module inventory for ReducerGraph and {model_path.stem}')
    result.update(phase='native', loadedModules=model.loaded_modules, stagedModules=model.staged_modules,
                  states=len(model.edges) // len(model.actions), actions=len(model.actions),
                  transitions=len(model.edges), outcomes=Counter(e.kind for e in model.edges.values()),
                  graphSha256=model.fingerprint(), claim='projected reducer graph equality',
                  scope='One replay prefix per projected state, finite supplied actions. Native command '
                        'and projection are trusted. No hidden state, purity, platform or Wasm guarantee.')
    env = dict(os.environ, CDK_RSX_GRAPH_HELPER=str(HELPER))
    if args.example:
        binary = out / 'bank'
        execute(['rustc', '--edition=2024', str(HERE / 'bank.rs'), '-o', str(binary)],
                out / 'rustc.log', env=env)
        command = [str(binary)]
        result['command'] = command
    native, overflow = observe(command, out, 'native', model, env)
    compare(model, native, overflow)
    controls = {}
    if args.example:
        # Require a counterexample at the intended transition. An arbitrary
        # mismatch or a compiler failure is not a successful control.
        for fault, amount in [('credit', 1), ('refusal', 0), ('label', 1), ('reply', 4)]:
            try:
                compare(model, *observe([*command, fault], out, fault, model, env))
            except Mismatch as error:
                require(error.details.get('action') == (amount, 0)
                        and error.details['before'] == model.initial, f'Unexpected control {fault}')
                controls[fault] = error.details
            else:
                raise ValueError(f'Accepted faulty native variant {fault}')
    result.update(native=dict(status='matched'), controls=controls)
    trace = None
    if args.installed_report:
        # The CLI admits the build, runs the test afresh and verifies its receipt.
        # This standalone checker only compares the supplied observations.
        result['phase'] = 'installed'
        report = json.loads(args.installed_report.read_text())
        require(isinstance(report, dict) and report.get('status') == 'PASS'
                and report.get('assertionsPassed') is True, 'Failed installed observation')
        trace = report.get('graph')
        result['installed'] = compare_trace(model, trace, required)
    return native, trace


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument('--model', type=Path)
    source.add_argument('--example', action='store_true')
    parser.add_argument('--target', help='Proof target. Defaults to the exported target or catalog default.')
    parser.add_argument('--module', action='append', type=Path, default=[])
    parser.add_argument('--sibling', action='append', type=Path, default=[], help=argparse.SUPPRESS)
    parser.add_argument('--standard', action='append', default=[], help='Optional token standard family')
    parser.add_argument('--installed-report', type=Path, help=argparse.SUPPRESS)
    parser.add_argument('--input', action='append', type=Path, default=[],
                        help='Also hash this app file before and after the check. Repeatable.')
    parser.add_argument('--require-outcome', action='append', choices=KINDS, default=[],
                        help='Require this outcome to be reachable. Repeatable.')
    parser.add_argument('--min-states', type=int, default=2,
                        help='Minimum reachable state count. Use 1 for intentionally unchanged state.')
    parser.add_argument('--jar', '--tlc-jar', required=True, type=Path)
    parser.add_argument('--output', '--out-dir', required=True, type=Path)
    parser.add_argument('native', nargs=argparse.REMAINDER, help='-- <trusted native test command>')
    args = parser.parse_args()
    if args.sibling and not args.installed_report:
        parser.error('Installed siblings require an installed report')
    if args.min_states < 1:
        parser.error('--min-states must be positive')
    if args.example and (args.native or args.module or args.standard or args.input or args.installed_report):
        parser.error('--example owns the native command and inputs')
    if not args.example and (args.native[:1] != ['--'] or len(args.native) < 2):
        parser.error('Supply -- <trusted native test command>')
    out = args.output.resolve()
    try:
        target, _ = target_inputs(args)
        out.mkdir(parents=True, exist_ok=False)
    except (OSError, ValueError) as error:
        parser.error(str(error))
    result = dict(schema=1, phase='model', final=not args.installed_report, target=target,
                  standards=args.standard, importable=False)
    try:
        check(args, out, result)
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        result.update(status='refuted' if isinstance(error, Mismatch) else 'unresolved', reason=str(error))
        if result['phase'] in ('native', 'installed'):
            result[result['phase']] = dict(status=result['status'])
        if result['phase'] == 'verification':
            result.pop('native', None)
            result.pop('installed', None)
        if isinstance(error, Mismatch):
            result['counterexample'] = error.details
    else:
        result['status'] = 'pending' if args.installed_report else 'bounded'
    # Only the CLI can validate the installation and recheck the build
    # after native execution. Keep a candidate private until then.
    report = out / ('pending.json' if args.installed_report else 'report.json')
    report.write_text(json.dumps(result, indent=2, sort_keys=True) + '\n')
    if args.installed_report:
        # The CLI prints the verdict and the path to the combined report.
        if result['status'] != 'pending':
            sys.exit(1)
        return
    if result['status'] != 'bounded':
        sys.exit(f"{result['phase']} comparison {result['status']}: {result['reason']} ({report})")
    print(f"Bounded native graph match with states={result['states']}, actions={result['actions']}, "
          f"transitions={result['transitions']}, outcomes={dict(result['outcomes'])}. See {report}")


if __name__ == '__main__':
    main()
