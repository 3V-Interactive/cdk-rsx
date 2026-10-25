#!/usr/bin/env python3
"""Small fail-closed checks against saved inputs; never builds/runs canisters."""
import copy
import importlib.util
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('round_compare', HERE / 'compare-round.py')
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)


def main():
    plan = c.m.load(HERE / 'comparison-plan.json')
    before = c.m.load(Path(plan['baselineRoot']) / 'operations-run/results.json')['rows']
    checked = []

    def run(name, edit, accepted=False):
        after = copy.deepcopy(before)
        edit(after)
        try:
            c.compare_rows('operations', before, after, plan)
        except (ValueError, AssertionError, KeyError):
            assert not accepted, name
        else:
            assert accepted, name
        checked.append({'case': name, 'expected': 'accepted' if accepted else 'rejected', 'status': 'PASS'})

    def reply(rows):
        return rows[0]['replies'][0]

    run('identical rows accepted', lambda rows: None, True)
    run('body counter change accepted', lambda rows: reply(rows).__setitem__('body_instructions', '123'), True)
    run('changed checksum rejected', lambda rows: reply(rows).__setitem__('checksum', '123'))
    run('changed found rejected', lambda rows: reply(rows).__setitem__('found', '123'))
    run('new unknown reply field rejected', lambda rows: reply(rows).__setitem__('telemetry', '123'))
    run('new temporary_blocks field rejected', lambda rows: reply(rows).__setitem__('temporary_blocks', '123'))
    run('changed request count rejected', lambda rows: rows[0].__setitem__('count', 31))
    run('changed request start rejected', lambda rows: rows[0]['starts'].__setitem__(0, '123'))
    run('changed request ordering rejected', lambda rows: rows.reverse())
    run('missing saved reply rejected', lambda rows: rows[0]['replies'].pop())
    run('changed oracle rejected', lambda rows: rows[0]['oracles'][0].__setitem__('checksum', '123'))
    run('unknown row field rejected', lambda rows: rows[0].__setitem__('telemetry', '123'))
    run('invalid statistics rejected', lambda rows: rows[0]['instructions'].__setitem__('total', '1'))
    result = c.m.load(Path(plan['baselineRoot']) / 'operations-run/results.json')
    receipt = result['artifact']
    c.artifact(receipt)
    for field in ['manifestSha256', 'wasmSha256', 'interfaceSha256', 'features', 'commit',
                  'manifestPath', 'wasmPath', 'interfacePath']:
        changed = copy.deepcopy(receipt)
        changed[field] = ['unapproved'] if field == 'features' else 'unapproved'
        try:
            c.artifact(changed)
        except (ValueError, AssertionError, FileNotFoundError):
            pass
        else:
            raise AssertionError('Conflicting artifact receipt accepted: ' + field)
        checked.append({'case': 'conflicting artifact ' + field + ' rejected', 'expected': 'rejected', 'status': 'PASS'})
    output = {'status': 'PASS', 'scope': 'Offline comparator checks only; no additional IC or native work.',
              'checks': checked, 'comparatorPin': c.m.pinned(HERE / 'compare-round.py'),
              'planPin': c.m.pinned(HERE / 'comparison-plan.json')}
    path = HERE / 'comparator-checks.json'
    path.write_text(json.dumps(output, indent=2) + '\n')
    print(json.dumps({'status': 'PASS', 'checks': len(checked), 'receipt': str(path)}))


if __name__ == '__main__':
    main()
