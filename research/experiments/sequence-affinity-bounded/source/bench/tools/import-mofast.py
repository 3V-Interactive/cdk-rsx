#!/usr/bin/env python3
"""Copy verified archived mo:fast observations; never execute or edit the source repo."""
from pathlib import Path
import hashlib,json,shutil,sys
root=Path(__file__).resolve().parents[1]
source=Path(sys.argv[1]) if len(sys.argv)>1 else root.parents[1]/'motoko_experiments/plugins/benchmarks/results/comparator-dispatch/candidate'
out=root/'reference/mo-fast'
out.mkdir(parents=True,exist_ok=True)
manifest=json.loads((source/'manifest.json').read_text())
results=json.loads((source/'results.json').read_text())
selected=[row for row in results if row['family']=='mutable-map' and row['variant']=='direct' and row['size'] in [1000,10000,100000]]
assert len(selected)==12
files={'results.json','provenance.json','harness/Test.mo'}
for row in selected:
    case=row['metrics_key'].split('::')[0]
    files.add(f'sources/generated/{case}/main.mo')
    for trial in range(1,4):
        files.add(f'raw/trial-{trial}/{case}/test-metrics.json')
        files.add(f'raw/trial-{trial}/{case}/wasm.json')
verified={}
for relative in sorted(files):
    data=(source/relative).read_bytes()
    digest=hashlib.sha256(data).hexdigest()
    assert manifest[relative]==digest, f'archive changed: {relative}'
    destination=out/relative
    destination.parent.mkdir(parents=True,exist_ok=True)
    destination.write_bytes(data)
    verified[relative]=digest
shutil.copyfile(source.parent/'compiler-source-verification.json',out/'compiler-source-verification.json')
(out/'selected.json').write_text(json.dumps(selected,indent=2)+'\n')
(out/'import.json').write_text(json.dumps({'source':str(source),'source_manifest_sha256':hashlib.sha256((source/'manifest.json').read_bytes()).hexdigest(),'verified_files':verified,'selection':'family mutable-map, variant direct, sizes 1000/10000/100000','measured_here':False,'notes':['PocketIC 10 archive, compared with PocketIC 16 Rust observations','Motoko Nat64 keys and Nat values; logical values fit u64','Method-local maps; no persistent-root open or transactions','No archived 100-row case','heapBytes/maxLiveBytes are nonnegative deltas, totalAllocatedBytes is cumulative allocation, none is equivalent to Rust stored capacity']},indent=2)+'\n')
print(f'Imported {len(selected)} cases / {sum(len(r["samples"]) for r in selected)} measurements; {len(files)} source files verified.')
