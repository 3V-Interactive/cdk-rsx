#!/usr/bin/env python3
"""Check applications against a standalone CLI without embedding their peer models."""
import argparse
import json
from pathlib import Path
import re
import subprocess

import app_kit
import icrc_history
import icrc_ledger

from async_delivery import digest, require

PROOFS = Path(__file__).resolve().parents[1] / 'proofs/peer-payment'
LEDGER = icrc_ledger.PROOFS / 'ICRCLedger.tla'
CHECKOUT = PROOFS / 'Checkout.tla'
WITNESSES = ('NeverRecovered', 'NeverExpiredRetry', 'NeverLate',
             'NeverDropped', 'NeverReleased', 'NeverSkipped')
FAULTS = {'Refresh': 'Once', 'ExpiryProvesMiss': 'NoDoublePayout',
          'RefundOnTrap': 'NoDoublePayout', 'Overtake': 'Ordered'}


def inputs():
    return [Path(__file__), CHECKOUT, CHECKOUT.with_suffix('.cfg'),
            *icrc_ledger.inputs(), *icrc_history.inputs(), *app_kit.inputs()]


def audit_source():
    files, jar_hash, _, cfg = app_kit.design(CHECKOUT, None, [LEDGER])
    require(icrc_ledger.audit_source()[2] == icrc_history.audit_source()[2] == jar_hash,
            'Provider examples require different verifiers')
    source = files[CHECKOUT.name].decode()
    require(cfg.decode().split() == ['INIT', 'Init', 'NEXT', 'Next', 'CONSTANT', 'Fault', '=', '"None"',
                                    'INVARIANTS', 'Ordered', 'Once', 'PaidHasReceipt', 'NoDoublePayout', 'Balances']
            and tuple(re.findall(r'^(Never\w+) ==', source, re.M)) == WITNESSES
            and set(re.findall(r'Fault = "(\w+)"', source)) == set(FAULTS),
            'Payment invariants, witnesses or controls changed')
    return {path: digest(path.read_bytes()) for path in inputs()}


def run(cli, jar, out):
    before = audit_source()
    out.mkdir(parents=True, exist_ok=False)
    kit = out / 'kit'
    subprocess.run([cli, 'model', 'export', kit], cwd=out, check=True)
    require(not any('icrc' in path.name.lower() or path.name in ('Checkout.tla', 'Checkout.cfg')
                    for path in kit.rglob('*')), 'Example peer rules leaked into the SDK')

    def check(file, count, witnesses, *, peer=None):
        target = out / file.stem
        flags = ['--module', peer] if peer else []
        flags += [item for name in witnesses for item in ('--witness', name)]
        subprocess.run([cli, 'model', 'check', '--model', file, '--tlc-jar', jar,
                        '--out-dir', target, *flags], cwd=out, check=True)
        report = json.loads((target / 'summary.json').read_text())
        rows = report['results']
        require(report['status'] == 'bounded' and report['importable'] is False
                and rows[0]['distinctStates'] == count
                and [(r['case'], r['outcome']) for r in rows] ==
                [('Safety', 'bounded'), *((w, 'witness') for w in witnesses)],
                f'Incomplete application check in {target}')
        for path in [*file.parent.glob('*.tla'), *([peer] if peer else [])]:
            require(report['sourceSha256'].get(path.name) == digest(path.read_bytes()),
                    f'Missing or stale application module {path}')
            require(path.stem in report['loadedModules'], f'Unused application module {path}')

    check(LEDGER.with_name('LedgerDesk.tla'), 255, ['NeverSpent', 'NeverRace'])
    check(icrc_history.PROOFS / 'HistoryReader.tla', 744,
          ['NeverArchivedRead', 'NeverFork', 'NeverExtended'])
    check(CHECKOUT, 1143, WITNESSES, peer=LEDGER)
    # An expected fault is a failing app check with one specific invariant
    # violation. Syntax errors, timeouts and missing imports cannot substitute.
    config = CHECKOUT.with_suffix('.cfg').read_text()
    for fault, law in FAULTS.items():
        cfg = out / (fault + '.cfg')
        cfg.write_text(config.replace('"None"', f'"{fault}"'))
        target = out / fault
        proc = subprocess.run([cli, 'model', 'check', '--model', CHECKOUT, '--module', LEDGER,
                               '--tlc-jar', jar, '--config', cfg, '--out-dir', target],
                              cwd=out, stderr=subprocess.PIPE, text=True)
        log = (target / 'Safety.log').read_text()
        errors = [line for line in log.splitlines() if line.startswith('Error:')]
        require(proc.returncode != 0 and not (target / 'summary.json').exists()
                and errors == [f'Error: Invariant {law} is violated.',
                               'Error: The behavior up to this point is:']
                and 'State 3: <' in log, f'{fault}: missing {law} counterexample: {proc.stderr}')
        print(f'{fault}: expected violation of {law}', flush=True)
    require(before == audit_source(), 'Payment inputs changed during the rehearsal')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('cli', 'jar', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    run(args.cli.resolve(), args.jar.resolve(), args.output.resolve())
