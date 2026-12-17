#!/usr/bin/env python3
"""Check an independent bid example using the consumer CLI and its exported libraries."""
import argparse
import json
from pathlib import Path
import subprocess

from tlc_result import digest, require
from owner_collections import solver_identity

DESIGN = Path(__file__).resolve().parents[1] / 'proofs/dex-bids'
WITNESSES = ['NeverReleased', 'NeverMismatch', 'NeverBusy', 'NeverTrap', 'NeverFunds']


def trace(text):
    """Four complete states, without TLC's timing and queue statistics."""
    states = text.split('State 1: ', 1)[1].split('\n\n', 4)
    require(len(states) == 5 and 'State 4: <Next' in states[3]
            and 'State 5:' not in states[4], 'Expected a three-action trace')
    return states[:4]


def run(cli, jar, out):
    out.mkdir(parents=True, exist_ok=False)
    kit = out / 'kit'
    subprocess.run([cli, 'model', 'export', '--target', 'portable', kit], check=True)
    subprocess.run(['python3', '-EB', kit / 'verification/tools/owner_collections.py',
                    'model', '--output', out / 'laws'], check=True)
    lib = kit / 'verification/proofs/owner-collections'
    files = [lib / 'OwnerCollections.smt2', lib / 'Ordered.smt2', DESIGN / 'Priority.smt2']
    solver = solver_identity(False)
    smt = b'\n'.join(path.read_bytes() for path in files)
    result = subprocess.run([solver['path'], '-in'], input=smt, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, timeout=60)
    (out / 'priority.log').write_bytes(result.stdout)
    require(result.returncode == 0 and result.stdout.decode().splitlines() ==
            ['sat', 'unsat', 'sat', 'unsat', 'sat', 'sat'], 'Unexpected price or FIFO decision')

    def check(name, config, witnesses):
        dest = out / name
        cfg = out / (name + '.cfg')
        cfg.write_text(config)
        flags = [item for witness in witnesses for item in ('--witness', witness)]
        proc = subprocess.run([cli, 'model', 'check', '--target', 'portable', '--model', DESIGN / 'Bids.tla',
                               '--config', cfg, '--tlc-jar', jar, '--out-dir', dest, *flags])
        if name == 'underfunded':
            log = (dest / 'Safety.log').read_text()
            # The faulty private-only witness and the joint counterexample
            # must reach exactly the same states, including the final bid.
            witness = (out / 'private/NeverUnderfunded.log').read_text()
            errors = [line for line in log.splitlines() if line.startswith('Error:')]
            require(proc.returncode != 0 and not (dest / 'summary.json').exists()
                    and errors == ['Error: Invariant Backed is violated.',
                                   'Error: The behavior up to this point is:']
                    and trace(log) == trace(witness), 'Expected the same three-action backing failure')
            return
        proc.check_returncode()
        report = json.loads((dest / 'summary.json').read_text())
        rows = report['results']
        require(report['target'] == 'portable' and report['importable'] is False and report['status'] == 'bounded'
                and [(r['case'], r['outcome']) for r in rows] ==
                [('Safety', 'bounded'), *((w, 'witness') for w in witnesses)]
                and (rows[0]['statesGenerated'], rows[0]['distinctStates']) == (3185, 199)
                and len(rows[1]['actions']) == 3, 'Unexpected coverage for ' + name)

    config = (DESIGN / 'Bids.cfg').read_text()
    check('correct', config, WITNESSES)
    faulty = config.replace('WrongRelease = FALSE', 'WrongRelease = TRUE')
    check('private', faulty.replace('PrivateOnly Backed', 'PrivateOnly'), ['NeverUnderfunded'])
    print('Expect the joint law to catch the same faulty cancellation', flush=True)
    check('underfunded', faulty, [])
    report = dict(schema=1, target='portable', status='bounded', importable=False, solver=solver,
                  scope='Two-slot bid design and separate three-bid symbolic selection',
                  smtSha256=digest(smt), control='Backed')
    (out / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('cli', 'jar', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    run(args.cli.resolve(), args.jar.resolve(), args.output.resolve())
