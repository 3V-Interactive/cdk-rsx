#!/usr/bin/env python3
"""Check an independent bid example using the consumer CLI and its exported libraries."""
import argparse
import json
from pathlib import Path
import subprocess

from tlc_result import digest, require
from owner_collections import solver_identity

PROOFS = Path(__file__).resolve().parents[1] / 'proofs/dex-bids'
FILES = {
    'Bids.cfg': '57240f40fd8a6c25e676c656183700a80801c08d2e54be725615debcbe56aebb',
    'Bids.tla': 'ae2df63b3e3e5911828657c98d8dc94caf12430ea50e67a387fb1caf14a9db11',
    'Priority.smt2': '8146c27ec4bc636a7b4744adb7c952841f62c7ae101bdbf8de5acf4de909ec2f',
}
WITNESSES = ['NeverReleased', 'NeverMismatch', 'NeverBusy', 'NeverTrap', 'NeverFunds']


def inputs():
    return [Path(__file__), *(PROOFS / name for name in FILES)]


def audit_source():
    require({p.name for p in PROOFS.iterdir()} == set(FILES), 'Unexpected bid design inventory')
    for name, expected in FILES.items():
        path = PROOFS / name
        require(path.is_file() and not path.is_symlink() and digest(path.read_bytes()) == expected,
                f'Unreviewed bid input {name}')


def trace(text):
    """Four complete states, without TLC's timing and queue statistics."""
    states = text.split('State 1: ', 1)[1].split('\n\n', 4)
    require(len(states) == 5 and 'State 4: <Next' in states[3]
            and 'State 5:' not in states[4], 'Expected a three-action trace')
    return states[:4]


def check_backing_failure(code, report, log, witness):
    failure = dict(invariant='Backed', initial=False, actions=['Next'] * 3, log='Safety.log')
    errors = [line for line in log.splitlines() if line.startswith('Error:')]
    require(code == 1 and report['status'] == 'refuted' and report['results'] == []
            and report['counterexample'] == failure
            and errors == ['Error: Invariant Backed is violated.',
                           'Error: The behavior up to this point is:']
            and '\nFinished in ' in log
            and trace(log) == trace(witness), 'Expected the same three-action backing failure')


def run(cli, jar, out):
    audit_source()
    out.mkdir(parents=True, exist_ok=False)
    kit = out / 'kit'
    subprocess.run([cli, 'model', 'export', '--target', 'portable', kit], check=True)
    subprocess.run(['python3', '-EB', kit / 'verification/tools/owner_collections.py',
                    'model', '--output', out / 'laws'], check=True)
    lib = kit / 'verification/proofs/owner-collections'
    files = [lib / 'OwnerCollections.smt2', lib / 'Ordered.smt2', PROOFS / 'Priority.smt2']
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
        proc = subprocess.run([cli, 'model', 'check', '--target', 'portable', '--model', PROOFS / 'Bids.tla',
                               '--config', cfg, '--tlc-jar', jar, '--out-dir', dest, *flags])
        report = json.loads((dest / 'summary.json').read_text())
        require(report['schema'] == 1 and report['module'] == 'Bids'
                and report['target'] == 'portable' and report['importable'] is False
                and report['sourceSha256']['Bids.tla'] == FILES['Bids.tla']
                and report['configSha256'] == digest(config.encode())
                and report['jarSha256'] == digest(jar.read_bytes()), 'Mismatched inputs for ' + name)
        if name == 'underfunded':
            log = (dest / 'Safety.log').read_text()
            # The faulty private-only witness and the joint counterexample
            # must reach exactly the same states, including the final bid.
            witness = (out / 'private/NeverUnderfunded.log').read_text()
            check_backing_failure(proc.returncode, report, log, witness)
            return
        proc.check_returncode()
        rows = report['results']
        require(report['status'] == 'bounded' and 'counterexample' not in report
                and [(r['case'], r['outcome']) for r in rows] ==
                [('Safety', 'bounded'), *((w, 'witness') for w in witnesses)]
                and (rows[0]['statesGenerated'], rows[0]['distinctStates']) == (3185, 199)
                and len(rows[1]['actions']) == 3, 'Unexpected coverage for ' + name)

    config = (PROOFS / 'Bids.cfg').read_text()
    check('correct', config, WITNESSES)
    faulty = config.replace('WrongRelease = FALSE', 'WrongRelease = TRUE')
    check('private', faulty.replace('PrivateOnly Backed', 'PrivateOnly'), ['NeverUnderfunded'])
    print('Expect the joint law to catch the same faulty cancellation', flush=True)
    check('underfunded', faulty, [])
    audit_source()
    report = dict(schema=1, target='portable', status='bounded', importable=False, solver=solver, inputs=FILES,
                  scope='Two-slot bid design and separate three-bid symbolic selection',
                  smtSha256=digest(smt), control='Backed')
    (out / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('cli', 'jar', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    run(args.cli.resolve(), args.jar.resolve(), args.output.resolve())
