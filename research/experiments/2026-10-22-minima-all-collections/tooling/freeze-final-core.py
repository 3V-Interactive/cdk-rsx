#!/usr/bin/env python3
"""Freeze completed final core/sketch receipts without builds or IC work."""
import argparse
import csv
import hashlib
import json
from datetime import datetime, timezone
from fractions import Fraction
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--study', required=True, type=Path)
parser.add_argument('--cohort', required=True, choices=['ops', 'e', 'main'])
parser.add_argument('--comparisons', default='')
args = parser.parse_args()
root = args.study.absolute() / 'results' / args.cohort
assert not (root / 'core-index.json').exists(), 'Never overwrite a frozen index'
load = lambda path: json.loads(path.read_bytes())


def pin(path):
    data = path.read_bytes()
    return {'path': str(path), 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()}


def save(path, value):
    assert not path.exists(), path
    path.write_text(json.dumps(value, indent=2) + '\n')


operators = []
for suite, rows, profiles, lifecycle, replies, executions, traces in [
        ('core', 159, 17, 5, 5056, 5122, 193), ('sketches', 150, 9, 4, 4800, 4818, 168)]:
    directory = root / (suite + '-run')
    result = load(directory / 'results.json')
    session = load(directory / 'session/receipt.json')
    shutdown = load(directory / 'session/shutdown.json')
    audit_path = root / (suite + '-audit.json')
    audit = load(audit_path)
    assert result['status'] == audit['status'] == 'PASS'
    assert [len(result[key]) for key in ['rows', 'profiles', 'lifecycle']] == [rows, profiles, lifecycle]
    assert all(stage['status'] == 'PASS' for stage in result['lifecycle'])
    assert audit['resultSha256'] == pin(directory / 'results.json')['sha256']
    assert audit['savedPrimaryRepliesReplayed'] == replies
    assert audit['profileRepliesReplayed'] == profiles * 2
    assert audit['completeCommittedExecutions'] == executions and audit['traceCount'] == traces
    assert sum(len(row.get('replies', [])) for row in result['rows']) == replies
    assert shutdown['exitCode'] == 0 and shutdown.get('signal') is None
    assert shutdown.get('teardownError') is None and shutdown['temporaryDirectoryRemoved'] is True
    assert not Path(shutdown['temporaryDirectory']).exists()
    process = Path(f"/proc/{shutdown['serverPid']}/cmdline")
    assert not process.exists() or session['binaryPath'].encode() not in process.read_bytes()
    assert session['binarySha256'] == '2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f'
    deltas = [int(profile['observerInstructionDelta']) for profile in result['profiles']]
    assert not any(deltas)
    operator = {'format': 'minima-all-final-core-operator-v1', 'status': 'PASS',
                'cohort': args.cohort, 'suite': suite, 'buildBaseCommit': result['artifacts']['normal']['commit'],
                'sourceAuthority': 'Exact artifact manifests/source archives; a base commit alone does not identify uncommitted qualification inputs.',
                'runnerProcessExitCode': 0, 'sourceGuardReleased': True,
                'result': pin(directory / 'results.json'), 'audit': pin(audit_path),
                'runnerLog': pin(root / (suite + '-run.log')),
                'primaryRows': rows, 'profiles': profiles, 'lifecycleStages': lifecycle,
                'savedPrimaryReplies': replies, 'savedProfileReplies': profiles * 2,
                'completeCommittedExecutions': executions, 'traceCount': traces,
                'observerInstructionDeltas': deltas,
                'session': pin(directory / 'session/receipt.json'),
                'shutdown': pin(directory / 'session/shutdown.json'),
                'artifacts': result['artifacts'], 'cleanup': audit['cleanup'],
                'limits': session['settings'], 'operatorBuilds': 0,
                'extraICRuns': 1 if args.cohort == 'ops' and suite == 'core' else 0}
    save(directory / 'operator-receipt.json', operator)
    operators.append(operator)

comparisons, regressions, report_files = {}, [], []
for name in filter(None, args.comparisons.split(',')):
    directory = root / ('comparison-' + name)
    report, validation = load(directory / 'comparison.json'), load(directory / 'validation.json')
    assert report['status'] == validation['status'] == 'PASS'
    assert validation['reportSha256'] == pin(directory / 'comparison.json')['sha256']
    comparisons[name] = report['summary']
    for lane in report['lanes']:
        for row in lane['rows']:
            values = {key: row['metrics'][key]['deltaMean'] for key in
                      ['instructions', 'heapPageFees', 'accessedHeapRegions', 'dirtyHeapRegions']}
            if any(Fraction(value) > 0 for value in values.values()):
                regressions.append({'baseline': name, 'lane': lane['adapter'], 'family': row['family'],
                                    'function': row['label'],
                                    'instructionsBefore': row['metrics']['instructions']['before']['mean'],
                                    'instructionsAfter': row['metrics']['instructions']['after']['mean'],
                                    'instructionsDelta': values['instructions'],
                                    'instructionPercent': row['metrics']['instructions']['percent'],
                                    'heapPageFeeDelta': values['heapPageFees'],
                                    'accessedHeapRegionDelta': values['accessedHeapRegions'],
                                    'dirtyHeapRegionDelta': values['dirtyHeapRegions']})
    report_files.extend(directory / file for file in ['comparison.json', 'functions.csv', 'coverage.md', 'matching-proof.json', 'validation.json'])
save(root / 'core-regressions.json', {'scope': 'Existing309 core/sketch rows; every positive instruction/page delta is retained per denominator. Other families/new APIs are separate lanes.', 'rows': regressions})
with (root / 'core-regressions.csv').open('x', newline='') as stream:
    writer = csv.DictWriter(stream, fieldnames=list(regressions[0]) if regressions else ['baseline', 'function'])
    writer.writeheader()
    writer.writerows(regressions)
files = [root / 'core-artifact-preflight.json', root / 'core-audit.json', root / 'sketches-audit.json',
         root / 'core-run/operator-receipt.json', root / 'sketches-run/operator-receipt.json',
         root / 'core-regressions.json', root / 'core-regressions.csv'] + report_files
for optional in ['core-launch-receipt.json', 'incomplete-core-recorder-receipt.json', 'incomplete-core-path-map.json',
                 'profiles-vs-matched-control.json', 'profiles-vs-matched-control.csv', 'capacity-vs-matched-control.json']:
    if (root / optional).exists():
        files.append(root / optional)
index = {'format': 'minima-all-final-core-operator-index-v1',
         'status': 'PASS_CORRECTNESS_WITH_EXPLICIT_PER_FUNCTION_PERFORMANCE_RESULTS',
         'cohort': args.cohort, 'frozenAt': datetime.now(timezone.utc).isoformat(),
         'freezer': pin(Path(__file__).absolute()),
         'counts': {key: sum(operator[key] for operator in operators) for key in
                    ['primaryRows', 'profiles', 'lifecycleStages', 'savedPrimaryReplies',
                     'savedProfileReplies', 'completeCommittedExecutions', 'traceCount']},
         'allGuardsReleased': True, 'allRunnerAndServerExit0': True,
         'comparisons': comparisons, 'records': [pin(path) for path in files],
         'operatorBuilds': 0, 'extraICRuns': sum(operator['extraICRuns'] for operator in operators),
         'scope': 'Existing159 core+150 sketch rows,13 collection families,26 bounded profile pairs and9 lifecycle stages. Separate paper lanes cover the other13 families; new APIs require equivalent-work evidence.',
         'incompleteControlRun': 'Preserved and excluded from saved-primary-reply comparisons; explicit relocation map applies.' if args.cohort == 'ops' else None}
save(root / 'core-index.json', index)
print(json.dumps({'status': 'FROZEN', 'index': pin(root / 'core-index.json'), 'counts': index['counts']}))
