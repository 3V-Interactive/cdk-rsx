#!/usr/bin/env python3
"""Inspect the exact new Rust corpus/admission geometry without compilation."""
from pathlib import Path
import ast,hashlib,json,re
root=Path('/dev/shm/gc-prg-batch-bench-r3-20261031')
p=root/'candidate/crypto/bench/garbled-circuit/canister/src/secret_batch.rs'
s=p.read_text()
array=re.search(r'for \(index, \(first_query, count\)\) in \[(.*?)\]\s*\.into_iter',s,re.S)[1]
pairs=[]
for line in array.splitlines():
    m=re.fullmatch(r'\s*\((.+), (\d+)\),\s*',line)
    if not m: continue
    expr=m[1].replace('u32::MAX as u64',str((1<<32)-1)).replace('u64::MAX',str((1<<64)-1))
    parsed=ast.parse(expr,mode='eval')
    assert all(isinstance(node,(ast.Expression,ast.BinOp,ast.Constant,ast.Sub,ast.Add,ast.LShift)) for node in ast.walk(parsed))
    pairs.append((eval(compile(parsed,'<bounded fixture expression>','eval'),{'__builtins__':{}}),int(m[2])))
assert len(pairs)==17
assert 'purpose: [0, 1, 127, 128, 255][index % 5]' in s
assert 'output_offset: ((index * 7 + profile as usize) % 32) as u8' in s
cases=[]
for profile in range(3):
    for index,(first,count) in enumerate(pairs):
        cases.append(dict(profile=profile,first_query=str(first),purpose=[0,1,127,128,255][index%5],count=count,output_offset=(index*7+profile)%32))
assert len(cases)==51
assert sum(c['count']*32 for c in cases)==21696<24*1024
accepted=[];rejected=[]
for c in cases:
    first=int(c['first_query']);n=c['count']
    ok=n==0 or first+n-1<(1<<64)
    (accepted if ok else rejected).append(c)
    assert 0<=c['output_offset']<=31 and n<=128
    start=c['output_offset'];end=start+n*32
    # Region bounds used by safe as_chunks_mut<32>, independent of byte values.
    assert (end-start)%32==0
    assert end+32<=31+128*32+32
    if ok:
        for offset in range(0,n,4):
            count=min(4,n-offset)
            queries=[first+offset+min(lane,count-1) for lane in range(4)]
            assert all(0<=query<(1<<64) for query in queries)
            assert queries[:count]==list(range(first+offset,first+offset+count))
assert len(accepted)==42 and len(rejected)==9
assert sum(c['count']*32 for c in rejected)==960
assert sum(c['count']*32 for c in accepted)==20736
assert len([c for c in accepted if c['count']==0 and int(c['first_query'])==(1<<64)-1])==3
assert len([c for c in accepted if c['count']%4])==27
# Existing upstream oracle and the original 50-case corpus remain byte-identical.
old=root/'baseline/crypto/bench/garbled-circuit/canister/src/game_prg.rs'
new=root/'candidate/crypto/bench/garbled-circuit/canister/src/game_prg.rs'
assert old.read_bytes()==new.read_bytes()
receipt=dict(status='PASS',cases=len(cases),cohorts=1,output_bytes=21696,accepted_cases=42,
    rejected_cases=9,accepted_secret_bytes=20736,untouched_rejected_bytes=960,
    partial_final_groups=27,empty_at_u64_max=3,
    source_sha256=hashlib.sha256(p.read_bytes()).hexdigest(),
    upstream_oracle_and_original_stream_corpus_unchanged=True,
    cases_json=cases,scope='Source-parsed corpus/query/byte geometry and preservation; not compiled native/Wasm execution')
(root/'proof/geometry.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps({k:v for k,v in receipt.items() if k!='cases_json'},indent=2))
