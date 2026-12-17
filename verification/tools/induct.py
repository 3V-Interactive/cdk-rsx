#!/usr/bin/env python3
"""Check an application's SMT-LIB invariant for arbitrary finite histories."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
from typing import NamedTuple

import app_kit


VERSION = 'Z3 version 4.15.4 - 64 bit'
SECONDS = 20
COMMANDS = {'declare-sort', 'define-sort', 'declare-datatype', 'declare-datatypes',
            'declare-const', 'declare-fun', 'define-fun'}
PREFIX = 'rsxInduct_'
PRE, ACTION, POST = (PREFIX + key for key in ('pre', 'action', 'post'))
NEGATE = PREFIX + 'negate'
# Capture Boolean negation before any app definitions can shadow it. Emit
# separate assertions for conjunction so no other app operators are involved.
HEADER = f'(define-fun {NEGATE} ((b Bool)) Bool (not b))\n'
SYMBOLS = (f'(declare-const {PRE} State)\n(declare-const {ACTION} Action)\n'
           f'(declare-const {POST} State)\n')
STEP_NAMES = (PRE, ACTION, POST)
STEP_ARGS = ['State', 'Action', 'State']
# SMT-LIB doubles quotes inside strings. Quoted symbols cannot contain a
# backslash or vertical bar. Comments end at a line break, even between forms.
TOKEN = re.compile(r'[ \r\n\t]+|;[^\r\n]*|[()]|\|[^|\\\x00-\x1f]*\||'
                   r'"(?:[^"\x00]|"")*"|[a-zA-Z0-9_~!@$%^&*+=<>.?/#:-]+')


def require(ok, message):
    if not ok:
        raise ValueError(message)


class Inconclusive(ValueError):
    """The solver did not decide an obligation within the available resources."""


def digest(data):
    return hashlib.sha256(data).hexdigest()


def forms(source):
    """Read complete lists, preserving tokens for unambiguous re-emission."""
    stack, tokens = [], []
    offset = 0
    while offset < len(source):
        match = TOKEN.match(source, offset)
        require(match, f'Invalid SMT-LIB token at character {offset}')
        token = match[0]
        offset = match.end()
        if token[0] in ' \t\r\n;':
            continue
        tokens.append(token)
        if token == '(':
            stack.append([])
        elif token == ')':
            require(stack, 'Unmatched closing parenthesis')
            form = stack.pop()
            if stack:
                stack[-1].append(form)
            else:
                yield form, tokens
                tokens = []
        else:
            require(stack, 'Expected a top-level SMT-LIB list')
            stack[-1].append(token)
    require(not stack, 'Incomplete SMT-LIB list')


def predicate_name(name):
    return (re.fullmatch(r'[A-Za-z_][A-Za-z_0-9-]*', name)
            and not name.startswith(PREFIX) and name not in ('Initial', 'Invariant', 'Next', 'Safety'))


def cover_goals(covers):
    goals = []
    for value in covers:
        scope, separator, name = value.rpartition(':')
        scope = scope if separator else 'initial'
        require(scope in ('initial', 'invariant') and predicate_name(name),
                f'Expected NAME, initial:NAME or invariant:NAME for --cover, got {value!r}')
        require((scope, name) not in goals, f'Duplicate cover {scope}:{name}')
        goals.append((scope, name))
    return goals


class Composition(NamedTuple):
    components: tuple[str, ...] = ()
    cases: tuple[str, ...] = ()
    guarantees: tuple[str, ...] = ()
    paths: tuple[str, ...] = ()
    enabled: str | None = None
    successor: str | None = None

    def signatures(self, goals):
        required = dict(Initial=['State'], Invariant=['State'], Next=STEP_ARGS, Safety=['State'])
        required.update({name: STEP_ARGS for _, name in goals})
        require(len(self.paths) == len(set(self.paths)), 'Duplicate --path')
        for path in self.paths:
            for name in path.split(','):
                require(predicate_name(name), f'Expected comma-separated predicate names for --path, got {path!r}')
                required[name] = STEP_ARGS
        for option, names, args in [('component', self.components, ['State']),
                                    ('case', self.cases, STEP_ARGS),
                                    ('guarantee', self.guarantees, STEP_ARGS)]:
            require(len(set(names)) == len(names), f'Duplicate --{option} predicate')
            for name in names:
                require(predicate_name(name), f'Invalid --{option} predicate {name!r}')
                require(required.setdefault(name, args) == args, f'Conflicting signatures for {name}')
        require(self.successor is None or self.enabled is not None, '--successor requires --enabled')
        for option, name in [('enabled', self.enabled), ('successor', self.successor)]:
            if name is not None:
                require(predicate_name(name), f'Invalid --{option} function {name!r}')
                require(name not in required, f'Conflicting signatures for {name}')
                required[name] = ['State', 'Action']
        return required


def definitions(sources, goals, composition=Composition()):
    required = composition.signatures(goals)
    found = set()
    uses_next = {'Next'}
    lines = []
    for path, data in sources.items():
        try:
            for form, tokens in forms(data.decode('utf-8')):
                command = form[0] if form and isinstance(form[0], str) else None
                require(command in COMMANDS,
                        f'Expected a declaration or nonrecursive definition, got {command!r}')
                require(all(not word.strip('|').startswith(PREFIX) for word in tokens),
                        f'{PREFIX} names are reserved for the runner')
                if command == 'define-fun' and len(form) >= 2 and isinstance(form[1], str):
                    name = form[1].strip('|')
                    # In these nonrecursive inputs helpers precede their callers.
                    # Catch circular specifications such as Enabled = ∃t. Next.
                    # Shared logic and the intended domain still need review.
                    if composition.enabled and any(word.strip('|') in uses_next for word in tokens[3:]):
                        uses_next.add(name)
                    if name in required:
                        require(name not in found, f'Duplicate definition of {name}')
                        result = 'State' if name == composition.successor else 'Bool'
                        require(len(form) == 5 and form[3] == result and isinstance(form[2], list)
                                and all(isinstance(p, list) and len(p) == 2 for p in form[2])
                                and [p[1] for p in form[2]] == required[name],
                                f'Expected {name}({", ".join(required[name])}) returning {result}')
                        found.add(name)
                # Re-emit validated tokens only. Comments and module boundaries
                # cannot swallow or splice a generated obligation.
                lines.append(' '.join(tokens) + '\n')
        except ValueError as error:
            raise ValueError(f'{path}: {error}') from error
    require(found == set(required), f'Missing define-fun for {sorted(set(required) - found)}')
    for name in (composition.enabled, composition.successor):
        require(name not in uses_next, f'{name} must be independent of Next')
    return HEADER + ''.join(lines) + SYMBOLS


def audit_source():
    """Admit the packaged models with the same premise checks as app inputs."""
    proofs = Path(__file__).resolve().parents[1] / 'proofs'
    for module, app, covers in [
            ('induction/Escrow', 'Settlement', ['Reserve', 'Refuse', 'invariant:Complete', 'invariant:Uncertain']),
            ('owner-collections/OwnerCollections', 'IndexedOwner', ['StoredZero', 'invariant:Clear'])]:
        files = [proofs / f'{module}.smt2', proofs / 'induction' / f'{app}.smt2']
        definitions({p: p.read_bytes() for p in files}, cover_goals(covers))
    custody = proofs / 'induction/Custody.smt2'
    composition = Composition(('Books', 'Backing'), ('LocalStep', 'PeerStep', 'ReplyStep'),
                              ('AuthorizedPay', 'ExactReceipt'),
                              ('Reserve,Commit,Lost,Interleave,LateReceipt,Reserve,StaleReceipt',))
    definitions({custody: custody.read_bytes()}, [], composition)


def obligations(goals, composition=Composition()):
    initial = f'(Initial {PRE})'
    components = ('Invariant', *composition.components)
    invariant = [f'({name} {PRE})' for name in components]

    def transition(name):
        return f'({name} {PRE} {ACTION} {POST})'

    def negate(term):
        return f'({NEGATE} {term})'

    step = transition('Next')
    yield 'initial', 'sat', [initial]
    yield 'initialStep', 'sat', [initial, step]
    for name, term in zip(components, invariant):
        label = 'base' if name == 'Invariant' else f'base:{name}'
        yield label, 'unsat', [initial, negate(term)]

    # Start outside Next. A case split or preservation premise would hide
    # an input for which the application forgot every possible successor.
    if composition.enabled:
        domain = [*invariant, f'({composition.enabled} {PRE} {ACTION})']
        yield 'enabled', 'sat', domain
        yield 'inputCoverage', 'unsat', [*domain, negate(f'(exists (({POST} State)) {step})')]
        if composition.successor:
            # The existence query already covers missing inputs. For pairs
            # with a successor, separately check inclusion of the reference
            # outcome. This split avoids a costly disjunction in Z3.
            expected = f'({composition.successor} {PRE} {ACTION})'
            yield 'expectedSuccessor', 'unsat', [*domain, step, negate(f'(Next {PRE} {ACTION} {expected})')]

    # Splitting Next must not remove a transition. Overlapping cases are safe.
    # Each query assumes only prestate components, never another postcondition.
    if composition.cases:
        missing = [negate(transition(name)) for name in composition.cases]
        yield 'coverage', 'unsat', [*invariant, step, *missing]
    for case in composition.cases or (None,):
        terms = [*invariant, step]
        suffix = ''
        if case:
            terms.append(transition(case))
            yield f'case:{case}', 'sat', terms
            suffix = f':{case}'
        for name in components:
            label = 'preservation' + suffix
            if case or name != 'Invariant':
                label += f':{name}'
            yield label, 'unsat', [*terms, negate(f'({name} {POST})')]
        for name in composition.guarantees:
            yield f'guarantee{suffix}:{name}', 'unsat', [*terms, negate(transition(name))]
    yield 'consequence', 'unsat', [*invariant, negate(f'(Safety {PRE})')]
    for scope, name in goals:
        preconditions = [initial] if scope == 'initial' else invariant
        yield f'cover:{scope}:{name}', 'sat', [*preconditions, step, transition(name)]


def path_query(path):
    """Use one solver world and the same state on both sides of each join."""
    pre = PRE
    names = [pre]
    declarations = []
    terms = [f'(Initial {pre})']
    for i, predicate in enumerate(path.split(','), start=1):
        require(predicate_name(predicate), f'Invalid path predicate {predicate!r}')
        action, post = ACTION, POST
        if i > 1:
            action, post = f'{ACTION}{i}', f'{POST}{i}'
            declarations.extend([f'(declare-const {action} Action)\n', f'(declare-const {post} State)\n'])
        names.extend([action, post])
        terms.extend([f'(Next {pre} {action} {post})', f'({predicate} {pre} {action} {post})'])
        pre = post
    return ''.join(declarations), terms, names


def identity():
    executable = shutil.which('z3')
    require(executable, 'Install Z3 4.15.4 on PATH')
    path = Path(executable).resolve()
    version = subprocess.check_output([path, '-version'], timeout=10, text=True,
                                      stderr=subprocess.STDOUT).strip()
    require(version == VERSION, f'Expected {VERSION}, got {version}')
    return dict(path=str(path), version=version, sha256=digest(path.read_bytes()))


def solve(solver, output, stem, source):
    query = output / f'{stem}.smt2'
    log = output / f'{stem}.log'
    data = source.encode('utf-8')
    query.write_bytes(data)
    result = subprocess.run([solver['path'], '-in', '-smt2', f'-T:{SECONDS}'], input=data,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=SECONDS + 5)
    log.write_bytes(result.stdout)
    require(result.returncode == 0, f'Z3 exited with {result.returncode}, see {log}')
    evidence = dict(query=query.name, querySha256=digest(data),
                    log=log.name, logSha256=digest(result.stdout))
    return result.stdout.decode('utf-8'), evidence


def validate_witness(text, names=STEP_NAMES):
    answer, _, payload = text.partition('\n')
    require(answer == 'sat', 'Z3 did not reproduce sat')
    rows = [form for form, _ in forms(payload)]
    require(len(rows) == 2 and len(rows[0]) == len(names)
            and all(isinstance(pair, list) and len(pair) == 2 and pair[0] == name
                    for pair, name in zip(rows[0], names))
            and rows[1] and all(isinstance(item, list) and item and item[0] in
                                ('define-fun', 'declare-fun', 'forall') for item in rows[1]),
            'Missing or malformed Z3 values or model')
    for name in names:
        require(sum(len(item) == 5 and item[:3] == ['define-fun', name, []]
                    for item in rows[1]) == 1, f'Missing or duplicate model assignment for {name}')
    # Preserve SMT terms as nested arrays of string tokens. In particular
    # amounts and bit vectors must not round through a JSON double.
    return [value for _, value in rows[0]]


def check(solver, output, source, index, name, expected, terms, names=STEP_NAMES):
    query = source + ''.join(f'(assert {term})\n' for term in terms) + '(check-sat)\n'
    stem = f'{index:03d}'
    text, evidence = solve(solver, output, stem, query)
    if text in ('unknown\n', 'timeout\n'):
        raise Inconclusive(f'{name}: Z3 returned {text.strip()}, see {evidence["log"]}')
    require(text in ('sat\n', 'unsat\n'), f'Expected one sat or unsat, see {evidence["log"]}')
    actual = text.strip()
    row = dict(name=name, expected=expected, actual=actual, passed=actual == expected, **evidence)
    if actual == 'sat':
        # Asking for a model on an unsat result is itself a solver error.
        # Recheck in a fresh process, retaining the valuations and free symbols.
        values = f'(get-value ({" ".join(names)}))\n(get-model)\n'
        model, files = solve(solver, output, stem + '-model', query + values)
        if model in ('unknown\n', 'timeout\n'):
            raise Inconclusive(f'{name}: witness replay returned {model.strip()}, see {files["log"]}')
        terms = validate_witness(model, names)
        trace = dict(schema=1, obligation=name, querySha256=files['querySha256'],
                     logSha256=files['logSha256'], states=terms[::2], actions=terms[1::2])
        data = (json.dumps(trace, indent=2) + '\n').encode()
        path = output / f'{stem}-values.json'
        path.write_bytes(data)
        row['witness' if row['passed'] else 'counterexample'] = dict(
            files, values=path.name, valuesSha256=digest(data))
    return row


def run(model, modules, covers, output, composition=Composition()):
    output.mkdir(parents=True, exist_ok=False)
    report = dict(status='error', scope='SMT-LIB transition system, arbitrary finite histories',
                  importable=False, results=[], timeoutSecondsPerQuery=SECONDS)
    try:
        report['target'] = app_kit.target_name()
        paths = [*modules, model]
        require(len({p.resolve() for p in paths}) == len(paths), 'Repeated model or module')
        sources = {path: path.read_bytes() for path in paths}
        report['inputs'] = [dict(role='model' if path == model else 'module', path=str(path.resolve()),
                                 sha256=digest(data)) for path, data in sources.items()]
        report['runnerSha256'] = digest(Path(__file__).read_bytes())
        goals = cover_goals(covers)
        report['covers'] = [f'{scope}:{name}' for scope, name in goals]
        report['composition'] = {key: list(value) if isinstance(value, tuple) else value
                                 for key, value in composition._asdict().items() if value is not None}
        source = definitions(sources, goals, composition)
        solver = report['solver'] = identity()
        for index, (name, expected, terms) in enumerate(obligations(goals, composition)):
            # Input witnesses have no observed successor. Never report an
            # unrelated value of the free poststate as a transition.
            names = (PRE, ACTION) if name in ('enabled', 'inputCoverage') else STEP_NAMES
            row = check(solver, output, source, index, name, expected, terms, names)
            report['results'].append(row)
        for path in composition.paths:
            declarations, terms, names = path_query(path)
            row = check(solver, output, source + declarations, len(report['results']),
                        f'path:{path}', 'sat', terms, names)
            report['results'].append(row)
        require(all(p.read_bytes() == data for p, data in sources.items())
                and digest(Path(__file__).read_bytes()) == report['runnerSha256']
                and app_kit.target_name() == report['target'] and identity() == solver,
                'Inputs, target or solver changed during induction')
        report['status'] = 'inductive' if all(r['passed'] for r in report['results']) else 'refuted'
    except (Inconclusive, subprocess.TimeoutExpired) as error:
        report.update(status='unresolved', error=str(error))
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        report['error'] = str(error)
    (output / 'result.json').write_text(json.dumps(report, indent=2) + '\n')
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument('--model', type=Path, required=True)
    parser.add_argument('--module', type=Path, action='append', default=[],
                        help='Shared SMT-LIB declarations and definitions in dependency order')
    parser.add_argument('--cover', action='append', default=[],
                        help='Require an initial step NAME or an invariant-state step invariant:NAME')
    parser.add_argument('--component', action='append', default=[],
                        help='Prove this state predicate jointly with Invariant (repeatable)')
    parser.add_argument('--case', action='append', default=[],
                        help='Split Next into nonempty cases and check their coverage (repeatable)')
    parser.add_argument('--guarantee', action='append', default=[],
                        help='Require this relation on every invariant-state transition (repeatable)')
    parser.add_argument('--path', action='append', default=[],
                        help='Witness one contiguous path from Initial, e.g. Send,Drop,Recover (repeatable)')
    parser.add_argument('--enabled', help='Check that Next admits every input selected by NAME(State, Action)')
    parser.add_argument('--successor', help='Require the successor NAME(State, Action) for each enabled input')
    parser.add_argument('--out-dir', type=Path, required=True, help='Fresh results directory')
    args = parser.parse_args()
    try:
        composition = Composition(tuple(args.component), tuple(args.case), tuple(args.guarantee), tuple(args.path),
                                  args.enabled, args.successor)
        report = run(args.model, args.module, args.cover, args.out_dir, composition)
    except OSError as error:
        parser.exit(2, f'Cannot create induction evidence: {error}\n')
    print(f'{report["status"]}: {args.out_dir / "result.json"}')
    if 'error' in report:
        parser.exit(2, report['error'] + '\n')
    for row in report['results']:
        if not row['passed']:
            print(f'{row["name"]}: expected {row["expected"]}, got {row["actual"]}', file=sys.stderr)
    return 0 if report['status'] == 'inductive' else 1


if __name__ == '__main__':
    sys.exit(main())
