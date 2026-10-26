#!/usr/bin/env python3
import gzip,hashlib,json,random,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parent
P=(1<<256)-(1<<32)-977
M=(1<<26)-1
rng=random.Random(0x12826ffecafe)
def limbs(n):return [(n>>(26*i))&M for i in range(9)]+[n>>(26*9)]
def number(a):return sum(v<<(26*i) for i,v in enumerate(a))
def packed(xs):return [list(xs[i%len(xs)]) for i in range(4)]
cases=[]
full=[(1<<30)-1]*9+[(1<<26)-1]
zero=[0]*10
edges=[zero,full,limbs(P),limbs(P-1),limbs(P+1),limbs((1<<256)-1),limbs(1<<256),limbs(15*P),limbs(15*P+1)]
edges += [[full[j] if (j+parity)%2 else 0 for j in range(10)] for parity in (0,1)]
for i in range(10):
 a=[0]*10;a[i]=full[i];edges.append(a)
for i,a in enumerate(edges):
 for j,b in enumerate(edges):cases.append(('M',(i+j)%16,packed([a,b,edges[(i+j)%len(edges)],zero]),packed([b,a,full,edges[(i+2*j)%len(edges)]])))
for i in range(4096):
 a=[[rng.randrange(1<<(30 if j<9 else 26)) for j in range(10)] for _ in range(4)]
 b=[[rng.randrange(1<<(30 if j<9 else 26)) for j in range(10)] for _ in range(4)]
 cases.append(('M',i%16,a,b))
for i in range(1024):
 a=[[rng.randrange(62*(1<<(26 if j<9 else 22))) for j in range(10)] for _ in range(4)]
 cases.append(('N',0,a,packed([zero])))
for k in range(0,63,4):
 vals=[limbs(j*P) for j in range(k,min(k+4,63))]
 cases.append(('N',0,packed(vals),packed([zero])))
payload=''.join(mode+' '+str(mask)+' '+' '.join(str(v) for a in (left,right) for lane in a for v in lane)+'\n' for mode,mask,left,right in cases).encode()
run=subprocess.run([str(ROOT/'probe')],input=payload,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
(ROOT/'probe.stderr').write_bytes(run.stderr)
assert run.returncode==0,run.stderr.decode()
outputs=run.stdout.decode().splitlines();assert len(outputs)==len(cases)
counts={'four_lane_multiply_groups':0,'normalization_only_groups':0,'field_lane_multiplications':0,'field_lane_squares':0,'zero_masks':0}
for index,((mode,mask,a,b),line) in enumerate(zip(cases,outputs)):
 tokens=line.split(); av=[number(v)%P for v in a];bv=[number(v)%P for v in b]
 position=0
 def field(expected):
  global position
  got=[int(v,16) for v in tokens[position:position+4]];position+=4
  assert got==expected,(index,mode,position,got,expected,a,b)
  assert all(v<P for v in got)
 field(av)
 expectedmask=sum((int(v==0)<<i) for i,v in enumerate(av))
 assert int(tokens[position])==expectedmask,(index,'zero',tokens[position],expectedmask,a)
 position+=1;counts['zero_masks']+=1
 field(av)
 if mode=='M':
  field([(x*y)%P for x,y in zip(av,bv)])
  field([(x*x)%P for x in av]);field([(x+y)%P for x,y in zip(av,bv)])
  field([(-x)%P for x in av]);field([bv[i] if mask&(1<<i) else av[i] for i in range(4)])
  assert int(tokens[position])==15,(index,'cancelzero',tokens[position]);position+=1;counts['zero_masks']+=1
  counts['four_lane_multiply_groups']+=1;counts['field_lane_multiplications']+=4;counts['field_lane_squares']+=4
 else:counts['normalization_only_groups']+=1
 assert position==len(tokens),(index,position,len(tokens))
with gzip.open(ROOT/'probe-output.txt.gz','wb') as out:out.write(run.stdout)
receipt={'frozen_commit':'ffe6a33400c91cee12495ad0f023ead300df5f01','scope':'Exact frozen field/lanes source in a native checked-model executable; independent Python integer mod-p oracle. Actual Wasm SIMD instructions not executed.','groups':len(cases),'counts':counts,'raw_multiply_envelope':'low limbs 0..2^30-1; top limb 0..2^26-1 (full upstream magnitude-eight bit envelope)','normalization_envelope':'low limbs <62*2^26; top limb <62*2^22 (magnitude31), plus zero representatives k*p through62*p','input_sha256':hashlib.sha256(payload).hexdigest(),'output_sha256':hashlib.sha256(run.stdout).hexdigest(),'result':'PASS'}
(ROOT/'probe-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps(receipt,indent=2))
