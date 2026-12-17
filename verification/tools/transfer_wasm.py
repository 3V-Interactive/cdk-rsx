"""Check the two decision functions inside a prepared transfer canister.

This is a deliberately small translator for the emitted straight-line block
subset. An unfamiliar instruction, control-flow edge or ABI stops the check.
"""
from pathlib import Path
import json
import re
import shutil
import subprocess

import owner_collections as owner
from tlc_result import digest, require

INPUTS = (Path(__file__), Path(owner.__file__), Path(owner.tlc_result.__file__))


def functions(wat):
    # WABT's default unfolded text, excluding import declarations.
    return re.findall(r'^  \(func .*?(?=^  \(|\Z)', wat, flags=re.M | re.S)


def extract(stem, target):
    tool = shutil.which('wasm2wat')
    require(tool, 'Provision WABT wasm2wat for the installed arithmetic check')
    raw = stem.with_suffix('.raw.wasm')
    installed = stem.with_suffix('.wasm')
    origin = json.loads(stem.with_suffix('.origin.json').read_text())
    images = {'raw': raw.read_bytes(), 'installed': installed.read_bytes()}
    for label, image in images.items():
        require(digest(image) == origin[label + '_sha256'], f'Unmatched {label} origin')
    named = functions(subprocess.check_output([tool, '--enable-memory64', raw], text=True, timeout=30))
    wat = subprocess.check_output([tool, '--enable-memory64', '--no-debug-names', installed],
                                  text=True, timeout=30)
    bodies = functions(wat)
    entries = origin['functions']
    require(len(bodies) == len(entries) and len(named) <= len(entries)
            and all(item['kind'] == 'rust' for item in entries[:len(named)])
            and all(item['kind'] == 'sdk-generated' for item in entries[len(named):]),
            'Function inventory mismatch')
    found = {}
    pointer = {'wasm64-unknown-unknown': 'i64', 'wasm32-unknown-unknown': 'i32'}[target]
    for name in ('debit', 'credit'):
        symbol = f'27rrt_typed_dispatch_canister8accounts{len(name)}{name}'
        positions = [i for i, body in enumerate(named) if body.split()[1].endswith(symbol)]
        require(len(positions) == 1, f'Missing or ambiguous compiled {name}')
        position, = positions
        info = origin['functions'][position]
        index = info['function_index']
        for label, image in images.items():
            body = image[int(info[label + '_body_start']):int(info[label + '_body_end'])]
            require(digest(body) == info['body_sha256'], f'Changed {name} body in {label}')
        header, *lines = bodies[position].rstrip().splitlines()
        signature = ' '.join([pointer] * 3)
        require(re.fullmatch(rf'  \(func \(;{index};\) \(type \d+\) \(param {signature}\)', header)
                and lines[-1].endswith(')'), f'Unexpected {name} ABI')
        lines[-1] = lines[-1][:-1]
        instructions = [re.sub(r'\s*(;;|\(;).*', '', s.strip()) for s in lines]
        callers = [i for i, b in enumerate(bodies) if re.search(rf'^ +call {index}$', b, flags=re.M)]
        require(len(callers) == 1, 'Expected one direct caller of ' + name)
        found[name] = dict(index=index, body=info['body_sha256'], instructions=instructions,
                           caller=origin['functions'][callers[0]]['function_index'])
    require(found['credit']['caller'] == found['debit']['caller'], 'Different decision callers')
    return found, digest(Path(tool).read_bytes())


def translate(code):
    """Enumerate all paths. Pointers denote three valid, disjoint ABI regions."""
    locals_ = [('ptr', x) for x in ('out', 'owner', 'request')]
    require(re.fullmatch(r'\(local( i64)+\)', code[0]), 'Unexpected local type')
    locals_.extend([('u64', '(_ bv0 64)')] * code[0].count('i64'))
    loads = {('owner', 0): 'balance', ('owner', 8): 'tag', ('request', 0): 'amount'}
    stack = []
    stores = {}
    paths = []
    path = 'true'
    branch = None

    def pop(kind):
        require(stack and stack[-1][0] == kind, f'Expected {kind} operand')
        return stack.pop()[1]

    def finish(guard):
        require(not stack and set(stores) in ({0, 1}, {0, 8, 16, 24}), 'Incomplete decision')
        paths.append((guard, stores.copy()))
        stores.clear()

    for line in code[1:]:
        op, *args = line.split()
        if op in ('local.get', 'local.tee'):
            require(len(args) == 1 and args[0].isdecimal(), 'Invalid local')
            i = int(args[0])
            if op == 'local.tee':
                require(stack and stack[-1][0] == 'u64', 'Unexpected local assignment')
                locals_[i] = stack[-1]
            else:
                stack.append(locals_[i])
        elif line == 'i64.const 0':
            stack.append(('u64', '(_ bv0 64)'))
        elif line in ('i32.const 0', 'i32.const 1', 'i32.const 2'):
            stack.append(('byte', int(args[0])))
        elif line in ('i64.load', 'i64.load offset=8'):
            stack.append(('u64', loads[pop('ptr'), 8 if args else 0]))
        elif line in ('i64.store offset=8', 'i64.store offset=16', 'i64.store offset=24',
                      'i32.store8', 'i32.store8 offset=1'):
            offset = int(args[0].split('=')[1]) if args else 0
            value = pop('byte' if offset < 8 else 'u64')
            require(pop('ptr') == 'out' and offset not in stores, 'Unframed write')
            stores[offset] = value
        elif line in ('i64.ne', 'i64.lt_u', 'i64.gt_u', 'i64.sub', 'i64.add'):
            rhs, lhs = pop('u64'), pop('u64')
            operator = {'i64.ne': 'distinct', 'i64.lt_u': 'bvult', 'i64.gt_u': 'bvugt',
                        'i64.sub': 'bvsub', 'i64.add': 'bvadd'}[line]
            kind = 'bool' if operator in ('distinct', 'bvult', 'bvugt') else 'u64'
            stack.append((kind, f'({operator} {lhs} {rhs})'))
        elif line == 'block':
            require(branch is None and not stack and not stores, 'Unexpected block entry')
            branch = 'open'
        elif line == 'br_if 0':
            condition = pop('bool')
            require(branch == 'open' and not stack and not stores, 'Unexpected branch')
            # A taken branch skips the immediate return and continues after end.
            branch = (condition, locals_.copy())
        elif line == 'return':
            require(isinstance(branch, tuple), 'Unconditional return')
            condition, locals_ = branch
            finish(f'(and {path} (not {condition}))')
            path = f'(and {path} {condition})'
            branch = 'returned'
        elif line == 'end':
            require(branch == 'returned', 'Unexpected fallthrough')
            branch = None
        else:
            raise ValueError(f'Unsupported instruction: {line}')
        if branch == 'returned' and line != 'return':
            raise ValueError('Instructions after return')
    require(branch is None, 'Unclosed block')
    finish(path)
    return paths


def obligations(name, code):
    # Compare modular instructions to a widened, non-wrapping specification.
    debit = name == 'debit'
    update = 'bvsub' if debit else 'bvadd'
    valid = '(and (distinct amount (_ bv0 64)) (bvule amount balance))' if debit else 'fits'
    denied = {0: '(= amount (_ bv0 64))', 1: '(bvugt amount balance)'} if debit else {2: '(not fits)'}
    text = f"""(set-logic QF_BV)
(declare-const balance (_ BitVec 64))
(declare-const amount (_ BitVec 64))
(declare-const tag (_ BitVec 64))
(define-fun wide () (_ BitVec 65) ({update} ((_ zero_extend 1) balance) ((_ zero_extend 1) amount)))
(define-fun fits () Bool (bvule wide (_ bv18446744073709551615 65)))
"""
    queries = []
    for guard, fields in translate(code):
        if fields[0] == 0:
            claim = (f'(and {valid} (= {fields[8]} balance) (= {fields[16]} tag) '
                     f'(= ((_ zero_extend 1) {fields[24]}) wide))')
        else:
            require(fields[0] == 1, 'Unexpected Result tag')
            claim = denied[fields[1]]
        queries.extend([guard, f'(and {guard} (not {claim}))'])
    require(len(queries) == (6 if debit else 4), 'Unexpected path count')
    return text + ''.join(f'(push) (assert {q}) (check-sat) (pop)\n' for q in queries)


def prove(stem, target, out):
    functions_, wabt = extract(stem, target)
    solver = owner.solver_identity(native=True)
    for name, info in functions_.items():
        code = info.pop('instructions')
        old, new = ('i64.sub', 'i64.add') if name == 'debit' else ('i64.lt_u', 'i64.gt_u')
        require(code.count(old) == 1, 'Ambiguous arithmetic mutation')
        for control in (False, True):
            changed = [new if control and s == old else s for s in code]
            query = out / (name + ('-negative' if control else '') + '.smt2')
            query.write_text(obligations(name, changed))
            result = subprocess.run([solver['path'], '-smt2', query], capture_output=True,
                                    text=True, timeout=30, check=True)
            answers = result.stdout.splitlines()
            want = ['sat', 'unsat'] * (3 if name == 'debit' else 2)
            if control:
                # The changed debit miscomputes the successful result. The bad
                # overflow guard can both admit an overflow and refuse a legal sum.
                want[3] = 'sat'
                if name == 'credit':
                    want[1] = 'sat'
            require(not result.stderr and answers == want, f'Unexpected {query.name} results {answers}')
            info[query.stem] = answers
    return dict(decisions=functions_, wasm2wat=wabt, solver=solver)
