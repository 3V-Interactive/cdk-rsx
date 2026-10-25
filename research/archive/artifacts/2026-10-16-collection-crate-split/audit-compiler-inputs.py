#!/usr/bin/env python3
"""Archive compiler dep-info and prove all local benchmark inputs are frozen."""
from pathlib import Path
import argparse,hashlib,json,shutil
p=argparse.ArgumentParser();p.add_argument('action',choices=['capture','verify']);args=p.parse_args()
a=Path(__file__).resolve().parent;r=a.parents[2];manifest=json.loads((a/'source.json').read_text());dest=a/'compiler-dep-info';h=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
names=['map_retained','map_stable','set','deque','history_ring','append_log','node_store','rtree','cell','blob']
if args.action=='capture':
    assert not dest.exists(),'refuse overwriting dep-info archive'
    dest.mkdir()
    for stem in names:
        source=r/'bench/target/wasm64-unknown-unknown/release'/f'cdk_rsx_bench_{stem}.d'
        shutil.copy2(source,dest/source.name)
dependencies={};dep_info={}
for stem in names:
    p=dest/f'cdk_rsx_bench_{stem}.d';paths=[]
    # Cargo rustc emits one target rule on the first line; repository paths have no spaces.
    for word in p.read_text().splitlines()[0].split(': ',1)[1].split():
        f=Path(word).resolve()
        if f.is_relative_to(r) and 'target' not in f.relative_to(r).parts:
            key=str(f.relative_to(r));assert key in manifest,key;assert h(f)==manifest[key],key;paths.append(key)
    dependencies[stem]=sorted(set(paths));dep_info[str(p.relative_to(a))]=h(p)
record={'method':'Compiler-emitted dep-info archived immediately after actual collection-crate split benchmark rebuild. Last placement per collection shares source dependencies. First-line target rule parsed; all local non-target inputs must exist in primary manifest. Cargo manifests/locks/compiler config are also separately frozen.','primary_manifest_sha256':h(a/'source.json'),'parser_path':str(Path(__file__).relative_to(a)),'parser_sha256':h(Path(__file__)),'dep_info_hashes':dep_info,'dependencies':dependencies,'missing':[]}
if args.action=='capture':(a/'compiler-input-audit.json').write_text(json.dumps(record,indent=2)+'\n')
else:assert record==json.loads((a/'compiler-input-audit.json').read_text())
print('PASS',len(set(sum(dependencies.values(),[]))),'local compiler dependencies')
