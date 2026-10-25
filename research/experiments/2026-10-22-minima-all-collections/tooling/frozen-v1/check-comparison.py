#!/usr/bin/env python3
"""Recompute published row deltas from their original saved result files."""
import argparse
import csv
import hashlib
import importlib.util
import json
from fractions import Fraction
from pathlib import Path


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('directory', type=Path)
args = parser.parse_args()
tool = Path(__file__).with_name('compare-matched.py')
spec = importlib.util.spec_from_file_location('matched', tool)
matched = importlib.util.module_from_spec(spec)
spec.loader.exec_module(matched)
directory = args.directory.absolute()
report = json.loads((directory / 'comparison.json').read_bytes())
csv_rows = list(csv.DictReader((directory / 'functions.csv').open()))
cursor = metric_pairs = replies = 0
for lane in report['lanes']:
    adapter = lane['adapter']
    filename = 'result.json' if adapter == 'paper-trial' else 'results.json'
    before = json.loads((Path(lane['before']['directory']) / filename).read_bytes())
    after = json.loads((Path(lane['after']['directory']) / filename).read_bytes())
    assert len(before['rows']) == len(after['rows']) == len(lane['rows'])
    for a, b, saved in zip(before['rows'], after['rows'], lane['rows']):
        csv_row = csv_rows[cursor]
        cursor += 1
        assert a['label'] == b['label'] == saved['label'] == csv_row['label']
        assert saved['match'] == 'same-function-same-work'
        for name, aliases in matched.METRICS.items():
            first = next((a[key] for key in aliases if key in a), None)
            second = next((b[key] for key in aliases if key in b), None)
            output = saved['metrics'][name]
            assert output['before'] == first and output['after'] == second
            if first is None:
                assert output['deltaMean'] is None
                continue
            x = Fraction(int(first['total']), first['samples'])
            y = Fraction(int(second['total']), second['samples'])
            assert y - x == Fraction(output['deltaMean']) == Fraction(csv_row[name + '_delta'])
            assert x == Fraction(csv_row[name + '_before']) and y == Fraction(csv_row[name + '_after'])
            metric_pairs += 1
        for first, second in zip(a.get('replies', []), b.get('replies', [])):
            assert matched.clean_reply(adapter, first) == matched.clean_reply(adapter, second)
            replies += 1
        if a.get('replies'):
            source = a['replies'][0]
            original = matched.clean_reply(adapter, source)
            assert matched.clean_reply(adapter, {**source, 'unexpected_business_field': True}) != original
            if 'found' in source:
                assert matched.clean_reply(adapter, {**source, 'found': 'different'}) != original
            for field in matched.BODY_FIELDS[adapter]:
                assert matched.clean_reply(adapter, {**source, field: 'timing changes'}) == original
assert cursor == len(csv_rows) == report['summary']['rows']
assert replies == report['summary']['savedRepliesCompared']
all_rows = [row for lane in report['lanes'] for row in lane['rows']]
for family in report['familyCoverage']:
    selected = [row for row in all_rows if row['family'] == family['family']]
    assert len(selected) == family['matchedRows']
    for metric in ['instructions', 'heapPageFees', 'accessedHeapRegions', 'dirtyHeapRegions']:
        values = [Fraction(row['metrics'][metric]['deltaMean']) for row in selected]
        assert family[metric] == {'lower': sum(value < 0 for value in values),
                                  'equal': sum(value == 0 for value in values),
                                  'higher': sum(value > 0 for value in values)}
for record in report['inputs']:
    path = Path(record['path'])
    assert path.name != 'game_of_compute_and_memory.md'
    data = path.read_bytes()
    assert len(data) == record['bytes'] and hashlib.sha256(data).hexdigest() == record['sha256']
receipt = {'status': 'PASS', 'checkerSha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
           'reportSha256': hashlib.sha256((directory / 'comparison.json').read_bytes()).hexdigest(),
           'csvSha256': hashlib.sha256((directory / 'functions.csv').read_bytes()).hexdigest(),
           'coverageSha256': hashlib.sha256((directory / 'coverage.md').read_bytes()).hexdigest(),
           'rowsIndependentlyRecomputed': cursor, 'metricPairsIndependentlyRecomputed': metric_pairs,
           'businessRepliesCompared': replies, 'all26FamilyCountsRecomputed': True,
           'everyPinnedInputRehashed': True,
           'replyExclusionsChecked': 'Only declared body/diagnostic fields may vary; found and an unknown business field remain visible.',
           'checksUseOriginalSavedInputs': True}
(directory / 'validation.json').write_text(json.dumps(receipt, indent=2) + '\n')
print(json.dumps(receipt))
