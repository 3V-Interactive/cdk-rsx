"""Extra reachability checks and deliberate faults in the IC market starter."""
import re

from tlc_result import require

WITNESSES = ('NeverSettled', 'NeverReconciledSale', 'NeverRejected', 'NeverDuplicate',
             'NeverBusy', 'NeverRolledBack')
CONTROLS = dict(ShipOnAck='PaidBeforeSale', ShipOnTimeout='PaidBeforeSale',
                LeakRefusal='OwnerIsolation', LeakTrap='OwnerIsolation',
                Clobber='OwnerIsolation', MissReserve='Conservation')
PREFLIGHT = ('HiddenRead', 'WrongRefusal')


def audit(files):
    example = files['Market.tla'].decode()
    require(tuple(re.findall(r'^(Never\w+) ==', example, re.M)) == WITNESSES
            and set(re.findall(r'Fault = "(\w+)"', example)) == set(CONTROLS),
            'Marketplace witnesses or controls changed')


def census(row):
    require(row['distinctStates'] == 766, 'Marketplace state census changed')


def controls(text, invariants):
    for name, target in CONTROLS.items():
        require(target in invariants and text.count('Fault = "None"') == 1,
                f'Missing market control {name}')
        yield name, text.replace('Fault = "None"', f'Fault = "{name}"'), target
    for name in PREFLIGHT:
        yield name, text, None


def sources(files, case):
    modules = {name: body for name, body in files.items() if name.endswith('.tla')}
    if case == 'HiddenRead':
        # Capture a variable outside both the action and inventory through INSTANCE.
        modules['MarketReducers.tla'] = modules['MarketReducers.tla'].replace(
            b'EXTENDS Naturals', b'EXTENDS Naturals\nVARIABLE pending').replace(
            b'IF stock.available', b'IF pending \\/ stock.available')
        modules['Market.tla'] = modules['Market.tla'].replace(
            b'INSTANCE MarketReducers', b'INSTANCE MarketReducers WITH pending <- tx.pending')
    if case == 'WrongRefusal':
        modules['Market.tla'] = modules['Market.tla'].replace(b'"Unauthorized"', b'"Duplicate"', 1)
    return modules


def check_preflight(name, code, transcript):
    errors = re.findall(r'^Error: (.*)$', transcript, re.M)
    if name == 'HiddenRead':
        found = (code == 150 and errors == ['Parsing or semantic analysis failed.']
                 and re.findall(r'^\*\*\* Errors: (\d+)$', transcript, re.M) == ['1']
                 and re.search(r'of module Market\s+Level error: assumptions must be level 0 '
                               r'\(Constant\),\s+but this one has level 1\.', transcript))
    else:
        found = (code == 10 and len(errors) == 1 and re.fullmatch(
            r'Assumption line \d+, col \d+ to line \d+, col \d+ of module Market is false\.', errors[0]))
    require(found and 'Computing initial states' not in transcript,
            f'{name}: missing designated preflight failure')
