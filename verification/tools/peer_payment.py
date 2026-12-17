#!/usr/bin/env python3
"""Exercise optional SDK token models and an independent app-owned peer."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tomllib

import app_kit
import icrc_history
import icrc_ledger

from async_delivery import digest, require

PROOFS = Path(__file__).resolve().parents[1] / 'proofs/peer-payment'
CATALOG = PROOFS.parents[1] / 'contracts/standards.toml'
LEDGER = icrc_ledger.PROOFS / 'ICRCLedger.tla'
CHECKOUT = PROOFS / 'Checkout.tla'
PAIRED = PROOFS / 'PairedOrders.tla'
RECOVERY = PROOFS.parent / 'app-kit/Recovery.tla'
WITNESSES = ('NeverRecovered', 'NeverExpiredRetry', 'NeverLate',
             'NeverDropped', 'NeverReleased', 'NeverSkipped')
FAULTS = {'Refresh': ('Once', 5), 'ExpiryProvesMiss': ('NoDoublePayout', 7),
          'RefundOnTrap': ('NoDoublePayout', 2), 'Overtake': ('Ordered', 4)}
PAIRED_WITNESSES = ('NeverSeparate', 'NeverInterleaved', 'NeverRetry',
                    'NeverHeld', 'NeverLateCommit', 'NeverFenced')
PAIRED_FAULTS = {
    'WrongPayee': ('Balances', 1), 'PayAfterFence': ('Balances', 2),
    'TrustBody': ('Authenticated', 1), 'ReleaseUnseen': ('FinalRelease', 1),
    'MatchAmount': ('Authenticated', 2), 'IgnorePayload': ('Authenticated', 1),
    'ReplayPost': ('SinglePost', 3), 'ReuseIndex': ('UniqueReceipt', 4),
}


def inputs():
    return [Path(__file__), CATALOG, CHECKOUT, CHECKOUT.with_suffix('.cfg'), PAIRED, PAIRED.with_suffix('.cfg'),
            *icrc_ledger.inputs(), *icrc_history.inputs(), *app_kit.inputs('ic')]


def audit_source():
    examples = tomllib.loads(CATALOG.read_text())['icrc']['examples']
    ledger_pin, history_pin = icrc_ledger.audit_source()[2], icrc_history.audit_source()[2]
    for model, witnesses, faults, invariants in [
            (CHECKOUT, WITNESSES, FAULTS, 'Ordered Once PaidHasReceipt NoDoublePayout Balances'),
            (PAIRED, PAIRED_WITNESSES, PAIRED_FAULTS,
             'Authenticated UniqueReceipt SinglePost FinalRelease ExactReceipt Balances')]:
        for path in (model, model.with_suffix('.cfg')):
            require(path.relative_to(PROOFS.parents[1]).as_posix() in examples,
                    f'Missing optional payment example {path.name}')
        files, jar_hash, _, cfg = app_kit.design(model, None, standards=['icrc'], target='ic')
        require(ledger_pin == history_pin == jar_hash, 'Provider examples require different verifiers')
        source = files[model.name].decode()
        require(cfg.decode().split() == ['INIT', 'Init', 'NEXT', 'Next', 'CONSTANT', 'Fault', '=', '"None"',
                                         'INVARIANTS', *invariants.split()]
                and tuple(re.findall(r'^(Never\w+) ==', source, re.M)) == witnesses
                and set(re.findall(r'Fault = "(\w+)"', source)) == set(faults),
                f'{model.stem} invariants, witnesses or controls changed')
    return {path: digest(path.read_bytes()) for path in inputs()}


def check_fault(model, fault, config, target, code):
    law, depth = (FAULTS if model == CHECKOUT else PAIRED_FAULTS)[fault]
    report = json.loads((target / 'summary.json').read_text())
    log = (target / 'Safety.log').read_text()
    # The model checker retains a structured refutation even on a nonzero
    # exit. Require the exact law, trace depth and matching raw TLC evidence.
    errors = re.findall(r'^Error: (.*)$', log, re.M)
    steps = re.findall(r'^State (\d+): <(\w+)', log, re.M)
    trace = dict(invariant=law, initial=False, actions=[name for _, name in steps[1:]], log='Safety.log')
    require(code == 1 and report['status'] == 'refuted' and report['importable'] is False
            and report['target'] == 'ic' and report['standards'] == ['icrc']
            and report['module'] == model.stem and report['sourceSha256'][model.name] == digest(model.read_bytes())
            and report['configSha256'] == digest(config) and report['counterexample'] == trace
            and errors == [f'Invariant {law} is violated.', 'The behavior up to this point is:']
            and [int(n) for n, _ in steps] == list(range(1, depth + 2))
            and re.search(r'^Finished in ', log, re.M),
            f'{fault}: missing {law} counterexample')


def run(cli, jar, out):
    before = audit_source()
    out.mkdir(parents=True, exist_ok=False)
    kit = out / 'kit'
    subprocess.run([cli, 'model', 'export', kit], cwd=out, check=True)
    expected = {p.name: p for p in before if p.suffix in ('.tla', '.cfg')
                and p.parent in (icrc_ledger.PROOFS, icrc_history.PROOFS, PROOFS)}
    require(not (kit / 'verification/standards').exists()
            and not any(p.name in expected for p in kit.rglob('*')), 'Token models in the default kit')
    selected = out / 'selected'
    subprocess.run([cli, 'model', 'export', selected, '--standard', 'icrc'], cwd=out, check=True)
    group = selected / 'verification/standards/icrc'
    examples = group / 'examples'
    library = {p.name for p in app_kit.standard_paths(['icrc'], 'ic')}
    require({p for p in group.rglob('*') if p.is_file()} ==
            {group / 'modules.toml', *(group / n for n in library), *(examples / n for n in expected.keys() - library)},
            'Unexpected files in the exported ICRC family')
    for name, source in expected.items():
        path = (group if name in library else examples) / name
        require(path.read_bytes() == source.read_bytes(), f'Missing or stale ICRC export {name}')

    def check(file, count, witnesses, imports, *, custom=False):
        target = out / ('Custom' if custom else file.stem)
        flags = ['--module', LEDGER] if custom else ['--standard', 'icrc']
        flags += [item for name in witnesses for item in ('--witness', name)]
        subprocess.run([cli, 'model', 'check', '--model', file, '--tlc-jar', jar,
                        '--out-dir', target, *flags], cwd=out, check=True)
        report = json.loads((target / 'summary.json').read_text())
        rows = report['results']
        require(report['target'] == 'ic' and report['status'] == 'bounded' and report['importable'] is False
                and report['standards'] == ([] if custom else ['icrc'])
                and set(report['loadedModules']) & {Path(n).stem for n in library} == set(imports)
                and rows[0]['distinctStates'] == count
                and [(r['case'], r['outcome']) for r in rows] ==
                [('Safety', 'bounded'), *((w, 'witness') for w in witnesses)],
                f'Incomplete application check in {target}')
        dependencies = [file, *(expected[name + '.tla'] for name in imports)]
        if file.name == PAIRED.name:
            dependencies.append(RECOVERY)
        for path in dependencies:
            require(report['sourceSha256'].get(path.name) == digest(path.read_bytes()),
                    f'Missing or stale application module {path}')
            require(path.stem in report['loadedModules'], f'Unused application module {path}')

    check(examples / 'LedgerDesk.tla', 264, ['NeverSpent', 'NeverRace'], ['ICRCLedger'])
    check(examples / 'HistoryReader.tla', 744,
          ['NeverArchivedRead', 'NeverFork', 'NeverExtended'], ['ICRCHistory'])
    check(examples / 'Checkout.tla', 1143, WITNESSES, ['ICRCLedger'])
    check(examples / 'PairedOrders.tla', 685, PAIRED_WITNESSES, ['ICRCLedger'])
    check(CHECKOUT, 1143, ['NeverLate'], ['ICRCLedger'], custom=True)
    # An expected fault is a failing app check with one specific invariant
    # violation. Syntax errors, timeouts and missing imports cannot substitute.
    for model, faults in [(CHECKOUT, FAULTS), (PAIRED, PAIRED_FAULTS)]:
        config = model.with_suffix('.cfg').read_text()
        for fault, (law, _) in faults.items():
            cfg = out / (fault + '.cfg')
            settings = config.replace('"None"', f'"{fault}"').encode()
            cfg.write_bytes(settings)
            target = out / fault
            proc = subprocess.run([cli, 'model', 'check', '--model', model, '--standard', 'icrc',
                                   '--tlc-jar', jar, '--config', cfg, '--out-dir', target],
                                  cwd=out, stderr=subprocess.PIPE, text=True)
            require((target / 'summary.json').is_file(), f'{fault}: missing refutation: {proc.stderr}')
            check_fault(model, fault, settings, target, proc.returncode)
            print(f'{fault}: expected violation of {law}', flush=True)
    require(before == audit_source(), 'Payment inputs changed during the rehearsal')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('cli', 'jar', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    run(args.cli.resolve(), args.jar.resolve(), args.output.resolve())
