#!/usr/bin/env python3
"""Source exponent/schedule check for guarded selected-kernel inversion."""
import hashlib,json,re
from pathlib import Path
ROOT=Path(__file__).resolve().parents[3]
PARENT=ROOT/'src/montgomery/simd128.rs'
text=PARENT.read_text()
def body(name):
 start=text.index('{',text.index('fn '+name))+1
 end,depth=start,1
 while depth:
  depth+=(text[end]=='{')-(text[end]=='}');end+=1
 return text[start:end-1]
def normalize(x):return re.sub(r',(?=[)\]])','',re.sub(r'\s+','',re.sub(r'//[^\n]*','',x)))
expected='''
 debug_assert!(N>0);
 square_into(out,input);
 let mut temporary=SecretFields([Fe::zero()]);
 for _ in 0..(N-1)/2 {
  square_into(&mut temporary.0[0],out);
  square_into(out,&temporary.0[0]);
 }
 if N%2==0 {
  square_into(&mut temporary.0[0],out);
  *out=temporary.0[0];
 }
'''
assert normalize(body('square_n_into'))==normalize(expected)
s=body('invert_into')
assert 'SecretFields([Fe::zero(); 11])' in s
registers={'x':1};squares=0;multiplies=0;instructions=[];powers={}
for line in re.sub(r'//[^\n]*','',s).splitlines():
 line=line.strip()
 if line.startswith('square_n_into'):
  n,dst,src=re.fullmatch(r'square_n_into::<(\d+)>\((\w+), (\w+)\);',line).groups();n=int(n)
  assert n>0 and 1+2*((n-1)//2)+int(n%2==0)==n
  assert dst!=src and src in registers
  registers[dst]=registers[src]*(1<<n);squares+=n;powers[n]=n
 elif line.startswith('square_into'):
  dst,src=re.fullmatch(r'square_into\((\w+), (\w+)\);',line).groups()
  assert dst!=src and src in registers
  registers[dst]=2*registers[src];squares+=1
 elif line.startswith('mul_into'):
  dst,left,right=re.fullmatch(r'mul_into\((\w+), (\w+), (\w+)\);',line).groups()
  assert dst not in (left,right) and left in registers and right in registers
  registers[dst]=registers[left]+registers[right];multiplies+=1
 else:continue
 instructions.append(line)
assert squares==254 and multiplies==11
assert registers['out']==(1<<255)-21
report={'parent_source_sha256':hashlib.sha256(PARENT.read_bytes()).hexdigest(),
'helper_body_sha256':hashlib.sha256(normalize(body('square_n_into')).encode()).hexdigest(),
'chain_body_sha256':hashlib.sha256(normalize(s).encode()).hexdigest(),
'squares':squares,'multiplies':multiplies,'final_exponent':str(registers['out']),
'zero_maps_to_zero':True,'fixed_public_power_counts':sorted(powers),'instructions':instructions,
'guarded_fields':{'chain':11,'power_temporary':1,'caller_output':1},
'ct_scope':'fixed positive addition chain and public loop/parity schedule; actual Wasm review pending'}
print(json.dumps(report,indent=2))
