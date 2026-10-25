#!/usr/bin/env python3
"""Validate the expanded absolute suite using its frozen canonical readers."""
import hashlib
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
ROOT = Path('/srv/shared/code/icrustmem')
sys.path.insert(0,str(ROOT/'research/experiments/2026-10-17-round8/reporting'))
import suite_adapter as adapter
# The frozen source scanner's disposable files belong to this research lane,
# never main or a historical evidence directory.
adapter.FROZEN.__file__ = __file__
KINDS=('map','set','deque','history-ring','append-log','node-store','rtree','cell','blob','radix-map','hash-map','hash-set','bloom-filter')
profile=[(k,p,n) for k in KINDS for p in ('retained','stable') for n in (100,10000,100000)]
path=ROOT/'bench/results/2026-10-18-005542/merged/api.json.gz'
raw,groups,inventory,evidence=adapter.load_selected(path,profile,3)
assert len(groups)==3072 and len(raw['samples'])==9216
assert len(inventory['source_declarations'])==269 and len(inventory['methods'])==283
assert raw['status']=='complete'
for method in ('HashMap::extend_batch','HashSet::extend_batch'):
    assert any(d['method']==method for d in inventory['source_declarations'])
    assert method in raw['coverage']['methods'] and raw['coverage']['methods'][method]
metrics=('instructions','loop_instructions','memory_before','memory_after','steps')
assert all(all(s[m]==values[0][m] for s in values) for values in groups.values() for m in metrics)
inputs={str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in set(evidence)}
print(json.dumps({'suite':'bench/results/2026-10-18-005542','raw_sha256':hashlib.sha256(path.read_bytes()).hexdigest(),
    'scope':'absolute expanded canonical qualification; not a source-identical matched comparison with the old catalog',
    'cases':3072,'samples':9216,'families':13,'placements':2,'sizes':[100,10000,100000],'trials':3,
    'source_declarations':269,'catalog_method_classifications':283,
    'both_new_batch_methods_covered':True,'all_repetitions_exact':True,
    'frozen_canonical_source_artifact_publication_execution_cleanup_checks':'pass',
    'selected_SDK_transfer':'requires separate byte-identical selected build proof; measured SDK was53dd',
    'input_sha256':inputs},indent=2))
