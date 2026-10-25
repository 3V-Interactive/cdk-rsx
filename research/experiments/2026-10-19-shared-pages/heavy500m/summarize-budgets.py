#!/usr/bin/env python3
"""Keep each turn threshold's matched control/candidate comparison separate."""
import argparse
import json
from pathlib import Path
import runpy

ROOT = Path(__file__).resolve().parent

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-root', type=Path, default=ROOT.parents[3], help='repository containing the archived 1.5B raw runs')
    args = parser.parse_args()
    helper = runpy.run_path(str(ROOT / 'summarize.py'))
    old = json.loads((ROOT / 'summary.json').read_text())
    rows = {}
    for label in ['control', 'candidate']:
        folder = ROOT / 'budget1500' / label
        location = json.loads((folder / 'raw-location.json').read_text())
        rows[label] = helper['load'](folder, args.source_root)
        assert rows[label]['work'] == old[label]['work']
        assert rows[label]['wasm_sha256'] == old[label]['wasm_sha256']
        assert rows[label]['server_sha256'] == old[label]['server_sha256']
        assert rows[label]['configuration']['budget'] == '1500000000'
        for key, value in old[label]['configuration'].items():
            if key != 'budget':
                assert rows[label]['configuration'][key] == value, key
    assert rows['control']['configuration'] == rows['candidate']['configuration']
    changes = {}
    for key in ['instructions', 'pageAccessInstructions', 'residualInstructions']:
        a, b = rows['control']['complete'][key], rows['candidate']['complete'][key]
        changes[key] = {'absolute': b-a, 'percent': 100*(b/a-1)}
    for key in ['primary_rounds', 'complete_rounds', 'complete_cycles', 'physical_calls']:
        a, b = rows['control'][key], rows['candidate'][key]
        changes[key] = {'absolute': b-a, 'percent': 100*(b/a-1)}
    for key in sorted(rows['control']['functions']):
        a, b = rows['control']['functions'][key]['instructions'], rows['candidate']['functions'][key]['instructions']
        changes[key] = {'instructions': b-a, 'percent': 100*(b/a-1)}
    output = {'scope': 'Separate matched 1.5B threshold pair, same two binaries and business work as the 500M pair; no cross-budget isolated-effect claim.', **rows, 'changes': changes}
    (ROOT / 'budget1500' / 'summary.json').write_text(json.dumps(output, indent=2)+'\n')
    print(json.dumps(changes,indent=2))

if __name__ == '__main__':
    main()
