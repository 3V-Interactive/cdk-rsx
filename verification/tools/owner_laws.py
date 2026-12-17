#!/usr/bin/env python3
"""Check nested private owner laws, reachable outcomes and faulty compositions."""
import argparse
import json
from pathlib import Path
import subprocess

import app_kit
from async_delivery import digest, require, validate

PROOFS = Path(__file__).resolve().parents[1] / 'proofs/nested-owner'
# Shortest path lengths include turning on compact display. Run each
# invariant separately so another fault cannot satisfy a control.
WITNESSES = {'NeverCommitted': 3, 'NeverStopped': 2}
CONTROLS = {'PrivateLaw': 2, 'JointLaw': 1, 'ChildLaw': 1, 'OwnerOrder': 1,
            'LocalFrame': 2, 'RecordedFrame': 2,
            'RefusalOrder': 2, 'LocalRefusal': 2, 'BusyFrame': 2, 'TrapFrame': 2}


def snapshot():
    files, pin = app_kit.audit_source()
    modules = {name: files[name] for name in ('OwnerLaws.tla', 'Rechain.tla', 'ICRules.tla')}
    for name in ('Nested.tla', 'OwnerChecks.tla'):
        require(name not in files, f'Conflicting module {name}')
        modules[name] = (PROOFS / name).read_bytes()
    tools = {**app_kit.tool_hashes(), 'owner_laws.py': digest(Path(__file__).read_bytes())}
    return modules, pin, tools


def run(jar, output):
    modules, pin, tools = snapshot()
    require(digest(jar.read_bytes()) == pin, 'TLC jar digest mismatch')
    output.mkdir(parents=True, exist_ok=False)
    results = []
    for name, depth in {'Safety': 0, **WITNESSES, **CONTROLS}.items():
        config = 'INIT Init\nNEXT Next\nINVARIANTS Safety\n'
        if depth:
            config += f'  {name}\n'
        code, transcript = app_kit.execute(jar, output, modules, 'OwnerChecks', name, config)
        row = validate(name, name if depth else None, code, transcript)
        require('Finished in ' in transcript, f'{name}: truncated TLC output')
        if depth:
            require(sorted(row['actions']) == ['Preference'] + ['Publish'] * (depth - 1),
                    f'{name}: unexpected counterexample path')
            outcome = 'witness' if name in WITNESSES else 'control'
        else:
            require((row['statesGenerated'], row['distinctStates']) == (1481, 74),
                    'Nested owner state or action census changed')
            outcome = 'bounded'
        results.append({**row, 'outcome': outcome, 'configSha256': digest(config.encode())})
        print(f"{name}: {outcome}, {row['distinctStates']} distinct states", flush=True)
    require((modules, pin, tools) == snapshot() and digest(jar.read_bytes()) == pin,
            'Owner models, kit or tools changed during execution')
    report = dict(schema=1, status='bounded', module='OwnerChecks', scope='finite nested owner design only',
                  importable=False, jarSha256=pin, toolSha256=tools,
                  sourceSha256={k: digest(v) for k, v in modules.items()}, results=results)
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve())
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Owner law check failed: {error}. See {args.output}\n')
