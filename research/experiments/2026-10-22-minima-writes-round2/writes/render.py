#!/usr/bin/env python3
"""Render the two existing matched write comparisons; perform no measurements."""
import argparse
import csv
import hashlib
import json
import re
from decimal import Decimal, localcontext
from pathlib import Path

MAIN = Path('/srv/shared/code/icrustmem')
RESULTS = MAIN / 'playground/minima-writes-r2-20261022/results'
OUT = Path(__file__).resolve().parent
SELECTED = '6ad75439e82e4ccddcc25c35adce5fc56fc77bae'
BASELINE = '2512e70ea26cf466d612e3302151fc38eafeec0d'
FINAL = RESULTS / 'final-main-v2'
NATIVE = RESULTS / 'final-native-v2'
METRICS = ['instructions', 'bodyCounter0', 'heapPageFees', 'accessedHeapRegions',
           'dirtyHeapRegions', 'work', 'reservedBlocks', 'committedInstructions',
           'abortedInstructions', 'committedHeapPageFees', 'abortedHeapPageFees',
           'attemptCounts']
COHORTS = {
    'default156': (MAIN / 'playground/minima-writes-20261022/results/final-main-v3/writes-run/result.json',
                   FINAL / 'writes-run/result.json', 156),
    'slot8': (RESULTS / 'slot-baseline-v2/result.json',
              FINAL / 'slot-run/result.json', 8),
}


def load(path):
    return json.loads(path.read_text())


def receipt(path):
    return {'path': str(path), 'bytes': path.stat().st_size,
            'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}


def save(name, value):
    (OUT / name).write_text(json.dumps(value, indent=2) + '\n')


def mean(metric, side):
    return Decimal(metric[side]['total']) / Decimal(metric[side]['samples'])


def percent(metric):
    b = Decimal(metric['before']['total'])
    return None if b == 0 else Decimal(metric['deltaTotal']) * 100 / b


def direction(metric):
    delta = int(metric['deltaTotal'])
    return 'lower' if delta < 0 else 'higher' if delta > 0 else 'equal'


def change_record(row, metric):
    m = row['metrics'][metric]
    return {k: row[k] for k in ['label', 'family', 'kind', 'mode', 'count']} | {
        'beforeMean': str(mean(m, 'before')), 'afterMean': str(mean(m, 'after')),
        'deltaMean': str(mean(m, 'after') - mean(m, 'before')),
        'percent': None if percent(m) is None else str(percent(m)),
    }


def summarize(rows):
    result = {}
    for metric in ['instructions', 'heapPageFees']:
        counts = {k: sum(direction(r['metrics'][metric]) == k for r in rows)
                  for k in ['lower', 'equal', 'higher']}
        regressions = [change_record(r, metric) for r in rows
                       if direction(r['metrics'][metric]) == 'higher']
        regressions.sort(key=lambda r: Decimal(r['percent']), reverse=True)
        result[metric] = {'directions': counts, 'regressions': regressions,
                          'largestPercentRegression': regressions[0] if regressions else None}
    return result


def fmt(value):
    return f'{value:,.0f}'


def pct(metric):
    p = percent(metric)
    if p is None:
        return 'n/a'
    if p == 0:
        return '0.00%'
    return f'{p:+.6f}%' if abs(p) < Decimal('0.01') else f'{p:+.3f}%'


def table_row(row, label):
    i, h = (row['metrics'][m] for m in ['instructions', 'heapPageFees'])
    return f'| {label} | {fmt(mean(i, "before"))} | {fmt(mean(i, "after"))} | {pct(i)} | {fmt(mean(h, "before"))} → {fmt(mean(h, "after"))} |'


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--existing', type=Path,
                        default=RESULTS / 'bench/final-existing426-v2-comparison/comparison.json')
    parser.add_argument('--study-link', default='../../experiments/2026-10-22-minima-writes-round2')
    args = parser.parse_args()
    inputs, comparisons, raw, summaries = {}, {}, {}, {}
    for cohort, (before_path, after_path, size) in COHORTS.items():
        path = OUT / f'{cohort}-comparison.json'
        comparison = load(path)
        assert comparison['status'] == 'PASS' and len(comparison['rows']) == size
        assert comparison['beforeArtifact']['commit'] == BASELINE
        assert comparison['afterArtifact']['commit'] == SELECTED
        pairs = []
        for side, source in [('before', before_path), ('after', after_path)]:
            result = load(source)
            assert result['status'] == 'PASS' and result['samples'] == 32
            assert len(result['rows']) == size
            assert all(x['status'] == 'PASS' for x in result['lifecycle'])
            assert len(result['lifecycle']) == 4
            assert all(a['commit'] == (BASELINE if side == 'before' else SELECTED)
                       for a in result['artifacts'].values())
            shutdown_path = source.parent / 'session/shutdown.json'
            shutdown = load(shutdown_path)
            assert shutdown['exitCode'] == 0 and shutdown['temporaryDirectoryRemoved']
            pairs.append(result)
            inputs[f'{cohort}-{side}'] = receipt(source)
            inputs[f'{cohort}-{side}-shutdown'] = receipt(shutdown_path)
        assert len({r['label'] for r in comparison['rows']}) == size
        for index, row in enumerate(comparison['rows']):
            assert all(pairs[s]['rows'][index]['label'] == row['label'] for s in [0, 1])
            for key in METRICS:
                m = row['metrics'][key]
                assert m['before'] == pairs[0]['rows'][index][key]
                assert m['after'] == pairs[1]['rows'][index][key]
                assert int(m['deltaTotal']) == int(m['after']['total']) - int(m['before']['total'])
        comparisons[cohort], raw[cohort] = comparison, pairs
        summaries[cohort] = {'rows': size, 'families': len({r['family'] for r in comparison['rows']}),
                             'primaryCallsPerSide': size * 32, **summarize(comparison['rows'])}
        inputs[f'{cohort}-comparison'] = receipt(path)

    tool = MAIN / 'bench/minima-writes/compare.mjs'
    assert receipt(tool)['sha256'] == raw['default156'][1]['provenance']['compare.mjs']['sha256']
    inputs['comparisonTool'] = receipt(tool)
    for name, path in {
        'native': NATIVE / 'receipt.json',
        'nativeLog': NATIVE / 'native.log',
        'runtimeReuse': RESULTS / 'engine/final-main-v2-runtime-reuse.json',
        'preliminaryComparison': RESULTS / 'candidate/write-comparison.json',
        'preliminaryAudit': RESULTS / 'sketches/candidate-raw-audit-summary.json',
        'scalarWatProof': RESULTS / 'engine/codegen/scalar-body-equivalence.json',
        'defaultFixtureProof': RESULTS / 'sketches/fixture-final-main-v2-default156.json',
        'slotFixtureProof': RESULTS / 'sketches/fixture-final-main-v2-slot8.json',
        'slotRawAudit': RESULTS / 'sketches/final-main-v2-slot8-raw-audit.json',
        'defaultRawAudit': RESULTS / 'sketches/final-main-v2-default156-raw-audit.json',
    }.items():
        if path.exists():
            inputs[name] = receipt(path)
    for cohort in COHORTS:
        name = 'defaultRawAudit' if cohort == 'default156' else 'slotRawAudit'
        audit = load(Path(inputs[name]['path']))
        assert audit['status'] == 'PASS' and audit['comparison']['status'] == 'PASS'
        for side in ['before', 'after']:
            assert audit[side]['status'] == 'PASS'
            assert audit[side]['resultSha256'] == inputs[f'{cohort}-{side}']['sha256']
            assert audit[side]['primaryRows'] == COHORTS[cohort][2]
            assert audit[side]['primaryReplies'] == COHORTS[cohort][2] * 32
            assert audit[side]['artifacts']['normal']['receipt']['commit'] == (BASELINE if side == 'before' else SELECTED)
    native = load(NATIVE / 'receipt.json')
    assert native['status'] == 'PASS' and native['sourceCommit'] == SELECTED
    native_log = (NATIVE / 'native.log').read_text()
    native_counts = [tuple(map(int, m)) for m in re.findall(
        r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', native_log)]
    passed, ignored = (sum(x[i] for x in native_counts) for i in [0, 1])
    assert passed > 0 and ignored == 1
    assert re.search(r'(?:#|ℹ) tests 9\b', native_log)
    assert re.search(r'(?:#|ℹ) pass 9\b', native_log)
    assert re.search(r'(?:#|ℹ) fail 0\b', native_log)
    reuse = load(RESULTS / 'engine/final-main-v2-runtime-reuse.json')
    assert reuse['selectedCommit'] == SELECTED and reuse['status'].startswith('PASS_')

    fields = ['cohort', 'family', 'kind', 'mode', 'count', 'label', 'samples']
    fields += [f'{m}_{v}' for m in METRICS for v in
               ['before_total', 'after_total', 'before_mean', 'after_mean', 'delta_total', 'delta_mean', 'percent']]
    with (OUT / 'functions.csv').open('w', newline='') as output:
        writer = csv.DictWriter(output, fieldnames=fields)
        writer.writeheader()
        for cohort, comparison in comparisons.items():
            for row in comparison['rows']:
                record = {k: row[k] for k in ['family', 'kind', 'mode', 'count', 'label']}
                record |= {'cohort': cohort, 'samples': 32}
                for key, m in row['metrics'].items():
                    values = {'before_total': m['before']['total'], 'after_total': m['after']['total'],
                              'before_mean': str(mean(m, 'before')), 'after_mean': str(mean(m, 'after')),
                              'delta_total': m['deltaTotal'],
                              'delta_mean': str(mean(m, 'after') - mean(m, 'before')),
                              'percent': '' if percent(m) is None else str(percent(m))}
                    record |= {f'{key}_{k}': v for k, v in values.items()}
                writer.writerow(record)

    existing = None
    if args.existing.exists():
        existing = load(args.existing)
        assert existing['status'] == 'PASS' and existing['candidateSource'] == SELECTED
        assert existing['baselineSource'] == BASELINE and existing['primaryTraceAudit'] is True
        assert existing['summary']['rows'] == 426 and existing['summary']['controlRows'] == 43
        inputs['existing426'] = receipt(args.existing)
        inputs['existing426Csv'] = receipt(args.existing.parent / 'functions.csv')
        inputs['existing426Coverage'] = receipt(args.existing.parent / 'coverage.md')
    summary = {'status': 'PASS_WRITES_EXISTING426_PENDING' if existing is None else 'PASS',
               'selectedCommit': SELECTED, 'baselineCommit': BASELINE,
               'cohorts': summaries, 'native': {'passed': passed, 'ignored': ignored, 'nodePassed': 9},
               'scope': 'Separate cohorts; four Slot scalar rows overlap. Every row measures complete temporary preparation, mutations, verification/reference work and retirement. No cross-row throughput average.',
               'existing426': None if existing is None else {
                   'path': str(args.existing), 'status': existing['status'], 'summary': existing['summary'],
                   'largestPercentRegression': max(existing['regressions'],
                       key=lambda r: Decimal(r['metrics']['instructions']['percent']))}}
    save('inputs.json', {'selectedCommit': SELECTED, 'baselineCommit': BASELINE, 'files': inputs})
    save('summary.json', summary)

    rows = comparisons['default156']['rows']
    families = list(dict.fromkeys(r['family'] for r in rows))
    assert len(families) == 26
    selected_rows = []
    for family in families:
        choices = [r for r in rows if r['family'] == family and r['count'] == 1024]
        if family == 'SlotArena':
            chosen = next(r for r in comparisons['slot8']['rows'] if r['mode'] == 1 and r['count'] == 1024)
            suffix = 'slice allocation¹'
        elif family == 'ExternalGraphSketch':
            chosen, suffix = next(r for r in choices if r['mode'] == 0), 'path'
        else:
            chosen = max(choices, key=lambda r: r['mode'])
            if chosen['mode']:
                suffix = 'from_keys' if family == 'BlockedBloomFilter' else 'batch'
            elif family.startswith('Frozen'):
                suffix = 'build/replace'
            else:
                suffix = {'CuckooFilter': 'scalar insert/remove',
                          'BreadcrumbFilter': 'scalar insert/remove',
                          'RatelessIBLT': 'import/encode/decode',
                          'OmniSketch': 'append/merge/clear'}[family]
        selected_rows.append(table_row(chosen, f'{family} ({suffix})'))
    star = next(r for r in rows if (r['family'], r['mode'], r['count']) == ('ExternalGraphSketch', 1, 1024))
    scalar_focus = [r for r in rows if r['mode'] == 0 and r['count'] == 1024 and r['family'] in ['MementoFilter', 'AerisFilter']]
    c = summaries['default156']['instructions']['directions']
    sc = summaries['slot8']['instructions']['directions']
    h = summaries['default156']['heapPageFees']['directions']
    link = args.study_link.rstrip('/')
    existing_text = 'The separate 426-case source/business/raw comparison is pending; no final counts are claimed here.'
    if existing is not None:
        ec, eh = existing['summary']['instructions'], existing['summary']['heapPageFees']
        er = summary['existing426']['largestPercentRegression']
        existing_text = f'''The separate [426-case comparison]({link}/existing426/comparison.json) passes at the same selected source: **{ec['lower']} lower, {ec['equal']} equal and {ec['higher']} higher** instruction rows, with **{eh['lower']} lower, {eh['equal']} equal and {eh['higher']} higher** heap-fee rows. All **43 ordinary collection/no-op controls remain exactly equal**. The audit compares **13,600 saved business replies** and validates **13,632 complete primary executions per side**, reusing the qualified baseline by exact hashes. Its persistent workloads remain separate from these temporary pipelines.

All **{ec['higher']} existing-case instruction regressions** remain in the [complete CSV]({link}/existing426/functions.csv). The largest is **+{Decimal(er['metrics']['instructions']['percent']):.6f}%**, `{er['label']}` ({er['metrics']['instructions']['before']['mean']} → {er['metrics']['instructions']['after']['mean']}; {Decimal(er['metrics']['instructions']['deltaMean']):+f} per call). These persistent-workload regressions are part of the selected result, even where complete write lifecycles improve.'''
    worst = summaries['default156']['instructions']['largestPercentRegression']
    slot_slice_regressions = [r for r in summaries['slot8']['instructions']['regressions'] if r['mode'] == 1]
    slot_worst = slot_slice_regressions[0]
    counting_fee = next(r['metrics']['heapPageFees'] for r in rows
                        if (r['family'], r['mode'], r['count']) == ('BlockedCountingBloom', 1, 256))
    counting_instructions = next(r['metrics']['instructions'] for r in rows
                                 if (r['family'], r['mode'], r['count']) == ('BlockedCountingBloom', 1, 256))
    set_singleton = next(r['metrics']['instructions'] for r in rows
                         if (r['family'], r['mode'], r['count']) == ('SetSketch', 1, 1))
    report = f'''# Minima write pipelines, round 2 — 2026-10-22

Selected compiled source: `{SELECTED}`; matched baseline: `{BASELINE}`.
The default **156 pipelines across all 26 families** record **{c['lower']} lower, {c['equal']} equal and {c['higher']} higher** complete instruction costs. All 4,992 saved business replies per side match. The separate eight-row SlotArena supplement records **{sc['lower']} lower, {sc['equal']} equal and {sc['higher']} higher** costs, with all 256 replies per side matching. Its four scalar rows overlap the default screen and are not additional independent coverage.

Each row has an unmeasured warm-up followed by 32 fresh ingress calls. Costs include input preparation, construction, mutations or frozen replacement, independent verification, applicable scalar-reference construction, and owner retirement. They do not isolate an insert or establish application throughput. The [CSV]({link}/writes/functions.csv) retains exact before/after means, deltas and percentages for every row at 1, 32, 256 and 1,024 inputs; the matched [default JSON]({link}/writes/default156-comparison.json) and [SlotArena JSON]({link}/writes/slot8-comparison.json) retain all compared statistics.

## All families at 1,024 inputs

Mean instructions per complete call, rounded. The table selects batch APIs where available; the CSV also retains every scalar row. Heap fees are reported counters in instruction units, included in total instructions.

| Family / pipeline | Before | After | Change | Heap fees before → after |
| --- | ---: | ---: | ---: | ---: |
{chr(10).join(selected_rows)}

¹ SlotArena uses the separately matched new mode-1 supplement. The old guest accepts that flag and performs scalar allocations; the selected guest calls `allocate_from_slice`. Input-to-handle order and all set/remove/stale-handle/reuse checks match. The two guests therefore perform the same checked logical work through different allocation APIs.

Graph path and star are distinct access patterns, not scalar/batch equivalents. Both admit and remove every edge, flush bounded buffers, and verify every exact path-prefix crossing edge or star-leaf singleton cut, then empty samples after deletion. The alternate star and the costly scalar range-filter paths are retained below.

| Additional pipeline at 1,024 | Before | After | Change | Heap fees before → after |
| --- | ---: | ---: | ---: | ---: |
{table_row(star, 'ExternalGraphSketch (star)')}
{chr(10).join(table_row(r, r['family'] + ' (scalar)') for r in scalar_focus)}

## Regressions and limits

All **{c['higher']} default instruction regressions** remain in the CSV and [summary]({link}/writes/summary.json). The largest is **+{Decimal(worst['percent']):.6f}%**, `{worst['label']}` ({worst['beforeMean']} → {worst['afterMean']} instructions per call). The SlotArena supplement has {sc['higher']} regressions including its four shared scalar rows; its new slice row at {slot_worst['count']} input rises **+{Decimal(slot_worst['percent']):.6f}%**. The preliminary screen's SetSketch batch singleton increase of **+1.670454%** compares with **{percent(set_singleton):+.6f}%** in the selected source. The preliminary `14c503b2` screen had no actual rejected-contract companion (`NOT_RUN`) and is not final qualification.

Default heap fees are **{h['lower']} lower, {h['equal']} equal and {h['higher']} higher**. Counting Bloom batch at 256 inputs changes from **{fmt(mean(counting_fee, 'before'))} to {fmt(mean(counting_fee, 'after'))}** fee instructions per call (**{mean(counting_fee, 'after') - mean(counting_fee, 'before'):+,.0f}; {percent(counting_fee):+.6f}%**), while its total instructions fall **{-percent(counting_instructions):.2f}%**. All eight SlotArena page-fee rows are equal. Total instructions and known page counters include every attempt; body Counter0, committed/discarded costs, attempt counts, work and reservations remain separate columns. Accessed/dirty region counts cover committed attempts; unavailable discarded ranges stay explicit in the raw audits. Reservations are observed before retirement, not allocation peaks. No no-op or page-fee subtraction is used; heap fees are one component, not a proxy for stable-write traffic.

The preliminary `14c503b2` raw-Wasm inspection proves identical direct SlotArena `allocate`, `get` and `set` bodies after proven static relocations, while observing extra SlotId stack copies and outlined fixture loops. It does not prove whole-pipeline equality or attribute the full selected-source regression dynamically. The scalar cost remains a reported regression. Aeris still validates complete deletion backing; its search improvement does not remove that required work. Fixed geometries and deterministic inputs do not qualify arbitrary precision, saturation, builder exhaustion, Breadcrumb promotion, Aeris duplicate stored identities, arbitrary graph cuts or interrupted graph/IBLT progress across KEEP.

Intermediate source `5f53f02f` passed the earlier complete audits but its HLL singleton shortcut increased the persistent duplicate-1,000 scalar control by **3.347629%** (+40,000 instructions per call). That shortcut was rejected; selected HLL source and tests were restored exactly to the prior base. The intermediate report and costs remain preserved separately and are not substituted for the selected measurements.

## Qualification

Both final write cohorts pass install, stable-write trap rollback, same-Wasm KEEP, actual rejected-contract rollback, and post-pipeline KEEP/fresh-write checks; both owned PocketIC servers shut down successfully. Native selected-source checks pass **{passed} tests with one ignored**, plus **nine Node checks**. Full raw/source audits are separate from the matched-output comparator and are linked in the study evidence.

{existing_text}

The selected-source RRT proof finds Minima outside the actual Nyxus/Hylix dependency closures and preserves all qualified dependency trees and build controls. It reuses their prior artifact qualification; no new Heavy benchmark is claimed. Exact result, comparator, fixture, native and runtime-proof hashes are recorded in [inputs]({link}/writes/inputs.json).
'''
    (OUT / 'writes-2026-10-22-round2.md').write_text(report)
    print(json.dumps({'status': summary['status'], 'csvRows': 164, 'familyTableRows': 26,
                      'default156': c, 'slot8': sc, 'existing426': existing is not None}))


if __name__ == '__main__':
    with localcontext() as context:
        context.prec = 40
        main()
