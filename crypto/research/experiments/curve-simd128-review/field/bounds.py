#!/usr/bin/env python3
import json,re
from pathlib import Path
ROOT=Path(__file__).resolve().parent
narrowings=[];maximum=0
class Bound:
 def __init__(self,hi,name=''):self.hi=hi;self.name=name
 def __add__(self,b):
  global maximum
  b=b if isinstance(b,Bound) else Bound(b)
  value=self.hi+b.hi;assert value<1<<64,('add',hex(self.hi),hex(b.hi))
  maximum=max(maximum,value);return Bound(value)
 __radd__=__add__
 def __mul__(self,b):
  global maximum
  b=b if isinstance(b,Bound) else Bound(b)
  value=self.hi*b.hi;assert value<1<<64,('mul',hex(self.hi),hex(b.hi))
  maximum=max(maximum,value);return Bound(value)
 __rmul__=__mul__
 def __rshift__(self,n):return Bound(self.hi>>n)
 def __and__(self,n):return Bound(min(self.hi,n))
 def narrow(self):
  assert self.hi<1<<32,('narrow',hex(self.hi))
  narrowings.append(self.hi);return Bound(self.hi)
 def widen(self):return self
class Word:
 @staticmethod
 def splat(n):return Bound(n)
source=(ROOT/'field.rs').read_text()
body=source.split('fn mul_inner(&self, rhs: &Self) -> Self {',1)[1].split('Self([r0, r1, r2, r3, r4, r5, r6, r7, r8, r9])',1)[0]
# Evaluate the frozen schedule with conservative independent upper bounds;
# each masked carry is allowed its entire mask, so correlations are not assumed.
env={'Word':Word}
for statement in body.split(';'):
 s=' '.join(statement.split()).strip()
 if not s:continue
 if re.match(r'let mut [cd]: Wide$',s):continue
 s=re.sub(r'^let (?:mut )?','',s)
 s=re.sub(r'0x([0-9A-Fa-f]+)u64',r'0x\1',s)
 s=s.replace(' as u32','').replace('Word::splat','Word.splat')
 match=re.match(r'([ab])(\d) = (?:self|rhs)\.0\[\d\]$',s)
 if match:
  i=int(match.group(2));env[match.group(1)+str(i)]=Bound((1<<(30 if i<9 else 26))-1);continue
 # Only trusted fixed integer/field expressions remain after these substitutions.
 exec(s,{'__builtins__':{}},env)
receipt={'commit':'ffe6a33400c91cee12495ad0f023ead300df5f01','scope':'Conservative nonnegative interval evaluation of exact frozen multiplication schedule; all low limbs <=2^30-1, high <=2^26-1. Each mask allows its whole independent range.','max_intermediate_u64_upper_bound':hex(maximum),'max_intermediate_below_2pow64':maximum<1<<64,'narrow_calls_checked':len(narrowings),'largest_narrow_upper_bound':hex(max(narrowings)),'all_narrow_upper_bounds_below_2pow32':all(n<1<<32 for n in narrowings),'output_limb_upper_bounds':[hex(env['r'+str(i)].hi) for i in range(10)],'result':'PASS'}
(ROOT/'bounds-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps(receipt,indent=2))
