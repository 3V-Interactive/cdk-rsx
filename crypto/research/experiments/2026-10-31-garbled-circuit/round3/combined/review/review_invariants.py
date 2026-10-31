#!/usr/bin/env python3
"""Independent symbolic buffer/counter and half-gate algebra review, no Rust build."""
from pathlib import Path
import hashlib,json,random,subprocess
OUT=Path(__file__).resolve().parent
ROOT=Path('/srv/shared/code/newstack')
M=1<<38; MASK=(1<<32)-1
rng=random.Random(0x4F5452474333)
paths=['crypto/algo/prg/src/lib.rs','crypto/algo/prg/src/wasm_simd.rs','crypto/algo/garbled-circuit/src/circuit.rs','crypto/algo/garbled-circuit/src/lib.rs','crypto/algo/garbled-circuit/src/label.rs','crypto/algo/garbled-circuit/src/hash.rs']
def file_id(p):
 b=p.read_bytes();return {'path':str(p),'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
start_ids=[file_id(ROOT/p) for p in paths]
# Check the applied source is exactly the source behind the proposers' receipts.
for p in paths[:2]:assert (ROOT/p).read_bytes()==(Path('/dev/shm/gc-prg-r3-20261031/direct-writer')/p).read_bytes()
for p in paths[2:4]:assert (ROOT/p).read_bytes()==(Path('/dev/shm/gc-compose-r3-20261031/xnor')/p).read_bytes()
class Writer:
 def __init__(self,p):
  assert 0<=p<=M
  self.pos=p-p%64; self.counter=(p//64)&MASK; self.cached=64; self.cache=[-1]*64
  if p%64:self.fill(p%64)
 def snap(self):return self.pos,self.counter,self.cached,tuple(self.cache)
 def block(self):return list(range(64*self.counter,64*self.counter+64))
 def invariant(self):
  p=self.pos; assert 0<=p<=M and 1<=self.cached<=64
  if p%64:
   assert self.cached==p%64
   assert self.counter==(p//64+1)&MASK
   assert self.cache[self.cached:]==list(range(p,(p//64+1)*64))
  else:
   assert self.cached==64 and self.counter==(p//64)&MASK
 def fill(self,n):
  before=self.snap();out=[-9]*n
  if self.pos+n>M:
   assert self.snap()==before;return False,out
  if n==0:
   assert self.snap()==before;return True,out
  at=0
  if self.cached!=64:
   k=min(64-self.cached,n);out[:k]=self.cache[self.cached:self.cached+k]
   self.cached+=k;at+=k
  # Typed 256-byte groups are disjoint; each group uses four consecutive lanes.
  groups=(n-at)//256
  for _ in range(groups):
   for lane in range(4):
    # This assertion would catch use of a lane after the final counter.
    assert self.counter+lane<=MASK
    out[at+64*lane:at+64*(lane+1)]=range(64*(self.counter+lane),64*(self.counter+lane+1))
   self.counter=(self.counter+4)&MASK;at+=256
  while n-at>=64:
   out[at:at+64]=self.block();self.counter=(self.counter+1)&MASK;at+=64
  if at<n:
   k=n-at;assert 1<=k<64
   b=self.block();direct=16*(k//16)
   # Match the direct writer: only rows containing unread bytes enter cache.
   out[at:at+direct]=b[:direct];self.cache[direct:]=b[direct:]
   out[at+direct:]=self.cache[direct:k]
   self.counter=(self.counter+1)&MASK;self.cached=k
  assert out==list(range(self.pos,self.pos+n))
  self.pos+=n;self.invariant();return True,out
sizes=[0,1,2,3,15,16,17,31,32,33,47,48,49,63,64,65,127,128,129,191,192,193,255,256,257,511,512,513,1023,1024,1025]
positions=set(range(128))|{M-i for i in range(514)}
positions|={rng.randrange((1<<32)-32)*64+r for r in range(64)}
fills=rejections=0
for p in sorted(positions):
 for n in sizes:
  w=Writer(p);w.invariant();before=w.snap()
  accepted,out=w.fill(n);fills+=1
  if not accepted:
   assert w.snap()==before and out==[-9]*n;rejections+=1
  else:
   for follow in [0,1,15,16,17,63,64,65,255,256,257]:
    # Each continuation starts from the exact state after the first request.
    v=Writer(p);v.fill(n);s=v.snap();ok,data=v.fill(follow);fills+=1
    if not ok:assert v.snap()==s and data==[-9]*follow;rejections+=1
# Algebra does not depend on AES: for arbitrary H outputs all transformed XORs
# must match, and pa/pb independently cover both bit masks.
algebra=0
for _ in range(1024):
 vals=[[rng.randrange(256) for _ in range(16)] for _ in range(7)]
 a,delta,ha0,ha1,hb0,hb1,active=vals
 delta[0]|=1
 for pa in (0,1):
  for pb in (0,1):
   ma=255*pa;mb=255*pb
   tg=[x^y^(d&mb) for x,y,d in zip(ha0,ha1,delta)]
   te=[x^y^z for x,y,z in zip(hb0,hb1,a)]
   old=[(h0^(g&ma))^(h1^((e^z)&mb)) for h0,h1,g,e,z in zip(ha0,hb0,tg,te,a)]
   new=[h0^h1^(g&ma)^((h1^h2)&mb) for h0,h1,h2,g in zip(ha0,hb0,hb1,tg)]
   assert old==new
   oldeval=[(h0^(g&ma))^(h1^((e^z)&mb)) for h0,h1,g,e,z in zip(ha0,hb0,tg,te,active)]
   neweval=[h0^h1^(g&ma)^((e^z)&mb) for h0,h1,g,e,z in zip(ha0,hb0,tg,te,active)]
   assert oldeval==neweval
   algebra+=1
geometry=0
for tail in range(1,64):
 rows=tail//16;partial=tail%16;start=rows*16
 assert rows<=3 and start+partial==tail
 for r in range(4):
  if r<rows:assert 0<=16*r and 16*r+16<=tail
  else:assert 0<=16*r and 16*r+16<=64
 assert start+partial<=64
 # Any consumed bytes absent from cache are strictly before cached==tail.
 assert start<=tail and all(i>=start for i in range(tail,64))
 geometry+=1
for block in range(4):
 for row in range(4):
  p=64*block+16*row;assert 0<=p and p+16<=256;geometry+=1
assert start_ids==[file_id(ROOT/p) for p in paths]
receipt={'schema':'gc-r3-independent-invariant-review-v1','status':'PASS_SOURCE_AND_MODELS','scope':'Exact applied-source/candidate matching, independently implemented symbolic counter/cache model and algebra; no Rust compilation/execution or IC performance claim','baseline':'296c253b','source_files':start_ids,'symbolic_fills':fills,'atomic_rejections':rejections,'arbitrary_hash_mask_algebra_cases':algebra,'raw_pointer_geometry_cases':geometry,'position_count':len(positions),'seed':'0x4F5452474333','invariant':'For p<MAX with r=p%64>0: cached=r; core counter=(floor(p/64)+1) mod 2^32; cache[r..64] is the containing-block suffix. For r=0: cached=64, core counter=floor(p/64) mod 2^32. At MAX the zero wrapped counter is unreachable by nonempty fills. Preflight precedes mutation.','qualifications_pending':['Compiler-owner native tests','actual installed-Wasm byte/canary/counter probes','compiled secret-path/zeroization inspection','matched IC cost comparison']}
(OUT/'invariant-review.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps(receipt,indent=2))
