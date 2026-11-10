#!/usr/bin/env python3
"""Independent bounded local algebra; not a second complete AES model/build."""
from pathlib import Path
import re,json,hashlib
R=Path(__file__).resolve().parent
P=R/'proposal/crypto/algo/aes'
v=(P/'src/simd128/vector.rs').read_text()
def body(name):
 start=v.index('fn '+name);start=v.index('{',start);end=start+1;depth=1
 while depth:
  depth+=(v[end]=='{')-(v[end]=='}');end+=1
 return v[start+1:end-1]
perms={}
for name in ['shift_rows_1','shift_rows_3','final_rows','rotate_1_0','rotate_2_0']:
 b=body(name);p=list(map(int,re.search(r'i8x16_shuffle::<([0-9, ]+)>',b)[1].split(',')))
 assert p==list(map(int,re.findall(r'b\[(\d+)\]',b)))
 assert sorted(p)==list(range(16));perms[name]=p
for power,name in [(1,'shift_rows_1'),(2,'final_rows'),(3,'shift_rows_3')]:
 assert perms[name]==[4*((j//4+power*(j%4))%4)+j%4 for j in range(16)]
# Right shift at both vector widths yields the same independent low nibble.
for word in range(65536):
 assert (word>>4)&0x0f0f==(word&255)>>4|((word>>8)>>4)<<8
# Wasm signed byte comparison/add/reduction agrees with GF(256) xtime.
for x in range(256):
 signed=x if x<128 else x-256
 wasm=((x+x)&255)^((255 if signed<0 else 0)&0x1b)
 assert wasm==((x<<1)^((x>>7)*0x11b))
# Symbolic bit basis proves the forward MixColumns linear formula for all bytes.
def xt(x): return ((x<<1)&255)^(0x1b if x&128 else 0)
mix_checks=0
for bit in range(128):
 x=bytearray(16);x[bit//8]=1<<(bit%8)
 rot=bytes(x[i] for i in perms['rotate_1_0']);total=bytes(a^b for a,b in zip(x,rot))
 actual=bytes(rot[i]^total[perms['rotate_2_0'][i]]^xt(total[i]) for i in range(16))
 expected=bytearray(16)
 for c in range(4):
  b=x[4*c:4*c+4]
  for row in range(4): expected[4*c+row]=xt(b[row])^xt(b[(row+1)%4])^b[(row+1)%4]^b[(row+2)%4]^b[(row+3)%4]
 assert actual==expected;mix_checks+=1
# Recombine/invert every independent key byte/bit at all eleven round positions.
key_checks=0
for r in range(11):
 for basis in range(-1,128):
  raw=bytearray(16)
  if basis>=0:raw[basis//8]=1<<(basis%8)
  affine=0 if r==0 else 0x63
  key=bytes(x^affine for x in raw)
  power=0 if r==10 else (4-r%4)%4
  planes=[]
  for bit in range(8):
   planes.append(bytes(255*((key[4*((j//4+power*(j%4))%4)+j%4]>>bit)&1) for j in range(16)))
  decoded=bytearray(16)
  for bit in range(8):
   for j in range(16):decoded[j]^=planes[bit][j]&(1<<bit)
  layout=0 if r==10 else r%4
  if layout:decoded=bytes(decoded[i] for i in perms[{1:'shift_rows_1',2:'final_rows',3:'shift_rows_3'}[layout]])
  assert bytes(decoded)==key;key_checks+=1
# Fixed native mask scan produces exact Wasm selector semantics for any table.
# Basis table bits make the verification independent of this candidate's values.
scan_checks=0
for selector in range(256):
 for live_index in range(16):
  actual=0
  for index in range(16):
   difference=selector^index;mask=(((difference-1)&65535)>>8)&255
   actual^=(255 if index==live_index else 0)&mask
  assert actual==(255 if selector==live_index else 0);scan_checks+=1
out={'schema':'gc-aes-narrow-independent-local-algebra-v1','status':'PASS','masked_shift_two_byte_values':65536,'xtime_byte_values':256,'mix_columns_basis_bits':mix_checks,'round_key_decode_basis_witnesses':key_checks,'native_swizzle_linear_table_basis_witnesses':scan_checks,'parsed_fixed_permutations':perms,'scope':'Bounded algebra and source shuffles, no compilation or complete second AES model.'}
(R/'local-algebra-results.json').write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps({k:x for k,x in out.items() if k!='parsed_fixed_permutations'},indent=2))
