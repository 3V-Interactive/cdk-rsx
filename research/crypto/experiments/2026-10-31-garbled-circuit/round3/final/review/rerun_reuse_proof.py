import sys
sys.dont_write_bytecode=True
#!/usr/bin/env python3
"""No compilation: unchanged-equation proof plus independent AES/OpenSSL model.

Assertions compare the real baseline/candidate source bodies. The model then
runs the candidate circuit with reused scratch whose every slot is initialized
to poison, and rejects any read before a write in that round.
"""
from pathlib import Path
import hashlib,importlib.util,json
BASE=Path('/dev/shm/gc-aes-simd-r3-20261031/scratch-reuse')
REL=Path('crypto/algo/aes/src/simd128.rs')
a=(BASE/'baseline'/REL).read_text()
b=(BASE/'proposal'/REL).read_text()

def body(src,name):
    start=src.index('fn '+name)
    start=src.index('{',start)
    depth=1;end=start+1
    while depth:
        depth += (src[end]=='{')-(src[end]=='}')
        end+=1
    return src[start+1:end-1]

oldmix=body(a,'mix_columns')
newmix=body(b,'mix_columns')
removed='\n    let mut rotated = Zeroizing::new(State::default());\n    let mut sum = Zeroizing::new(State::default());'
assert oldmix.replace(removed,'',1)==newmix
oldround=body(a,'encrypt_round')
newround=body(b,'encrypt_round').replace('mix_columns::<ROUND>(state, rotated, sum);','mix_columns::<ROUND>(state);')
assert oldround==newround
oldstate=body(a,'encrypt_state')
newstate=body(b,'encrypt_state')
added='''
    // Every round overwrites all scratch slots before reading them. Keep the
    // owners within this call and wipe once when the complete kernel returns.
    let mut rotated = Zeroizing::new(State::default());
    let mut sum = Zeroizing::new(State::default());'''
assert added in newstate
newstate=newstate.replace(added,'',1).replace('&mut state, &mut rotated, &mut sum, keys,','&mut state, keys,')
assert oldstate==newstate
assert a[a.index('impl Aes128 {'):a.index('macro_rules!')]==b[b.index('impl Aes128 {'):b.index('macro_rules!')]
for name in ['sub_word','orthogonalize','swapmove','output_from_state']:
    assert body(a,name)==body(b,name),name
for rel in ['src/simd128/sbox.rs','src/simd128/zero_keys.rs','src/simd128/tests.rs']:
    assert (BASE/'baseline/crypto/algo/aes'/rel).read_bytes()==(BASE/'proposal/crypto/algo/aes'/rel).read_bytes(),rel
oldvector=(BASE/'baseline/crypto/algo/aes/src/simd128/vector.rs').read_text()
newvector=(BASE/'proposal/crypto/algo/aes/src/simd128/vector.rs').read_text()
assert oldvector.replace('// implementation uses a volatile whole-value write plus compiler fence.','// implementation overwrites it with a volatile whole-value zero write.')==newvector

spec=importlib.util.spec_from_file_location('reuse_model',Path('/dev/shm/gc-ot-ic-r3-20261031/final-source-review/rerun_aes_model.py'))
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)

class Scratch:
    def __init__(self,poison):
        self.values=[poison]*8
        self.written=[False]*8
    def next_round(self):self.written=[False]*8
    def __setitem__(self,index,value):
        self.values[index]=value;self.written[index]=True
    def __getitem__(self,index):
        assert self.written[index],('read before write',index)
        return self.values[index]

calls=rounds=0

def reused_mix(q,r,rotated,total):
    global rounds
    rounds+=1
    rotated.next_round();total.next_round()
    for bit in range(8):
        rotated[bit]=m.perm(q[bit],m.PERMS[f'rotate_1_{r}'])
        total[bit]=q[bit]^rotated[bit]
    assert all(rotated.written) and all(total.written)
    out=q[:]
    for bit in range(8):
        twice=m.perm(total[bit],m.PERMS[f'rotate_2_{r}'])
        xt=[total[7],total[0]^total[7],total[1],total[2]^total[7],total[3]^total[7],total[4],total[5],total[6]][bit]
        out[bit]=rotated[bit]^twice^xt
    assert out==original_mix(q,r)
    return out

original_candidate=m.candidate
original_mix=m.mc

def candidate(key,blocks,round_keys=None):
    global calls
    calls+=1
    rotated=Scratch(0xa5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5)
    total=Scratch(0x5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a)
    m.mc=lambda q,r:reused_mix(q,r,rotated,total)
    try:return original_candidate(key,blocks,round_keys)
    finally:m.mc=original_mix
m.candidate=candidate
m.main()
proof={
 'scope':'Source body equivalence and poisoned reused-scratch source model. No Rust/Wasm execution or IC measurement.',
 'status':'PASS',
 'mix_columns_equations_identical':True,
 'encrypt_state_control_and_calls_identical_except_scratch_borrows':True,
 'secret_key_expansion_byte_identical':True,
 'sbox_static_zero_keys_and_tests_byte_identical':True,
 'vector_code_identical_except_comment_correction':True,
 'poisoned_per_call_scratch_owners':calls*2,
 'checked_rounds_without_read_before_write':rounds,
 'normal_return_and_unwind_ownership':'Both scratch values remain Zeroizing<State> guards local to encrypt_state, with only disjoint mutable borrows escaping to synchronous helpers. They Drop before the function returns or unwinds.',
 'zeroize_1_9_1_correction':'DefaultIsZeroes blanket Zeroize calls volatile_write; helper directly calls ptr::write_volatile, without an additional explicit compiler fence.',
 'candidate_core_sha256':hashlib.sha256(b.encode()).hexdigest(),
}
(Path('/dev/shm/gc-ot-ic-r3-20261031/final-source-review/aes-reuse-proof-rerun.json')).write_text(json.dumps(proof,indent=2)+'\n')
print(json.dumps(proof,indent=2))
