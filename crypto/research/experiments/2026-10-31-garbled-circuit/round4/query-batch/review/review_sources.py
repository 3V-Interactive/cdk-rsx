#!/usr/bin/env python3
"""Read-only independent source identities, patch replay, and bounded geometry checks."""
from pathlib import Path
import hashlib,json,re,subprocess,datetime
S=Path('/dev/shm/gc-blake3-query-batch-20261031')
R=Path('/dev/shm/gc-blake3-query-review-20261031')
ROOT=Path('/srv/shared/code/newstack')
sha=lambda b:hashlib.sha256(b).hexdigest()
# Replay exact unified hunks in memory to prove the audited candidate is this patch.
patch=(S/'candidate.patch').read_text(); patched=[]
for part in re.split(r'(?m)^--- ',patch)[1:]:
 lines=part.splitlines(keepends=True)
 old=lines[0].strip(); new=lines[1][4:].strip(); assert new.startswith('b/')
 rel=new[2:]; source=[] if old=='/dev/null' else (S/'base'/old[2:]).read_text().splitlines(keepends=True)
 result=[]; pos=0; i=2
 while i<len(lines):
  m=re.fullmatch(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@[^\n]*\n?',lines[i]); assert m,lines[i]
  target=int(m[1])-1 if int(m[1]) else 0
  result.extend(source[pos:target]); pos=target; i+=1
  while i<len(lines) and not lines[i].startswith('@@'):
   line=lines[i]; i+=1
   if line.startswith(' '): assert source[pos]==line[1:]; result.append(line[1:]); pos+=1
   elif line.startswith('-'): assert source[pos]==line[1:]; pos+=1
   elif line.startswith('+'): result.append(line[1:])
   else: raise AssertionError(line)
 result.extend(source[pos:]); value=''.join(result).encode()
 assert value==(S/'candidate'/rel).read_bytes(),rel
 patched.append({'path':rel,'sha256':sha(value),'bytes':len(value)})
assert len(patched)==6
assert json.loads((R/'model-rerun.json').read_text())==json.loads((S/'model-result.json').read_text())
# Independently execute the exact helper's fixed-lane shuffle pattern on unique symbols.
def lo32(a,b): return [a[0],b[0],a[1],b[1]]
def hi32(a,b): return [a[2],b[2],a[3],b[3]]
def lo64(a,b): return a[:2]+b[:2]
def hi64(a,b): return a[2:]+b[2:]
a,b,c,d=[[f'w{w}/lane{lane}' for lane in range(4)] for w in range(4)]
ab01,ab23,cd01,cd23=lo32(a,b),hi32(a,b),lo32(c,d),hi32(c,d)
actual=[lo64(ab01,cd01),hi64(ab01,cd01),lo64(ab23,cd23),hi64(ab23,cd23)]
assert actual==[[f'w{w}/lane{lane}' for w in range(4)] for lane in range(4)]
# Admission/cast/multiplication proof witnesses include maximal possible valid slice lengths.
# A Rust allocation/slice has byte extent <=isize::MAX, hence len<=isize::MAX//32.
MAX=(1<<64)-1; geometries=0
for bits in (32,64):
 max_len=((1<<(bits-1))-1)//32
 lengths=sorted(set([0,1,2,3,4,5,7,8,9,15,16,17,999,1000,max_len-3,max_len-2,max_len-1,max_len]))
 for n in lengths:
  starts={0,1,255,(1<<32)-1,1<<32,(1<<63),MAX}
  if n: starts|={MAX-(n-1),max(0,MAX-(n-2))}
  for first in sorted(starts):
   valid=n==0 or first+n-1<=MAX
   if not valid: geometries+=1; continue
   if n:
    groups={0,(n-1)//4}
    for g in groups:
     off=g*4; assert 0<=off<n and off<(1<<bits) and off<=MAX
     active=min(4,n-off); query=first+off
     qs=[query+min(lane,active-1) for lane in range(4)]
     assert all(first<=q<=first+n-1<=MAX for q in qs)
     for lane in range(active):
      assert qs[lane]==first+off+lane
      assert 32*(off+lane)+16+16<=32*n
   geometries+=1
source_paths=[x['path'] for x in patched]+[
 'crypto/algo/hash/vendor/blake3/src/lib.rs','crypto/algo/hash/vendor/blake3/build.rs',
 'crypto/algo/hash/vendor/blake3/src/platform.rs','crypto/algo/hash/vendor/blake3/src/portable.rs',
 'crypto/algo/garbled-circuit/suite.txt',
 'crypto/algo/hash/vendor/blake3/LICENSE_CC0','crypto/algo/hash/vendor/blake3/LICENSE_A2',
 'crypto/algo/hash/vendor/blake3/LICENSE_A2LLVM',
 'rrt/bench/fourcans-rsx/node_modules/@noble/hashes/blake3.js',
 'rrt/bench/fourcans-rsx/node_modules/@noble/hashes/package.json']
inputs=[]
for rel in source_paths:
 candidate=S/'candidate'/rel; p=candidate if candidate.exists() else ROOT/rel
 b=p.read_bytes(); inputs.append({'path':rel,'sha256':sha(b),'bytes':len(b),'review_source':str(p),'main_matches':b==(ROOT/rel).read_bytes()})
assert all(x['main_matches'] for x in inputs)
assert sha((ROOT/'crypto/algo/hash/vendor/blake3/src/lib.rs').read_bytes())==json.loads((S/'baseline-sha256.json').read_text())['crypto/algo/hash/vendor/blake3/src/lib.rs']
result={'schema':'gc-round4-blake3-query-source-review-v1','reviewed_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'status':'PASS_SOURCE_AND_MODEL_PENDING_ACTUAL_IC','patch_replay_files':patched,'inputs':inputs,'source_coupled_model':json.loads((R/'model-rerun.json').read_text()),'bounded_independent_checks':{'transpose_symbolic_words':16,'range_geometry_witnesses':geometries,'pointer_store_bytes_per_live_output':32,'scratch_bytes':640},'functional_findings':[], 'qualification_limit':'No Cargo/build/PocketIC invocation by reviewer; native and installed target qualification remain root-owned.'}
(R/'source-review.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'status':result['status'],'patch_files':len(patched),'pinned_inputs':len(inputs),'range_witnesses':geometries,'model_compared_outputs':result['source_coupled_model']['comparedOutputs']},indent=2))
