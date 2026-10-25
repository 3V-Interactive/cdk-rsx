#!/usr/bin/env python3
"""Freeze completed core/sketch operator receipts; does not run IC or builds."""
import argparse
import csv
import hashlib
import json
import subprocess
from datetime import datetime, timezone
from fractions import Fraction
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--study', required=True, type=Path)
parser.add_argument('--variant', required=True)
parser.add_argument('--commit', required=True)
parser.add_argument('--comparators', required=True)
args = parser.parse_args()
root = args.study.absolute() / 'results' / args.variant
assert not (root / 'index.json').exists(), 'A frozen packet must never be overwritten'
load = lambda path: json.loads(path.read_bytes())


def pin(path):
    data = path.read_bytes()
    return {'path': str(path), 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()}


def save(path, value):
    assert not path.exists(), path
    path.write_text(json.dumps(value, indent=2) + '\n')


operators = []
for lane, rows, profiles, lifecycle in [('core-run', 159, 17, 5), ('sketches-run', 150, 9, 4)]:
    directory = root / lane
    result = load(directory / 'results.json')
    session = load(directory / 'session/receipt.json')
    shutdown = load(directory / 'session/shutdown.json')
    audit_path = root / ('core-audit.json' if lane == 'core-run' else 'sketches-audit.json')
    audit = load(audit_path)
    assert result['status'] == audit['status'] == 'PASS'
    assert [len(result[key]) for key in ['rows', 'profiles', 'lifecycle']] == [rows, profiles, lifecycle]
    assert shutdown['exitCode'] == 0 and shutdown.get('signal') is None
    assert shutdown.get('teardownError') is None and shutdown['temporaryDirectoryRemoved'] is True
    assert not Path(shutdown['temporaryDirectory']).exists()
    process = Path(f"/proc/{shutdown['serverPid']}/cmdline")
    assert not process.exists() or session['binaryPath'].encode() not in process.read_bytes()
    deltas = [int(profile['observerInstructionDelta']) for profile in result['profiles']]
    assert not any(deltas)
    operator = {'format': 'minima-all-candidate-operator-v1', 'status': 'PASS',
                'candidateCommit': args.commit, 'suite': lane, 'runnerProcessExitCode': 0,
                'sourceGuardReleased': True, 'result': pin(directory / 'results.json'),
                'audit': pin(audit_path), 'runnerLog': pin(root / (lane + '.log')),
                'primaryRows': rows, 'profiles': profiles, 'lifecycleStages': lifecycle,
                'savedPrimaryReplies': sum(len(row.get('replies', [])) for row in result['rows']),
                'savedProfileReplies': profiles * 2,
                'completeCommittedExecutions': audit['completeCommittedExecutions'],
                'traceCount': audit['traceCount'], 'observerInstructionDeltas': deltas,
                'session': pin(directory / 'session/receipt.json'),
                'shutdown': pin(directory / 'session/shutdown.json'),
                'artifacts': result['artifacts'], 'cleanup': audit['cleanup'],
                'limits': session['settings'], 'operatorBuilds': 0, 'extraICRuns': 0}
    save(directory / 'operator-receipt.json', operator)
    operators.append(operator)

comparisons, regressions = {}, []
names = args.comparators.split(',')
for label in names:
    report = load(root / ('comparison-' + label) / 'comparison.json')
    checked = load(root / ('comparison-' + label) / 'validation.json')
    assert report['status'] == checked['status'] == 'PASS'
    assert checked['reportSha256'] == pin(root / ('comparison-' + label) / 'comparison.json')['sha256']
    comparisons[label] = report['summary']
    for lane in report['lanes']:
        for row in lane['rows']:
            values = {key: row['metrics'][key]['deltaMean'] for key in
                      ['instructions', 'heapPageFees', 'accessedHeapRegions', 'dirtyHeapRegions']}
            if any(Fraction(value) > 0 for value in values.values()):
                regressions.append({'baseline': label, 'lane': lane['adapter'], 'family': row['family'],
                                    'function': row['label'],
                                    'instructionsBefore': row['metrics']['instructions']['before']['mean'],
                                    'instructionsAfter': row['metrics']['instructions']['after']['mean'],
                                    'instructionsDelta': values['instructions'],
                                    'instructionPercent': row['metrics']['instructions']['percent'],
                                    'heapPageFeeDelta': values['heapPageFees'],
                                    'accessedHeapRegionDelta': values['accessedHeapRegions'],
                                    'dirtyHeapRegionDelta': values['dirtyHeapRegions']})
if not (root / 'regressions.json').exists():
    save(root / 'regressions.json', {'status': 'REGRESSIONS_RECORDED', 'rows': regressions,
                                    'scope': 'Unchanged core/sketch functions. Paper and new APIs are separate lanes.'})
    with (root / 'regressions.csv').open('w', newline='') as stream:
        columns = list(regressions[0]) if regressions else ['baseline', 'function']
        writer = csv.DictWriter(stream, fieldnames=columns)
        writer.writeheader()
        writer.writerows(regressions)
else:
    assert load(root / 'regressions.json')['rows'] == regressions

worktree = args.study.absolute() / 'worktrees' / args.variant
assert subprocess.check_output(['git', '-C', str(worktree), 'rev-parse', 'HEAD'], text=True).strip() == args.commit
assert subprocess.check_output(['git', '-C', str(worktree), 'status', '--short'], text=True) == ''
files = ['operator-plan.json', 'launch-receipt.json', 'artifact-preflight.json', 'source-match-preflight.json',
         'core-audit.json', 'sketches-audit.json', 'core-run/operator-receipt.json', 'sketches-run/operator-receipt.json',
         'core-run/results.json', 'sketches-run/results.json', 'core/minima-bench-canister.manifest.json',
         'core-reject/minima-bench-canister.manifest.json', 'regressions.json', 'regressions.csv']
for label in names:
    files.extend('comparison-' + label + '/' + name for name in
                 ['comparison.json', 'functions.csv', 'coverage.md', 'validation.json'])
index = {'format': 'minima-all-candidate-operator-index-v1',
         'status': 'PASS_CORRECTNESS_WITH_RECORDED_PERFORMANCE_REGRESSIONS',
         'candidateCommit': args.commit, 'frozenAt': datetime.now(timezone.utc).isoformat(),
         'freezer': pin(Path(__file__).absolute()), 'sourceWorktreeCleanAtFreeze': True,
         'counts': {key: sum(operator[key] for operator in operators) for key in
                    ['primaryRows', 'profiles', 'lifecycleStages', 'savedPrimaryReplies',
                     'savedProfileReplies', 'completeCommittedExecutions', 'traceCount']},
         'allGuardsReleased': True, 'bothRunnerAndServerExit0': True,
         'comparisons': comparisons, 'records': [pin(root / path) for path in files],
         'operatorBuilds': 0, 'extraICRuns': 0,
         'coverageScope': 'Existing core/sketch saved functions and13 families. Paper/new APIs require separate lanes.'}
save(root / 'index.json', index)
print(json.dumps({'status': 'FROZEN', 'index': pin(root / 'index.json'), 'counts': index['counts']}))
