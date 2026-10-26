#!/usr/bin/env python3
"""Exact convolution identities and interval bounds for the public Fp4 schedule."""
import argparse, ast, hashlib, json, re
from pathlib import Path
from public_fp4_karatsuba import expand
p=argparse.ArgumentParser();p.add_argument('--out',type=Path,required=True);p.add_argument('--mode',choices=['mul','square'],default='mul');a=p.parse_args()
source=Path(__file__).resolve().parents[1]/'vendor/k256/src/arithmetic/prepared/simd4/field.rs'
text,karatsuba=expand(source.read_text(),square=a.mode=='square');body=text.split('fn mul_inner<const SQUARE: bool>(&self, rhs: &Self) -> Self {',1)[1].split('Self([r0, r1, r2, r3, r4, r5, r6, r7, r8, r9])',1)[0]
body=re.sub(r'//[^\n]*','',body)
maximum=0;narrows=[];retained=[];env={}
class Bound:
 def __init__(self,upper):self.upper=upper
 def checked(self):
  global maximum
  assert 0<=self.upper<1<<64,hex(self.upper);maximum=max(maximum,self.upper);return self

def bound(v):return v if isinstance(v,Bound)else Bound(v)
def evaluate(node):
 if isinstance(node,ast.Constant):assert isinstance(node.value,int);return node.value
 if isinstance(node,ast.Name):return env[node.id]
 if isinstance(node,ast.BinOp):
  left=evaluate(node.left);right=evaluate(node.right)
  if isinstance(left,int)and isinstance(right,int):
   if isinstance(node.op,ast.Add):return left+right
   if isinstance(node.op,ast.Mult):return left*right
   if isinstance(node.op,ast.RShift):return left>>right
   if isinstance(node.op,ast.LShift):return left<<right
   if isinstance(node.op,ast.BitAnd):return left&right
  x,y=bound(left).upper,bound(right).upper
  if isinstance(node.op,ast.Add):return Bound(x+y).checked()
  if isinstance(node.op,ast.Mult):return Bound(x*y).checked()
  if isinstance(node.op,ast.RShift):return Bound(x>>y)
  if isinstance(node.op,ast.BitAnd):return Bound(min(x,y))
  raise AssertionError(ast.dump(node))
 if isinstance(node,ast.Call):
  assert isinstance(node.func,ast.Attribute)and not node.args
  value=bound(evaluate(node.func.value))
  if node.func.attr=='narrow':assert value.upper<1<<32;narrows.append(value.upper);return value
  if node.func.attr=='widen':return value
  raise AssertionError(ast.dump(node))
 raise AssertionError(ast.dump(node))

retained_names={'t9','t0','t1','t2'}|{f'u{i}'for i in range(9)}|{'d32'}
for raw in body.split(';'):
 statement=' '.join(raw.split()).strip()
 if not statement or re.fullmatch(r'let mut [cd]: Wide',statement):continue
 statement=re.sub(r'^let (?:mut )?','',statement)
 statement=re.sub(r'(0x[0-9A-Fa-f]+)u64',r'\1',statement)
 lane=re.fullmatch(r'([ab])(\d) = (?:self|rhs)\.0\[\d\]',statement)
 if lane:env[lane[1]+lane[2]]=Bound((1<<(30 if int(lane[2])<9 else 26))-1);continue
 parsed=ast.parse(statement).body;assert len(parsed)==1;node=parsed[0]
 if isinstance(node,ast.Assign):
  assert len(node.targets)==1 and isinstance(node.targets[0],ast.Name);name=node.targets[0].id;value=evaluate(node.value)
  env[name]=value
  if name in retained_names:
   upper=bound(value).upper;assert upper<1<<32,(name,hex(upper));retained.append({'name':name,'upper':hex(upper)})
 elif isinstance(node,ast.AugAssign):
  assert isinstance(node.target,ast.Name);name=node.target.id
  env[name]=evaluate(ast.BinOp(left=ast.Name(id=name),op=node.op,right=node.value))
 else:raise AssertionError(statement)
assert len(retained)==17 and len(narrows)==10
outputs=[bound(env[f'r{i}']).upper for i in range(10)]
assert all(x<=2*((1<<26)-1)for x in outputs[:9])and outputs[9]<=2*((1<<22)-1)
receipt={'result':'PASS','scope':'Conservative exact-source nonnegative interval analysis; independent mask ranges, no correlation assumptions. Not SIMD execution or timing.','field_sha256':hashlib.sha256(source.read_bytes()).hexdigest(),'input_bit_envelope':'first9 limbs <=2^30-1; top <=2^26-1','retained_intermediates':retained,'retained_values_below_2pow32':True,'actual_output_narrows':len(narrows),'all_output_narrows_below_2pow32':all(x<1<<32 for x in narrows),'max_wide_upper':hex(maximum),'all_wide_products_and_adds_below_2pow64':maximum<1<<64,'output_upper_bounds':[hex(x)for x in outputs],'outputs_within_magnitude_one':True}
receipt['scope']='Exact integer polynomial convolution identities and signed32/64 bounds, followed by conservative unsigned carry intervals; not SIMD execution or timing.'
receipt['karatsuba']=karatsuba
receipt['specialization']=a.mode
a.out.write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt,indent=2))
