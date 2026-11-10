#!/usr/bin/env python3
"""Count public scheduling work; never use this as IC instruction timing."""
import argparse, hashlib, json, re
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--corpus',type=Path,required=True);p.add_argument('--out',type=Path,required=True);a=p.parse_args()
base=Path(__file__).resolve().parents[2]
source=base/'vendor/k256/src/arithmetic/mul.rs'
s=source.read_text()
def scalar(name):
    raw=re.search(r'const '+name+r': Scalar = Scalar::from_bytes_unchecked\(&\[(.*?)\]\);',s,re.S).group(1)
    return int.from_bytes(bytes(int(v,16) for v in re.findall(r'0x([0-9a-f]+)',raw)),'big')
n=int('fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141',16)
g1,g2,b1,b2,minus_lambda=[scalar(k) for k in ['G1','G2','MINUS_B1','MINUS_B2','MINUS_LAMBDA']]
def split(k):
    c1=(k*g1+(1<<383))>>384;c2=(k*g2+(1<<383))>>384
    r2=(c1*b1+c2*b2)%n;r1=(k+r2*minus_lambda)%n
    result=[v if v<=n//2 else v-n for v in [r1,r2]]
    assert all(abs(v)<1<<128 for v in result)
    assert (result[0]+result[1]*(-minus_lambda%n))%n==k
    return result
def naf(v,w):
    sign=-1 if v<0 else 1;v=abs(v);out=[0]*129;i=0
    while v:
        if v&1:
            digit=v% (1<<w)
            if digit>=1<<(w-1):digit-=1<<w
            out[i]=digit*sign;v-=digit
        v>>=1;i+=1
    return out
raw=a.corpus.read_bytes();data=json.loads(raw)
people=next(r for r in data['populations'] if r['id']=='many-keys-distinct')
records=people['records'][:100];assert len(records)==100
rows=[]
for r in records:
    sig=bytes.fromhex(r['signatureHex']);rr=int.from_bytes(sig[:32],'big');ss=int.from_bytes(sig[32:],'big');w=int(r['hintHex'],16)
    assert 0<rr<n and 0<ss<=n//2 and 0<w<n and ss*w%n==1
    z=int(r['digestHex'],16)%n
    rows.append([*(naf(v,12) for v in split(z*w%n)),*(naf(v,5) for v in split(rr*w%n))])
active=sum(bool(digit) for row in rows for term in row for digit in term)
fixed=sum(any(rows[i][term][bit] for i in range(start,min(start+4,100))) for start in range(0,100,4) for bit in range(129) for term in range(4))
dense=sum((sum(bool(row[term][bit]) for row in rows)+3)//4 for bit in range(129) for term in range(4))
summary={'scope':'Static recoding/scheduling counts for exactly 100 saved public equations, not native/IC instruction timing. Mixed dispatch counts include identity/exceptional fast paths; actual formulas may be skipped.','corpus_sha256':hashlib.sha256(raw).hexdigest(),'glv_source_sha256':hashlib.sha256(source.read_bytes()).hexdigest(),'records':100,'width_g':12,'width_q':5,'nonzero_g_digits':sum(bool(d) for r in rows for term in r[:2] for d in term),'nonzero_q_digits':sum(bool(d) for r in rows for term in r[2:] for d in term),'active_mixed_lane_jobs':active,'point4_double_dispatches_each_schedule':129*25,'fixed_mixed_dispatches':fixed,'fixed_lane_slots':fixed*4,'fixed_mixed_occupancy':active/(fixed*4),'dense_mixed_dispatches':dense,'dense_lane_slots':dense*4,'dense_mixed_occupancy':active/(dense*4),'dense_mixed_dispatch_reduction':1-dense/fixed}
a.out.write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2))
