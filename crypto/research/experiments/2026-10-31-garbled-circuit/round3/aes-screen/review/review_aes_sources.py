#!/usr/bin/env python3
"""Independent source math/provenance audit, no Cargo or compiler execution."""
from pathlib import Path
import hashlib,json,re,random,itertools,sys
ROOT=Path('/srv/shared/code/newstack');OUT=Path(__file__).resolve().parent
SRC=ROOT/'crypto/algo/aes/src';AES=SRC/'simd128.rs';MASK=(1<<128)-1
paths=['crypto/algo/aes/Cargo.toml','crypto/algo/aes/src/lib.rs','crypto/algo/aes/src/simd128.rs','crypto/algo/aes/src/simd128/vector.rs','crypto/algo/aes/src/simd128/sbox.rs','crypto/algo/aes/src/simd128/zero_keys.rs','crypto/algo/aes/src/simd128/tests.rs','crypto/algo/aes/SIMD128-PROVENANCE.json','crypto/algo/garbled-circuit/Cargo.toml','crypto/algo/garbled-circuit/src/hash.rs','crypto/algo/garbled-circuit/src/circuit.rs','crypto/algo/garbled-circuit/src/lib.rs']
def fid(p):
 b=p.read_bytes();return {'path':str(p),'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
source_ids=[fid(ROOT/p) for p in paths]
proposal=Path('/dev/shm/gc-aes-simd-r3-20261031/proposal')
for p in paths[:8]:
 main=(ROOT/p).read_bytes();candidate=(proposal/p).read_bytes()
 if p=='crypto/algo/aes/src/lib.rs':
  gate=b'#![cfg_attr(all(target_arch = "wasm64", feature = "simd128"), feature(simd_wasm64))]\n'
  assert main.count(gate)==1 and main.replace(gate,b'')==candidate,p
 else:assert main==candidate,p
up=ROOT/'crypto/algo/aes/vendor/soft/fixslice32.rs';assert fid(up)['sha256']=='c69c0fa430cb62c4d88a13d5c3387202e1962b47978a6a7026bd34789f2d2577'
def body(s,name):
 m=re.search(r'\bfn '+name+r'(?:<[^\n]*>)?\(',s);assert m
 start=s.index('{',m.end())+1;end=start;depth=1
 while depth:
  if s[end]=='{':depth+=1
  elif s[end]=='}':depth-=1
  end+=1
 return s[start:end-1]
def statements(s):
 s=re.sub(r'//[^\n]*','',s)
 return [re.sub(r'\s+','',x)+';' for x in s.split(';') if x.strip() and not x.strip().startswith('debug_assert_eq!')]
old=body(up.read_text(),'sub_bytes');new=body((SRC/'simd128/sbox.rs').read_text(),'sub_bytes')
assert statements(old)==statements(new)
assert new.count('^')==81 and new.count('&')==32
for rel in ['vendor/LICENSE-MIT','vendor/LICENSE-APACHE']:assert (ROOT/'crypto/algo/aes'/rel).is_file()
# Parse Boolean program from exact source. The separately implemented field
# inversion/affine transform below does not use its gate equations.
prog=[]
for line in new.splitlines():
 line=line.strip()
 if line.startswith('let ') or re.match(r'state\[\d\] =',line):prog.append(' '+line.removeprefix('let ').removesuffix(';'))
ns={};exec('def bp(state):\n'+'\n'.join(prog),{'__builtins__':{}},ns);bp=ns['bp']
def mul(x,y):
 r=0
 for _ in range(8):
  r^=x if y&1 else 0;x=((x<<1)^(0x11b if x&128 else 0))&255;y>>=1
 return r
def sbox(x):
 inv=0 if x==0 else 1
 if x:
  # Fermat inversion, independently expressed as ordinary field products.
  for _ in range(254):inv=mul(inv,x)
 return inv ^ sum(0 for _ in []) ^ (((inv<<1)|(inv>>7))&255)^(((inv<<2)|(inv>>6))&255)^(((inv<<3)|(inv>>5))&255)^(((inv<<4)|(inv>>4))&255)^0x63
for x in range(256):
 state=[(x>>bit)&1 for bit in range(8)];bp(state)
 assert sum(bit<<i for i,bit in enumerate(state))==sbox(x)^0x63
# Recover the exact candidate permutations and match both representations.
vector=(SRC/'simd128/vector.rs').read_text();perms={}
for name in ['rotate_'+str(k)+'_'+str(r) for r in range(4) for k in (1,2)]+['final_rows']:
 b=body(vector,name);p=list(map(int,re.search(r'i8x16_shuffle::<([0-9, ]+)>',b)[1].split(',')))
 n=list(map(int,re.findall(r'b\[(\d+)\]',b)));assert p==n and sorted(p)==list(range(16));perms[name]=p
# In mapping notation, P_r = SR^-r, and rotate = P_r R^k P_r^-1.
def sr(p):return [4*((j//4+p*(j%4))%4)+j%4 for j in range(16)]
def rr(p):return [4*(j//4)+(j%4+p)%4 for j in range(16)]
def compose(p,q):return [q[p[j]] for j in range(16)]
for r in range(4):
 for k in (1,2):assert perms[f'rotate_{k}_{r}']==compose(compose(sr(-r),rr(k)),sr(r))
assert perms['final_rows']==sr(2)
# All differing shift behaviors are linear over GF(2). Basis completeness
# proves masked swapmove equivalence for every 128-bit pair, not just samples.
def laneshr(x,n):return sum(((x>>(16*i)&65535)>>n)<<(16*i) for i in range(8))
def lanesh(x,n):return sum((((x>>(16*i)&65535)<<n)&65535)<<(16*i) for i in range(8))
def swap(a,b,n,m,wasm):
 t=(a^(laneshr(b,n) if wasm else b>>n))&m
 return a^t,b^(lanesh(t,n) if wasm else (t<<n)&MASK)
basis=0
for n,byte in [(1,0x55),(2,0x33),(4,0x0f)]:
 m=int.from_bytes(bytes([byte])*16,'little')
 for source in (0,1):
  for bit in range(128):
   values=[0,0];values[source]=1<<bit
   assert swap(*values,n,m,True)==swap(*values,n,m,False);basis+=1
rng=random.Random(0xA351283)
for _ in range(1024):
 for n,byte in [(1,0x55),(2,0x33),(4,0x0f)]:
  m=int.from_bytes(bytes([byte])*16,'little');a=rng.getrandbits(128);b=rng.getrandbits(128)
  assert swap(a,b,n,m,True)==swap(a,b,n,m,False)
# Parse every static byte and independently expand/permute the all-zero key.
keys=[bytes(16)];rc=1
for round in range(10):
 old=keys[-1];t=[sbox(old[13]),sbox(old[14]),sbox(old[15]),sbox(old[12])];t[0]^=rc
 nxt=[old[i]^t[i] for i in range(4)]
 for i in range(4,16):nxt.append(old[i]^nxt[i-4])
 keys.append(bytes(nxt));rc=mul(rc,2)
static=(SRC/'simd128/zero_keys.rs').read_text();actual=bytes(int(x,16) for x in re.findall(r'0x([0-9a-f]{2})',static))
expected=bytearray()
for round,k in enumerate(keys):
 p=list(range(16)) if round==10 else sr(-round)
 for bit in range(8):expected.extend(255 if ((k[j]^(0x63 if round else 0))>>bit)&1 else 0 for j in p)
assert len(actual)==len(expected)==1408 and actual==expected
# Enumerate feature predicates; Cargo implication closes SIMD/AES32=>batched.
feature_cases=[]
for a32,simd,batched,instrument in itertools.product((False,True),repeat=4):
 if (a32 or simd) and not batched:continue
 selected=[name for name,pred in [('AES64',not a32 and not simd),('AES32',a32 and not simd),('SIMD',simd)] if pred]
 assert len(selected)==1
 feature_cases.append({'aes32':a32,'aes-simd':simd,'batched-aes':batched,'instrumentation':instrument,'backend':selected[0]})
hashs=(ROOT/'crypto/algo/garbled-circuit/src/hash.rs').read_text()
assert 'let doubled = Zeroizing::new(gf_double(labels[i]));' in hashs
assert 'pub struct ZeroKeyAes128;' in AES.read_text()
assert 'static PUBLIC_ZERO_KEYS:' in static and 'static mut' not in static
assert not re.search(r'\bunsafe\b',AES.read_text()+vector+(SRC/'simd128/sbox.rs').read_text())
assert source_ids==[fid(ROOT/p) for p in paths]
record={'schema':'gc-r3-independent-aes-source-review-v1','status':'PASS_SOURCE_AND_MODELS','source_files':source_ids,'aes_kernel_sources_match_proposal':True,'lib_wrapper_delta':'Only required wasm64 simd_wasm64 nightly feature gate is added to proposer lib.rs.','sbox_gate_statements_equal_upstream':True,'sbox_gate_expressions':{'xor':81,'and':32},'sbox_truth_inputs':256,'native_vs_wasm_swapmove_basis_cases':basis,'native_vs_wasm_random_shift_cases':3072,'fixed_permutations_checked':len(perms),'static_public_zero_schedule_bytes_checked':len(actual),'static_public_zero_schedule_sha256':hashlib.sha256(actual).hexdigest(),'cfg_cases':feature_cases,'backend_precedence':'aes-simd > aes32 > default AES64, including all Cargo features enabled. SIMD/AES32 imply batched-aes.','resolved_findings':[{'item':'SIMD GC hash doubled scratch lacked old Zeroizing guard','resolution':'Root restored guard in hash_batch before measured build002; current source hash pins fix.'}],'remaining_findings':[],'documentation_notes':['Vector source/proposal says zeroize DefaultIsZeroes uses an extra compiler fence; pinned zeroize1.9.1 blanket impl actually calls ptr::write_volatile without an additional fence. Wipe semantics are the pinned library contract; do not claim an extra fence.','Proposal mutual-exclusion language is superseded by intentional tested SIMD-first cfg precedence.'],'scope':'Read-only source/math/provenance review, not Rust execution, compiled erasure guarantee or IC instruction measurement.'}
(OUT/'aes-source-review.json').write_text(json.dumps(record,indent=2)+'\n')
print(json.dumps({k:v for k,v in record.items() if k not in ['source_files','cfg_cases']},indent=2))
