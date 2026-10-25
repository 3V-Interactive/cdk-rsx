#!/usr/bin/env python3
"""Assemble the reviewed new API inventory from the immutable baseline and frozen overlays.

This script only writes the isolated experiment. The ordinary fail-closed checker
must run again against final integrated canonical source before measurement.
"""
from pathlib import Path
import hashlib, importlib.util, json, shutil, subprocess, sys
REPO=Path(__file__).resolve().parents[4]
HERE=Path(__file__).resolve().parent
OVERLAY=HERE/'tooling-overlay'
SOURCE=HERE/'coverage-source'
BINDING=Path('ver1/crates/cdk-rsx-collections/src/binding')
for relative in subprocess.check_output(['git','ls-tree','-r','--name-only','d8635bf',str(BINDING),str(BINDING.with_suffix('.rs'))],cwd=REPO).decode().splitlines():
    output=SOURCE/relative; output.parent.mkdir(parents=True,exist_ok=True)
    output.write_bytes(subprocess.check_output(['git','show','d8635bf:'+relative],cwd=REPO))
for name,source in {
    'hash.rs': HERE.parent/'integration/overlay'/BINDING/'hash.rs',
    'hash_set.rs': HERE.parent/'integration/overlay'/BINDING/'hash_set.rs',
    'radix.rs': HERE.parent/'radix/src/binding/radix.rs',
    'bloom.rs': HERE.parent/'bloom/src/binding/bloom.rs',
}.items(): shutil.copyfile(source,SOURCE/BINDING/name)
sys.path.insert(0,str(OVERLAY/'bench/tools'))
spec=importlib.util.spec_from_file_location('coverage_checker',OVERLAY/'bench/tools/check-api-coverage.py')
checker=importlib.util.module_from_spec(spec);spec.loader.exec_module(checker)
checker.ROOT=SOURCE;checker.BINDING=SOURCE/BINDING
source=checker.source_inventory()
inventory=json.loads(subprocess.check_output(['git','show','d8635bf:bench/api-coverage.json'],cwd=REPO))
old={row['method'] for row in inventory['source_declarations']}
new=[row for row in source if row['method'] not in old]
kind_for_prefix={'HashMap':'hash-map','HashSet':'hash-set','Radix':'radix-map','Bloom':'bloom-filter'}
def owner_kind(method):
    return next(kind for prefix,kind in kind_for_prefix.items() if method.startswith(prefix))
for row in new:
    inventory['methods'].append({'method':row['method'],'category':'timed_scoped','kinds':[owner_kind(row['method'])],
        'reason':'Public scoped collection operation, required at every selected size and placement.'})
constructors=['HashMap::new','HashSet::new','RadixMap::new','BloomFilter::new','BloomFilter::with_config','BloomConfig::new']
for method in constructors:
    inventory['methods'].append({'method':method,'category':'timed_constructor','kinds':[owner_kind(method)],
        'reason':'Timed construction of an empty scratch collection (or its explicit configuration) attached through the owning module.'})
new_kinds=sorted(set(kind_for_prefix.values()))
for row in inventory['methods']:
    if row['method']=='Collection::bind': row['kinds']=sorted(set(row['kinds'])|set(new_kinds))
inventory['methods'].sort(key=lambda row:row['method'])
inventory['source_declarations']=source
inventory['full_suite']['kinds']=sorted(set(inventory['full_suite']['kinds'])|set(new_kinds))
for kind in new_kinds:inventory['case_catalog'][kind]=[{'operation':'populate','methods':[]}]
for line in (HERE/'host-probe/catalog.tsv').read_text().splitlines():
    kind,operation,methods=line.split('\t')
    inventory['case_catalog'][kind].append({'operation':operation,'methods':methods.split(',')})
for kind in new_kinds:inventory['case_catalog'][kind].sort(key=lambda row:row['operation'])
# The inventory source witness is the assembled frozen tree; existing external
# qualification witnesses remain actual repository paths, not placeholder files.
checker.ROOT=REPO
checker.source_inventory=lambda:source
required,known=checker.validate_inventory(inventory)
(OVERLAY/'bench/api-coverage.json').write_text(json.dumps(inventory,indent=2)+'\n')
receipt={'source':'d8635bf + isolated new binding files; rerun canonical checker after integration',
 'source_sha256':{str(path.relative_to(SOURCE)):hashlib.sha256(path.read_bytes()).hexdigest() for path in sorted(SOURCE.rglob('*.rs'))},
 'declared_scoped_methods':len(source),'new_scoped_methods':len(new),
 'new_kind_cases':{kind:len(inventory['case_catalog'][kind]) for kind in new_kinds},
 'required_new_methods':{kind:len(required[kind]) for kind in new_kinds}}
(HERE/'coverage-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps(receipt,indent=2))
