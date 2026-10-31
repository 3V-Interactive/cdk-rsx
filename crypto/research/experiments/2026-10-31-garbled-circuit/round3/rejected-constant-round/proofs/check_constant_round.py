#!/usr/bin/env python3
"""Source-equivalence and native OpenSSL oracle, without compiling Rust/Wasm."""
from pathlib import Path
import hashlib,importlib.util,json,re
BASE=Path(__file__).resolve().parent
REL=Path('crypto/algo/aes/src/simd128.rs')
a=(BASE/'baseline'/REL).read_text();b=(BASE/'proposal'/REL).read_text()

def body(src,name):
    start=src.index('fn '+name);start=src.index('{',start)
    depth=1;end=start+1
    while depth:
        depth+=(src[end]=='{')-(src[end]=='}');end+=1
    return src[start+1:end-1]

secret=body(b[b.index('impl KeySource for Aes128'):],'add_to')
public=body(b[b.index('impl KeySource for ZeroKeyAes128'):],'add_to')
general_slots=[tuple(map(int,t)) for t in re.findall(r'state\[(\d+)\] = state\[(\d+)\] \^ self.round_keys\[ROUND\]\[(\d+)\];',secret)]
public_slots=[tuple(map(int,t)) for t in re.findall(r'state\[(\d+)\] = state\[(\d+)\] \^ V::load\(&PUBLIC_ZERO_KEYS\[ROUND\]\[(\d+)\]\);',public)]
assert general_slots==public_slots==[(i,i,i) for i in range(8)]
# Reject any extra computation outside the explicit eight plane updates.
assert len(secret.strip().splitlines())==8 and len(public.strip().splitlines())==8
assert 'round: usize' not in b[b.index('trait KeySource'):b.index('impl Aes128 {')]

oldstate=body(a,'encrypt_state');newstate=body(b,'encrypt_state')
sequence=[tuple(map(int,x)) for x in re.findall(r'encrypt_round::<(\d+), (\d+)>\(&mut state, &mut rotated, &mut sum, keys\);',newstate)]
expected=[];round=1
while True:
    expected.append((1,round));round+=1
    if round==10:break
    expected.extend([(2,round),(3,round+1),(0,round+2)]);round+=3
assert sequence==expected==[(r%4,r) for r in range(1,10)]
assert re.findall(r'keys.add_to::<(\d+)>\(&mut state\);',newstate)==['0','10']
assert 'let mut round' not in newstate and 'loop {' not in newstate
oldloop=oldstate[oldstate.index('    let mut round = 1;'):oldstate.index('    // The state after round 9')]
newloop=newstate[newstate.index('    // Round and plane indices'):newstate.index('    // The state after round 9')]
normalized=newstate.replace(newloop,oldloop).replace('keys.add_to::<0>(&mut state);','keys.add_to(&mut state, 0);').replace('keys.add_to::<10>(&mut state);','keys.add_to(&mut state, 10);')
assert normalized==oldstate
normalized=body(b,'encrypt_round').replace('mix_columns::<LAYOUT>','mix_columns::<ROUND>').replace('keys.add_to::<ROUND>(state);','keys.add_to(state, round);')
assert normalized==body(a,'encrypt_round')
assert a[a.index('impl Aes128 {'):a.index('macro_rules!')]==b[b.index('impl Aes128 {'):b.index('macro_rules!')]
assert a[a.index('impl Drop for Aes128'):a.index('#[inline(always)]\nfn output_from_state')]==b[b.index('impl Drop for Aes128'):b.index('#[inline(always)]\nfn output_from_state')]
for name in ['mix_columns','sub_word','orthogonalize','swapmove','output_from_state']:
    assert body(a,name)==body(b,name),name
for rel in ['src/simd128/vector.rs','src/simd128/sbox.rs','src/simd128/zero_keys.rs','src/simd128/tests.rs']:
    assert (BASE/'baseline/crypto/algo/aes'/rel).read_bytes()==(BASE/'proposal/crypto/algo/aes'/rel).read_bytes(),rel

spec=importlib.util.spec_from_file_location('constant_round_model',BASE/'check_model.py')
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
source=(BASE/'proposal/crypto/algo/aes/src/simd128/zero_keys.rs').read_text()
# Strip comments before reading the actual Rust byte literal array.
source='\n'.join(line.split('//',1)[0] for line in source.splitlines())
zero_bytes=bytes(int(x,16) for x in re.findall(r'0x([0-9a-fA-F]{2})',source))
assert len(zero_bytes)==1408
independent=m.encode_keys(m.expand(bytes(16)))
expected_bytes=b''.join(plane.to_bytes(16,'little') for round in independent for plane in round)
assert zero_bytes==expected_bytes
zero_keys=[[int.from_bytes(zero_bytes[r*128+p*16:r*128+(p+1)*16],'little') for p in range(8)] for r in range(11)]

def apply_key(q,key):
    # The exact explicit source mappings parsed from both trait impls.
    for out,left,plane in public_slots:q[out]=q[left]^key[plane]

def candidate(key,blocks,round_keys=None):
    keys=round_keys if round_keys is not None else zero_keys if key==bytes(16) else m.encode_keys(m.expand(key))
    q=m.pack(blocks);apply_key(q,keys[0])
    for layout,round in sequence:
        m.BP(q);q=m.mc(q,layout);apply_key(q,keys[round])
    q=[m.perm(x,m.PERMS['final_rows']) for x in q]
    m.BP(q);apply_key(q,keys[10])
    return m.unpack(q)[:len(blocks)]
m.candidate=candidate
m.main()
proof={
 'scope':'Source model plus native OpenSSL oracle; Rust/Wasm candidate and IC costs remain root-owned.',
 'status':'PASS',
 'explicit_generic_and_zero_key_plane_mappings':general_slots,
 'round_layout_and_key_sequence':sequence,
 'initial_final_key_rounds':[0,10],
 'public_zero_key_bytes':len(zero_bytes),
 'public_zero_key_bytes_unchanged':True,
 'public_zero_key_bytes_match_independent_FIPS_expansion':True,
 'public_zero_key_bytes_sha256':hashlib.sha256(zero_bytes).hexdigest(),
 'zero_key_source_file_unchanged':True,
 'secret_key_expansion_and_Drop_unchanged':True,
 'mix_columns_sbox_vector_transpose_output_unchanged':True,
 'scratch_owner_lifetime_unchanged':True,
 'runtime_round_dispatch_added':False,
 'constant_folding_and_IC_page_fee_result':'Unmeasured. Inspect root-prepared Wasm and measured full-call receipts.',
 'candidate_core_sha256':hashlib.sha256(b.encode()).hexdigest(),
}
(BASE/'research/constant-round-proof.json').write_text(json.dumps(proof,indent=2)+'\n')
print(json.dumps(proof,indent=2))
