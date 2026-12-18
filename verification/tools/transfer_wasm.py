"""Check the decisions and their caller inside a prepared transfer canister.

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
SKIP_AMOUNT = 17


def functions(wat):
    # WABT's default unfolded text, excluding import declarations.
    return re.findall(r'^  \(func .*?(?=^  \(|\Z)', wat, flags=re.M | re.S)


def checked_body(images, info, wat):
    """Bind the WABT function index and both binary bodies to the origin map."""
    index = info['function_index']
    require(info['kind'] == 'rust' and wat.startswith(f'  (func (;{index};) '),
            f'Unexpected function at index {index}')
    for label, image in images.items():
        body = image[int(info[label + '_body_start']):int(info[label + '_body_end'])]
        require(body and digest(body) == info['body_sha256'], f'Changed function {index} in {label}')
    header, *lines = wat.rstrip().splitlines()
    require(lines and lines[-1].endswith(')'), f'Incomplete function {index}')
    lines[-1] = lines[-1][:-1]
    # Keep every br_table depth when stripping WABT's interspersed labels.
    return header, [' '.join(re.sub(r';;.*|\(;.*?;\)', '', s).split()) for s in lines]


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
        header, instructions = checked_body(images, info, bodies[position])
        signature = ' '.join([pointer] * 3)
        require(re.fullmatch(rf'  \(func \(;{index};\) \(type \d+\) \(param {signature}\)', header),
                f'Unexpected {name} ABI')
        callers = [i for i, b in enumerate(bodies) if re.search(rf'^ +call {index}\)?$', b, flags=re.M)]
        require(len(callers) == 1, 'Expected one direct caller of ' + name)
        found[name] = dict(index=index, body=info['body_sha256'], instructions=instructions,
                           caller=origin['functions'][callers[0]]['function_index'])
    require(found['credit']['caller'] == found['debit']['caller'], 'Different decision callers')
    caller, = [i for i, row in enumerate(entries) if row['function_index'] == found['debit']['caller']]
    header, code = checked_body(images, entries[caller], bodies[caller])
    require(header.endswith(f'(param {pointer}) (result i32)') and
            '10move_units' in named[caller].split()[1], 'Unexpected move_units caller')
    helpers = {}
    for symbol in ('7Context4loan', '7Context6unloan', '13cdk_rsx_store5fatal'):
        i, = [i for i, body in enumerate(named) if body.split()[1].endswith(symbol)]
        checked_body(images, entries[i], bodies[i])
        helpers[symbol] = f"call {entries[i]['function_index']}"
    installation = check_caller(code, pointer, found, helpers)
    installation.update(index=entries[caller]['function_index'], body=entries[caller]['body_sha256'])
    return found, installation, digest(Path(tool).read_bytes())


class IncompleteInstall(ValueError):
    """The success marker is reachable without an ordered pair of writes."""

    def __init__(self, step, total):
        super().__init__(f'Success after {step}/{total} milestones')
        self.step = step


def ordered_paths(code, start, success, milestones):
    """Check all syntactic paths through the acyclic dispatch slice.

    Each milestone marks an instruction, or one specific branch edge. Ignore
    branch feasibility to overapproximate paths, including every br_table arm.
    An exit from the slice supplies no evidence for the success marker.
    """
    targets, blocks = {}, []
    for pc in reversed(range(start, success)):
        op, *args = code[pc].split()
        if op == 'end':
            blocks.append(pc + 1)
        elif op == 'block':
            if blocks:
                blocks.pop()
        elif op in ('br', 'br_if', 'br_table'):
            depths = [int(arg) for arg in args]
            require(depths and (op == 'br_table' or len(depths) == 1), 'Unexpected branch')
            targets[pc] = {blocks[-1 - d] if d < len(blocks) else None for d in depths}
        elif op != 'unreachable':
            require(re.fullmatch(r'call|select|local\.(get|set|tee)|i(32|64)\.'
                                 r'(const|load|load8_u|store|add|mul|wrap_i64|eqz?|ne|[lg][te]_[su])', op),
                    f'Unsupported caller instruction {op}')
    require(len(milestones) == len(set(pc for pc, _ in milestones)), 'Overlapping milestones')
    required = {pc: (step, edge) for step, (pc, edge) in enumerate(milestones)}
    todo, seen = [(start, 0)], set()
    while todo:
        pc, step = todo.pop()
        if pc is None or (pc, step) in seen:
            continue
        seen.add((pc, step))
        if pc == success:
            if step != len(milestones):
                raise IncompleteInstall(step, len(milestones))
            continue
        edges = [(dest, 'taken') for dest in targets.get(pc, ())]
        if code[pc] != 'unreachable' and (pc not in targets or code[pc].startswith('br_if ')):
            edges.append((pc + 1, 'fallthrough'))
        for dest, edge in edges:
            expected, direction = required.get(pc, (-1, 'unused'))
            advance = direction in (None, edge)
            require(not advance or step == expected, 'Out-of-order decision or plan installation')
            todo.append((dest, step + int(advance)))
    require((success, len(milestones)) in seen, 'Unreachable success marker')


def check_counter_stores(code, ptr, counters):
    # Recognize the complete RefCell store operands. Checking a local at a
    # fixed distance from the store can mistake a value for its destination.
    expected = []
    for owner, borrow, shared in counters:
        # Prepare a shared loan and drop it on the three compiled exit paths.
        expected.append([owner, borrow, f'{ptr}.const 1', f'{ptr}.add'])
        expected.extend([[shared, shared, f'{ptr}.load', f'{ptr}.const -1', f'{ptr}.add']] * 3)
        # Acquire and release the exclusive loan during installation.
        expected.append([owner, f'{ptr}.const -1'])
        expected.append([owner, owner, f'{ptr}.load', f'{ptr}.const 1', f'{ptr}.add'])
    for pc, op in enumerate(code):
        if op == f'{ptr}.store':
            operands = next((seq for seq in expected if pc >= len(seq) and code[pc-len(seq):pc] == seq), None)
            require(operands is not None, 'Unexpected counter store')
            expected.remove(operands)
    require(not expected, 'Missing counter store')


def caller_flow(code, ptr, decisions, helpers):
    """Recognize this fixture's ABI, then follow its actual control-flow edges."""
    amount = 96 if ptr == 'i64' else 48
    result = amount + 8
    frame = 'local.get 1'
    start = code.index(f'i64.store offset={amount}')
    require(code[start-3:start] == [frame, 'local.get 3', 'i64.load'], 'Unexpected request setup')
    markers = [i for i in range(start, len(code)) if code[i] == 'i32.const 255']
    require(len(markers) == 1, 'Expected one local success marker')
    success, = markers
    require(code[success+1].startswith('local.set ') and code[success+2].startswith('br '),
            'Unexpected success marker')
    stores = [i for i in range(start + 1, success) if code[i] == 'i64.store offset=8']
    require(len(stores) == 2, 'Expected exactly two balance installs')
    calls = [f"call {decisions[name]['index']}" for name in ('debit', 'credit')]
    for line in code[start+1:success]:
        if line.startswith('call '):
            require(line in calls or line in helpers.values(), 'Unknown dispatch helper')
        if '.store' in line:
            require(line in (f'{ptr}.store', 'i64.store offset=8'), 'Unexpected caller write')
        require(line not in ('local.set 1', 'local.tee 1'), 'Reassigned stack frame')

    def unchanged(local, begin, end):
        writes = {f'local.set {local}', f'local.tee {local}'}
        require(local.isdecimal() and writes.isdisjoint(code[begin:end]), 'Clobbered plan or owner local')

    def captures(begin, end, field):
        load = f'i64.load offset={result + field}'
        matches = [i for i in range(begin, end) if code[i-1:i+1] == [frame, load]]
        require(len(matches) == 1, f'Missing or ambiguous plan load at offset {field}')
        pc, = matches
        require(code[pc+1].startswith('local.set '), 'Missing captured plan field')
        return pc + 1, code[pc+1].split()[1]

    debit, credit = [code.index(call) for call in calls]
    require(start < debit < credit < stores[0] < stores[1] < success, 'Unexpected transfer order')
    milestones, installs, owners, counters = [], [], [], []
    for call, limit, write in zip((debit, credit), (credit, stores[0]), stores, strict=True):
        args = call - (12 if ptr == 'i64' else 10)
        require(code.count(code[call]) == 1 and
                code[args:args+3] == [frame, f'{ptr}.const {result}', f'{ptr}.add'] and
                code[call-4:call] == ['select', frame, f'{ptr}.const {amount}', f'{ptr}.add'],
                'Decision does not share the expected request and result slots')
        guard = call + (8 if call == debit else 5)
        require(code[guard-4:guard] == [frame, f'i32.load8_u offset={result}', 'i32.const 1', 'i32.ne']
                and code[guard].startswith('br_if ') and
                code[guard+1:guard+3] == [frame, f'i32.load8_u offset={result+1}'] and
                code[guard+3] == code[success+1], 'Unexpected decision result test')
        milestones.extend([(call, None), (guard, 'taken')])
        next_pc, next_balance = captures(call, limit, 24)
        tag_pc, tag = captures(call, limit, 16)
        balance_pc, balance = captures(call, limit, 8)
        for pc, local in ((next_pc, next_balance), (tag_pc, tag), (balance_pc, balance)):
            unchanged(local, pc+1, write)
            milestones.append((pc, None))
        owner_get = code[write-2]
        require(owner_get.startswith('local.get ') and code[write-1] == f'local.get {next_balance}',
                'Wrong next balance')
        owner_local = owner_get.split()[1]
        owners.append(owner_local)
        # Both loan variants form the payload address from the same owner base.
        address = [owner_get, f'{ptr}.const 8', f'{ptr}.add']
        locations = [i for i in range(start, args) if code[i:i+3] == address]
        require(len(locations) == 2, 'Unexpected owner payload binding')
        unchanged(owner_local, locations[0], write)
        first, second = [code[i+3].removeprefix('local.set ') for i in locations]
        require(first.isdecimal() and second.isdecimal() and first != second, 'Missing owner locals')
        require(code[locations[0]+4:locations[0]+6] == [owner_get, f'local.set {second}'] and
                code[locations[0]+8:locations[0]+10] == [f'{ptr}.const 0', f'local.set {first}'],
                'Unexpected loan pointer alternatives')
        unchanged(first, locations[1]+4, call)
        unchanged(second, locations[1]+4, call)
        # On wasm32 the temporary holding the old count can differ from
        # the local that receives the counter address for the eventual drop.
        reads = [pc for pc in range(start, locations[0]) if code[pc:pc+2] == [owner_get, f'{ptr}.load']]
        require(len(reads) == 1 and code[reads[0]+2].startswith('local.set '), 'Missing counter read')
        borrow = code[reads[0]+2].split()[1]
        unchanged(borrow, reads[0]+3, locations[0])
        counters.append((owner_get, f'local.get {borrow}', f'local.get {second}'))
        a, b = f'local.get {first}', f'local.get {second}'
        select = ([b, a, a, 'i64.eqz', code[call-5]] if ptr == 'i64' else [a, b, a])
        require(code[args+3:call-4] == select and (ptr != 'i64' or code[call-5].startswith('local.tee ')),
                'Unexpected owner selection')
        for field, local in ((8, balance), (16, tag)):
            test = [owner_get, f'i64.load offset={field}', f'local.get {local}', 'i64.ne']
            checks = [i+4 for i in range(credit, write) if code[i:i+4] == test]
            require(len(checks) == 1 and code[checks[0]].startswith('br_if '),
                    f'Missing or ambiguous original-account guard at offset {field}')
            pc, = checks
            installs.append((pc, 'fallthrough'))
        installs.append((write, None))
    require(owners[0] != owners[1], 'Both installs use the same local')
    check_counter_stores(code[start+1:success], ptr, counters)
    milestones.extend(installs)
    ordered_paths(code, start, success, milestones)
    return dict(ownerLocals=owners, amountOffset=amount, resultOffset=result,
                storeInstructions=stores, milestones=len(milestones))


def check_caller(code, ptr, decisions, helpers):
    observed = caller_flow(code, ptr, decisions, helpers)
    # Wrap just the second store and its operands in a conditional block.
    # An amount outside the installed histories can now bypass that write.
    write = observed['storeInstructions'][1]
    skip = ['block', 'local.get 1', f"i64.load offset={observed['amountOffset']}",
            f'i64.const {SKIP_AMOUNT}', 'i64.eq', 'br_if 0']
    changed = code[:write-2] + skip + code[write-2:write+1] + ['end'] + code[write+1:]
    try:
        caller_flow(changed, ptr, decisions, helpers)
    except IncompleteInstall as error:
        require(error.step == observed['milestones'] - 1, 'Expected only a missing credit store')
        return dict(observed, skippedCreditRejected=True, skipAmount=SKIP_AMOUNT)
    raise ValueError('Caller accepted skipped credit')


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


def obligations(name, code, *, witness=False):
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
    queries, accepted = [], []
    for guard, fields in translate(code):
        if fields[0] == 0:
            accepted.append(guard)
            claim = (f'(and {valid} (= {fields[8]} balance) (= {fields[16]} tag) '
                     f'(= ((_ zero_extend 1) {fields[24]}) wide))')
        else:
            require(fields[0] == 1, 'Unexpected Result tag')
            claim = denied[fields[1]]
        queries.extend([guard, f'(and {guard} (not {claim}))'])
    require(len(queries) == (6 if debit else 4), 'Unexpected path count')
    if witness:
        # Ensure the caller control is enabled by both real decisions.
        guard, = accepted
        queries.append(f'(and {guard} (= amount (_ bv{SKIP_AMOUNT} 64)) '
                       f'(= balance (_ bv{20 if debit else 0} 64)))')
    return text + ''.join(f'(push) (assert {q}) (check-sat) (pop)\n' for q in queries)


def prove(stem, target, out):
    functions_, caller, wabt = extract(stem, target)
    solver = owner.solver_identity(native=True)
    for name, info in functions_.items():
        code = info.pop('instructions')
        old, new = ('i64.sub', 'i64.add') if name == 'debit' else ('i64.lt_u', 'i64.gt_u')
        require(code.count(old) == 1, 'Ambiguous arithmetic mutation')
        for control in (False, True):
            changed = [new if control and s == old else s for s in code]
            query = out / (name + ('-negative' if control else '') + '.smt2')
            query.write_text(obligations(name, changed, witness=not control))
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
            else:
                want.append('sat')
            require(not result.stderr and answers == want, f'Unexpected {query.name} results {answers}')
            info[query.stem] = answers
    return dict(decisions=functions_, caller=caller, wasm2wat=wabt, solver=solver)
