#!/usr/bin/env python3
"""Read candidate Rust S-box expressions/tables/shuffles; compare with FIPS/OpenSSL.
No Rust/Cargo/Wasm compilation or candidate binary execution occurs here.
"""
from pathlib import Path
from types import SimpleNamespace
import hashlib,importlib.util,json,re,random,subprocess
BASE=Path(__file__).resolve().parent
P=BASE/'proposal/crypto/algo/aes';B=BASE/'baseline/crypto/algo/aes'
# Existing independent GF(256) and FIPS/OpenSSL oracle, with current source paths.
spec=importlib.util.spec_from_file_location('m',BASE/'check_model.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)


def body(src,name):
    start=src.index('fn '+name);start=src.index('{',start)
    depth=1;end=start+1
    while depth:
        depth+=(src[end]=='{')-(src[end]=='}');end+=1
    return src[start+1:end-1]

core=(P/'src/simd128.rs').read_text();oldcore=(B/'src/simd128.rs').read_text()
for name in ['encrypt_state','encrypt_round','mix_columns','sub_word','orthogonalize','swapmove','output_from_state']:
    assert body(core,name)==body(oldcore,name),name
assert core[core.index('impl Aes128 {'):core.index('macro_rules!')]==oldcore[oldcore.index('impl Aes128 {'):oldcore.index('macro_rules!')]
assert core[core.index('impl Drop for Aes128'):core.index('#[inline(always)]\nfn output_from_state')]==oldcore[oldcore.index('impl Drop for Aes128'):oldcore.index('#[inline(always)]\nfn output_from_state')]
for rel in ['src/simd128/sbox.rs','src/simd128/zero_keys.rs','src/simd128/tests.rs']:
    assert (P/rel).read_bytes()==(B/rel).read_bytes()

source=(P/'src/simd128/narrow_tables.rs').read_text()
def read_table(name):
    start=source.index(name+':');start=source.index('=',start);end=source.index(';',start)
    text='\n'.join(x.split('//',1)[0] for x in source[start:end].splitlines())
    return bytes(int(x,16) for x in re.findall(r'0x([0-9a-fA-F]{2})',text))
constants={name:read_table(name) for name in ['INV_LO','INV_HI','IPT_LO','IPT_HI','SBO_LO','SBO_HI','ZERO_KEYS']}
assert all(len(raw)==16 for name,raw in constants.items() if name!='ZERO_KEYS')
assert len(constants['ZERO_KEYS'])==176
upstream=(BASE/'research/vpaes-x86_64.pl').read_text()
for name in ['INV','IPT','SBO']:
    start=upstream.index('.Lk_'+name.lower()+':');end=upstream.index('\n\n',start)
    raw=b''.join(int(x,16).to_bytes(8,'little') for x in re.findall(r'0x([0-9A-Fa-f]{16})',upstream[start:end]))
    assert raw==constants[name+'_LO']+constants[name+'_HI']
assert constants['ZERO_KEYS']==b''.join(bytes(x ^ (0 if r==0 else 0x63) for x in key) for r,key in enumerate(m.expand(bytes(16))))
vector=(P/'src/simd128/vector.rs').read_text()
permutations={}
for name in ['shift_rows_1','shift_rows_3','final_rows','rotate_1_0','rotate_2_0']:
    text=body(vector,name)
    actual=[int(x) for x in re.search(r'i8x16_shuffle::<([0-9, ]+)>',text).group(1).split(',')]
    native=[int(x) for x in re.findall(r'b\[(\d+)\]',text)]
    assert actual==native
    permutations[name]=actual

indices=set();counts={}
class V:
    def __init__(self,raw,label=None):self.raw=bytes(raw);self.label=label;assert len(self.raw)==16
    def __xor__(self,other):return V(bytes(x^y for x,y in zip(self.raw,other.raw)))
    def __and__(self,other):return V(bytes(x&y for x,y in zip(self.raw,other.raw)))
    def __rshift__(self,n):return V(b''.join((int.from_bytes(self.raw[i:i+2],'little')>>n).to_bytes(2,'little') for i in range(0,16,2)))
    def swizzle(self,selectors):
        indices.update(selectors.raw)
        return V(bytes(self.raw[i] if i<16 else 0 for i in selectors.raw))
    def xtime(self):return V(bytes(m.mul(x,2) for x in self.raw))
    def shift_rows_1(self):return V(bytes(self.raw[i] for i in permutations['shift_rows_1']))
    def shift_rows_3(self):return V(bytes(self.raw[i] for i in permutations['shift_rows_3']))
    def final_rows(self):return V(bytes(self.raw[i] for i in permutations['final_rows']))
    def rotate_1_0(self):return V(bytes(self.raw[i] for i in permutations['rotate_1_0']))
    def rotate_2_0(self):return V(bytes(self.raw[i] for i in permutations['rotate_2_0']))

tables=SimpleNamespace(mask=V([15]*16),inv=V(constants['INV_LO']),inva=V(constants['INV_HI']),input_low=V(constants['IPT_LO']),input_high=V(constants['IPT_HI']),output_u=V(constants['SBO_LO']),output_t=V(constants['SBO_HI']))
# Lift the candidate's exact expression list, rather than writing another S-box.
narrow=(P/'src/simd128/narrow.rs').read_text();sbox=body(narrow,'sub_bytes')
lines=[x.strip() for x in sbox.strip().splitlines() if x.strip() and not x.strip().startswith('//')]
assert all(x.startswith('let ') for x in lines[:-1])
code='def actual_sbox(value,t):\n'+'\n'.join('    '+x.removeprefix('let ').removesuffix(';') for x in lines[:-1])+'\n    return '+lines[-1]+'\n'
namespace={};exec(code,{},namespace);actual_sbox=namespace['actual_sbox']
for base in range(0,256,16):
    block=bytes(range(base,base+16))
    assert (actual_sbox(V(block),tables)^V([0x63]*16)).raw==bytes(m.sbox_math(x) for x in block)
assert indices <= set(range(16))|set(range(128,144))
# Explicitly verify the native fixed-scan swizzle for every possible selector.
for selector in range(256):
    for table in [constants['INV_LO'],constants['INV_HI'],constants['IPT_LO'],constants['SBO_LO'],bytes(range(16))]:
        value=0
        for index in range(16):
            difference=selector^index
            mask=(((difference-1)&65535)>>8)&255
            value ^= table[index]&mask
        assert value==(table[selector] if selector<16 else 0)

# Check the exact generic key-decoding equations at every row/bit position.
def narrow_keys(key,public=False):
    if public:
        assert key==bytes(16)
        return [V(constants['ZERO_KEYS'][r*16:r*16+16]) for r in range(11)]
    wide=m.encode_keys(m.expand(key));decoded=[]
    for r,row in enumerate(wide):
        value=V(bytes(16))
        for bit in range(8):value=value ^ (V(row[bit].to_bytes(16,'little'))&V([1<<bit]*16))
        layout=0 if r==10 else r%4
        if layout==1:value=value.shift_rows_1()
        elif layout==2:value=value.final_rows()
        elif layout==3:value=value.shift_rows_3()
        decoded.append(value)
    expected=[bytes(x ^ (0 if r==0 else 0x63) for x in row) for r,row in enumerate(m.expand(key))]
    assert [x.raw for x in decoded]==expected
    return decoded

original=m.candidate
narrow_calls=0;narrow_blocks=0

def narrow_candidate(key,blocks,public=False):
    global narrow_calls,narrow_blocks
    assert len(blocks) in (1,2,4)
    narrow_calls+=1;narrow_blocks+=len(blocks)
    keys=narrow_keys(key,public)
    state=[V(x)^keys[0] for x in blocks]
    for r in range(1,10):
        for lane,value in enumerate(state):
            substituted=actual_sbox(value,tables).shift_rows_1()
            rotated=substituted.rotate_1_0();total=substituted^rotated
            state[lane]=rotated ^ total.rotate_2_0() ^ total.xtime() ^ keys[r]
    return [(actual_sbox(x,tables).shift_rows_1()^keys[10]).raw for x in state]

def hybrid(key,blocks,round_keys=None):
    return narrow_candidate(key,blocks,public=key==bytes(16)) if len(blocks)<=4 else original(key,blocks,round_keys)
m.candidate=hybrid
m.main()
# Focused narrow-key corpus: each byte reaches an independent full AES oracle.
rng=random.Random(0x20261031414553)
for case in range(256):
    key=rng.randbytes(16);blocks=[rng.randbytes(16) for _ in range(8)]
    reference=m.openssl(key,blocks)
    for i in range(8):assert narrow_candidate(key,[blocks[i]])==[reference[i]]
    for i in range(0,8,2):
        assert narrow_candidate(key,blocks[i:i+2])==reference[i:i+2]
        assert narrow_candidate(key,blocks[i:i+2][::-1])==reference[i:i+2][::-1]
    for i in (0,4):
        assert narrow_candidate(key,blocks[i:i+4])==reference[i:i+4]
        assert narrow_candidate(key,blocks[i:i+4][::-1])==reference[i:i+4][::-1]
# Every key bit / plaintext bit and the FIPS four-block example.
for bit in range(128):
    key=(1<<bit).to_bytes(16,'little');blocks=[(1<<bit).to_bytes(16,'little'),((1<<128)-1-(1<<bit)).to_bytes(16,'little')]
    assert narrow_candidate(key,blocks)==m.openssl(key,blocks)
key=bytes.fromhex('2b7e151628aed2a6abf7158809cf4f3c')
pts=[bytes.fromhex(x) for x in ['6bc1bee22e409f96e93d7e117393172a','ae2d8a571e03ac9c9eb76fac45af8e51','30c81c46a35ce411e5fbc1191a0a52ef','f69f2445df4f9b17ad2b417be66c3710']]
cts=[bytes.fromhex(x) for x in ['3ad77bb40d7a3660a89ecaf32466ef97','f5d3d58503b9699de785895a96fdbaaf','43b1cd7f598ece23881b00e3ed030688','7b0c785e27e8ad3f8223207104725dd4']]
for i in (0,2):assert narrow_candidate(key,pts[i:i+2])==cts[i:i+2]
result={
 'scope':'Rust-expression/source model plus native OpenSSL oracle; Rust/Wasm execution and measured costs remain root-owned.',
 'status':'PASS','sbox_inputs':256,'native_swizzle_selectors':256,'narrow_AES_calls':narrow_calls,'narrow_AES_real_blocks':narrow_blocks,
 'vpaes_table_bytes':96,'compact_zero_key_bytes':176,'total_explicit_new_constant_bytes':272,
 'source_Sbox_primitives':{'swizzle':9,'xor':7,'and':4,'right_shift':2},
 'source_primitive_screen':'Local IC source charges swizzle=1, XOR/AND=1 and i16 shift=2: these expressions subtotal 24 versus 113 Boolean expressions in the eight-plane S-box. This is source evidence, not the measured PocketIC binary tariff or a full cost: operands, loads, loops, decoding, wiping, code/layout and pages are excluded.',
 'sbox_indices':'Only 0..15 or 128..143, so Wasm swizzle and pinned SSSE3 pshufb semantics agree.',
 'eight_block_equation_body_unchanged':True,'generic_key_expansion_owner_Drop_unchanged':True,
 'feature':'simd128-vpaes (GC/bench aes-narrow)',
 'constant_time_scope':'Optional Wasm path requires hardware SIMD register-swizzle lowering. Wasmtime may use a secret-indexed software builtin on x86 without SSSE3. Native path uses a fixed masked public scan. No universal runtime guarantee or runtime detection.',
 'feature':'simd128-vpaes (GC/bench aes-narrow)',
 'constant_time_scope':'Optional Wasm path requires hardware SIMD register-swizzle lowering. Wasmtime may use a secret-indexed software builtin on x86 without SSSE3. Native path uses a fixed masked public scan. No universal runtime guarantee or runtime detection.',
 'extra_secret_schedule_bytes':0,'narrow_secret_scratch_bytes':{'one':32,'two':48,'four':80},'prepared_wasm_size_delta':'Unmeasured; source-only agent cannot build.',
 'source_sha256':{str(p.relative_to(BASE)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted((BASE/'proposal').rglob('*')) if p.is_file()}
}
(BASE/'research/hybrid-model-results.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result,indent=2))
