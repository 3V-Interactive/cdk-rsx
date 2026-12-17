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
VALUES = f'(get-value ({PRE} {ACTION} {POST}))\n(get-model)\n'
STEP_ARGS = ['State', 'Action', 'State']
# SMT-LIB doubles quotes inside strings. Quoted symbols cannot contain a
# backslash or vertical bar. Comments end at a line break, even between forms.
TOKEN = re.compile(r'[ \r\n\t]+|;[^\r\n]*|[()]|\|[^|\\\x00-\x1f]*\||'
                   r'"(?:[^"\x00]|"")*"|[a-zA-Z0-9_~!@$%^&*+=<>.?/#:-]+')


def require(ok, message):
    if not ok:
        raise ValueError(message)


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


def cover_goals(covers):
    goals = []
    for value in covers:
        scope, separator, name = value.rpartition(':')
        scope = scope if separator else 'initial'
        require(scope in ('initial', 'invariant') and re.fullmatch(r'[A-Za-z_][A-Za-z_0-9-]*', name)
                and not name.startswith(PREFIX) and name not in ('Initial', 'Invariant', 'Next', 'Safety'),
                f'Expected NAME, initial:NAME or invariant:NAME for --cover, got {value!r}')
        require((scope, name) not in goals, f'Duplicate cover {scope}:{name}')
        goals.append((scope, name))
    return goals


def definitions(sources, goals):
    required = dict(Initial=['State'], Invariant=['State'], Next=STEP_ARGS, Safety=['State'])
    required.update({name: STEP_ARGS for _, name in goals})
    found = set()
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
                    if name in required:
                        require(name not in found, f'Duplicate definition of {name}')
                        require(len(form) == 5 and form[3] == 'Bool' and isinstance(form[2], list)
                                and all(isinstance(p, list) and len(p) == 2 for p in form[2])
                                and [p[1] for p in form[2]] == required[name],
                                f'Expected {name}({", ".join(required[name])}) returning Bool')
                        found.add(name)
                # Re-emit validated tokens only. Comments and module boundaries
                # cannot swallow or splice a generated obligation.
                lines.append(' '.join(tokens) + '\n')
        except ValueError as error:
            raise ValueError(f'{path}: {error}') from error
    require(found == set(required), f'Missing define-fun for {sorted(set(required) - found)}')
    return HEADER + ''.join(lines) + SYMBOLS


def audit_source():
    """Admit both packaged models with the same premise checks as app inputs."""
    proofs = Path(__file__).resolve().parents[1] / 'proofs'
    for module, app, covers in [
            ('induction/Escrow', 'Settlement', ['Reserve', 'Refuse', 'invariant:Complete', 'invariant:Uncertain']),
            ('owner-collections/OwnerCollections', 'IndexedOwner', ['StoredZero', 'invariant:Clear'])]:
        files = [proofs / f'{module}.smt2', proofs / 'induction' / f'{app}.smt2']
        definitions({p: p.read_bytes() for p in files}, cover_goals(covers))


def obligations(goals):
    initial = f'(Initial {PRE})'
    invariant = f'(Invariant {PRE})'
    step = f'(Next {PRE} {ACTION} {POST})'
    yield 'initial', 'sat', [initial]
    yield 'initialStep', 'sat', [initial, step]
    yield 'base', 'unsat', [initial, f'({NEGATE} {invariant})']
    yield 'preservation', 'unsat', [invariant, step, f'({NEGATE} (Invariant {POST}))']
    yield 'consequence', 'unsat', [invariant, f'({NEGATE} (Safety {PRE}))']
    for scope, name in goals:
        precondition = initial if scope == 'initial' else invariant
        yield f'cover:{scope}:{name}', 'sat', [precondition, step, f'({name} {PRE} {ACTION} {POST})']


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


def validate_witness(text):
    answer, _, payload = text.partition('\n')
    require(answer == 'sat', 'Z3 did not reproduce sat')
    rows = [form for form, _ in forms(payload)]
    names = (PRE, ACTION, POST)
    require(len(rows) == 2 and len(rows[0]) == 3
            and all(isinstance(pair, list) and len(pair) == 2 and pair[0] == name
                    for pair, name in zip(rows[0], names))
            and rows[1] and all(isinstance(item, list) and item and item[0] in
                                ('define-fun', 'declare-fun', 'forall') for item in rows[1]),
            'Missing or malformed Z3 values or model')
    for name in names:
        require(sum(len(item) == 5 and item[:3] == ['define-fun', name, []]
                    for item in rows[1]) == 1, f'Missing or duplicate model assignment for {name}')


def check(solver, output, source, index, name, expected, terms):
    query = source + ''.join(f'(assert {term})\n' for term in terms) + '(check-sat)\n'
    stem = f'{index:03d}'
    text, evidence = solve(solver, output, stem, query)
    require(text in ('sat\n', 'unsat\n'), f'Expected one sat or unsat, see {evidence["log"]}')
    actual = text.strip()
    row = dict(name=name, expected=expected, actual=actual, passed=actual == expected, **evidence)
    if actual == 'sat':
        # Asking for a model on an unsat result is itself a solver error.
        # Recheck in a fresh process, retaining the valuations and free symbols.
        model, files = solve(solver, output, stem + '-model', query + VALUES)
        validate_witness(model)
        row['witness' if row['passed'] else 'counterexample'] = files
    return row


def run(model, modules, covers, output):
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
        source = definitions(sources, goals)
        solver = report['solver'] = identity()
        for index, (name, expected, terms) in enumerate(obligations(goals)):
            row = check(solver, output, source, index, name, expected, terms)
            report['results'].append(row)
        require(all(p.read_bytes() == data for p, data in sources.items())
                and digest(Path(__file__).read_bytes()) == report['runnerSha256']
                and app_kit.target_name() == report['target'] and identity() == solver,
                'Inputs, target or solver changed during induction')
        report['status'] = 'inductive' if all(r['passed'] for r in report['results']) else 'refuted'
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
    parser.add_argument('--out-dir', type=Path, required=True, help='Fresh results directory')
    args = parser.parse_args()
    try:
        report = run(args.model, args.module, args.cover, args.out_dir)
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
