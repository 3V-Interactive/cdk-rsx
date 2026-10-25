"""Cross-check diagnostic samples against the immutable primary result files."""
import json, sys
from pathlib import Path

diagnostic, control, grouped = [json.loads(Path(p).read_text()) for p in sys.argv[1:]]
fields = ['whole_instructions', 'noop_instructions', 'noop_cycles', 'total_cycles',
          'actions', 'outcomes', 'inspection_before', 'inspection_after',
          'memory_before', 'memory_after']
for arm, original in [('control', control), ('grouped', grouped)]:
    source = next(c for c in original['cohorts'] if c['control'] == 'rsx-heap' and c['size'] == 100)
    measured = next(c for c in diagnostic['cohorts'] if c['control'] == 'rsx-heap-' + arm)
    prior = {(s['case'], s['trial']): s for s in source['samples']}
    assert len(measured['samples']) == len(prior) == 36
    for sample in measured['samples']:
        old = prior[sample['case'], sample['trial']]
        for field in fields:
            assert sample[field] == old[field], (arm, sample['case'], field)
    print(arm, '36 samples: all primary instruction/noop/cycle/outcome/state/memory fields exact')
