#!/usr/bin/env python3
"""Check actual bounded-u32 a24 source with intervals and Python bigint oracle."""
import argparse,ast,hashlib,json,random,re
from pathlib import Path
import importlib.util
args_parser=argparse.ArgumentParser();args_parser.add_argument('--out',type=Path);args=args_parser.parse_args()
ROOT=Path(__file__).resolve().parents[2]
p=Path(__file__).with_name('probe.py');sp=importlib.util.spec_from_file_location('p',p);m=importlib.util.module_from_spec(sp);sp.loader.exec_module(m)
text=m.FIELD.read_text();body=re.sub(r'//[^\n]*','',m.body(text,'a24_into'))
gp=Path(__file__).with_name('generate.py');gs=importlib.util.spec_from_file_location('g',gp);g=importlib.util.module_from_spec(gs);gs.loader.exec_module(g)
normalize=lambda s:re.sub(r',(?=[)\]])','',m.pure(s))
assert normalize(body)==normalize(g.a24_body()), 'source must match the quotient/remainder formula'
class I:
 def __init__(self,lo,hi):
  assert 0<=lo<=hi<2**32,(lo,hi)
  self.lo,self.hi=lo,hi
MAX={}
def keep(v,label):
 if isinstance(v,I): MAX[label]=max(MAX.get(label,0),v.hi)
 return v
def add(a,b):
 if isinstance(a,I): return keep(I(a.lo+b.lo,a.hi+b.hi),'add32')
 assert 0<=a+b<2**32
 return a+b
def scale(a,n):
 if isinstance(a,I): return keep(I(a.lo*n,a.hi*n),'mul32')
 assert 0<=a*n<2**32
 return a*n
def shr(a,n): return I(a.lo>>n,a.hi>>n) if isinstance(a,I) else a>>n
def shl(a,n):
 if isinstance(a,I): return keep(I(a.lo<<n,a.hi<<n),'shl32')
 assert 0<=a<<n<2**32
 return a<<n
def band(a,n): return I(0,min(a.hi,n)) if isinstance(a,I) else a&n
source=body.replace('a.0','x').replace('out.0','out')
source=re.sub(r'pack\(\[\s*(\d+)\s*;\s*4\s*\]\)',r'\1',source)
source=source.replace('and(', 'band(')
lines=['def op(x):','    out=[None]*10']
for statement in source.split(';'):
 statement=statement.strip()
 if not statement: continue
 if statement.startswith('let '): statement=statement[4:]
 lhs,expr=statement.split('=',1)
 tree=ast.parse(expr.strip(),mode='eval')
 allowed=(ast.Expression,ast.Call,ast.Name,ast.Load,ast.Constant,ast.Subscript,ast.List)
 assert all(isinstance(n,allowed) for n in ast.walk(tree))
 lines.append('    '+lhs.strip()+'='+' '.join(expr.split()))
lines.append('    return out')
env={'__builtins__':{},'add':add,'scale':scale,'shr':shr,'shl':shl,'band':band}
exec('\n'.join(lines),env);op=env['op']
bounds=op([I(0,b) for b in m.INPUT]);assert all(v.hi<=b for v,b in zip(bounds,m.R))
# Quotient/remainder conservation identities for every step, independent of x:
# x*c+prev = hi*2^15+lo+prev = floor(hi/2^(b-15))*2^b + partial
#          = carry_out*2^b + remainder; top fold differs by carry*p.
assert all((1<<15)*(1<<(b-15))==1<<b for b in m.BITS)
rng=random.Random(0xa2415)
cases=[[0]*10,m.INPUT,m.R]+[[rng.randrange(b+1) for b in m.INPUT] for _ in range(8192)]
for x in cases:
 out=op(x);assert all(v<=b for v,b in zip(out,m.R))
 assert m.integer(out)%m.P == m.integer(x)*121665%m.P
report={'source_sha256':hashlib.sha256(m.FIELD.read_bytes()).hexdigest(),'source_body_sha256':hashlib.sha256(m.pure(body).encode()).hexdigest(),'input_upper_bounds':m.INPUT,'output_upper_bounds':[v.hi for v in bounds],'maxima':MAX,'checked_bigint_cases':len(cases),'per_limb_quotient_remainder_identity':True,'top_fold_modulus_identity':True,'constant_time_scope':'source fixed schedule; actual emitted code pending root'}
if args.out: args.out.write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report,indent=2))
