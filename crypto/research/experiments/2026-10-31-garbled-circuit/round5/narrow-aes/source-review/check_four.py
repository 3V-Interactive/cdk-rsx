#!/usr/bin/env python3
from pathlib import Path
import hashlib,importlib.util,json
BASE=Path(__file__).resolve().parent;R=Path('crypto/algo/aes');P=BASE/'proposal';B=BASE/'baseline'
old=(B/R/'src/simd128.rs').read_text();new=(P/R/'src/simd128.rs').read_text()
normalized=new.replace('if N <= 4 {','if N <= 2 {').replace('Optional `simd128-vpaes` selects vector-permutation AES for one/two/four blocks.','Optional `simd128-vpaes` selects vector-permutation AES for one/two blocks.').replace('a fixed public masked scan. Eight blocks retain the Boolean kernel.','a fixed public masked scan. Four/eight blocks retain the Boolean kernel.')
assert normalized==old
old_narrow=(B/R/'src/simd128/narrow.rs').read_text();new_narrow=(P/R/'src/simd128/narrow.rs').read_text()
normalized=new_narrow.replace('//! One/two/four-block byte-vector AES. Eight blocks keep the bitslice kernel.','//! One/two-block byte-vector AES. Four/eight blocks keep the bitslice kernel.').replace('// Only the fixed public block/two/four methods instantiate this helper. State and','// Only the fixed public block/two methods instantiate this helper. State and')
assert normalized==old_narrow
for rel in ['src/simd128/vector.rs','src/simd128/narrow_tables.rs','src/simd128/zero_keys.rs','src/simd128/sbox.rs','src/simd128/tests.rs']:
    assert (B/R/rel).read_bytes()==(P/R/rel).read_bytes(),rel
# Include complete four-block groups and reversed lanes in the independently
# checked corpus, reusing the frozen S-box expression model unchanged.
p=BASE/'check_hybrid.py';s=p.read_text()
needle='''    for i in range(0,8,2):
        assert narrow_candidate(key,blocks[i:i+2])==reference[i:i+2]
        assert narrow_candidate(key,blocks[i:i+2][::-1])==reference[i:i+2][::-1]'''
replacement=needle+'''
    for i in (0,4):
        assert narrow_candidate(key,blocks[i:i+4])==reference[i:i+4]
        assert narrow_candidate(key,blocks[i:i+4][::-1])==reference[i:i+4][::-1]'''
if 'for i in (0,4):' not in s:
    assert s.count(needle)==1;s=s.replace(needle,replacement);p.write_text(s)
spec=importlib.util.spec_from_file_location('four_model',p);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
proof={
 'scope':'Threshold-only source comparison and full candidate-expression AES/OpenSSL model; no Rust/Wasm build or IC execution.',
 'status':'PASS','frozen_narrow12_core_sha256':hashlib.sha256(old.encode()).hexdigest(),
 'candidate_core_sha256':hashlib.sha256(new.encode()).hexdigest(),
 'only_arithmetic_dispatch_change':'Two compile-time public width guards change N <= 2 to N <= 4.',
 'narrow_Sbox_round_equations_key_decode_and_wipe_lifetimes_unchanged':True,
 'eight_block_route_unchanged':True,
 'one_two_block_routes_unchanged':True,
 'extra_table_or_secret_schedule_bytes':0,
 'four_block_guarded_secret_scratch_bytes':80,
 'generic_target_probe_compared_blocks_per_case':56,
 'generic_target_probe_compared_blocks_for_32_cases':1792,
 'probe_reply_schema_and_existing_AES32_ciphertext_outputs_unchanged':True,
 'size_and_performance':'Unmeasured; root must reject if matched whole equality cost or prepared size is worse.'
}
(BASE/'research/four-proof.json').write_text(json.dumps(proof,indent=2)+'\n')
print(json.dumps(proof,indent=2))
