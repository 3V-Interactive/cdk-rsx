from pathlib import Path
import hashlib,json,datetime,re
R=Path(__file__).resolve().parent;B=R/'baseline';P=R/'proposal';A=Path('crypto/algo/aes');sha=lambda b:hashlib.sha256(b).hexdigest()
receipt=json.loads((R/'source-receipt.json').read_text());assert sha((R/'narrow-four.patch').read_bytes())==receipt['patch_sha256']=='13f657124103d37d4ecf7d2a303731f97ee810a72d08a575a6ced2ba5f7b8bb5'
# Exact normalization proves there are no other executable arithmetic changes.
old=(B/A/'src/simd128.rs').read_text();new=(P/A/'src/simd128.rs').read_text()
assert new.count('if N <= 4 {')==2
assert new.replace('if N <= 4 {','if N <= 2 {').replace('Optional `simd128-vpaes` selects vector-permutation AES for one/two/four blocks.','Optional `simd128-vpaes` selects vector-permutation AES for one/two blocks.').replace('a fixed public masked scan. Eight blocks retain the Boolean kernel.','a fixed public masked scan. Four/eight blocks retain the Boolean kernel.')==old
oldn=(B/A/'src/simd128/narrow.rs').read_text();newn=(P/A/'src/simd128/narrow.rs').read_text()
assert newn.replace('//! One/two/four-block byte-vector AES. Eight blocks keep the bitslice kernel.','//! One/two-block byte-vector AES. Four/eight blocks keep the bitslice kernel.').replace('// Only the fixed public block/two/four methods instantiate this helper. State and','// Only the fixed public block/two methods instantiate this helper. State and')==oldn
for rel in ['src/simd128/vector.rs','src/simd128/narrow_tables.rs','src/simd128/zero_keys.rs','src/simd128/sbox.rs','src/simd128/tests.rs','src/lib.rs']:
 assert (P/A/rel).read_bytes()==(B/A/rel).read_bytes()
probe=Path('crypto/bench/garbled-circuit/canister/src/aes32.rs');before=(B/probe).read_text();after=(P/probe).read_text();start=after.index('            for quartet in input.chunks_exact(4) {');end=after.index('            for i in 0..8 {',start)
assert after[:start]+after[end:]==before
assert 'simd.encrypt_four(quartet, &mut output);' in after and 'simd.encrypt_four_in_place(&mut in_place);' in after
meta=json.loads((P/A/'SIMD128-PROVENANCE.json').read_text())
for rel,x in meta['source_files'].items():
 data=(P/A/rel).read_bytes();assert sha(data)==x['sha256'] and len(data)==x['bytes']
model=json.loads((R/'research/hybrid-model-results.json').read_text());assert model['status']=='PASS' and model['narrow_AES_real_blocks']==14174
assert json.loads((R/'research/four-proof.json').read_text())['status']=='PASS'
files=[]
for rel in receipt['changed_files']:
 p=P/rel;data=p.read_bytes();files.append({'path':rel,'sha256':sha(data),'bytes':len(data),'baseline_sha256':sha((B/rel).read_bytes())})
result={'schema':'gc-aes-four-independent-source-review-v1','status':'PASS_SOURCE_AND_MODEL_PENDING_TARGET','reviewed_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'patch_sha256':receipt['patch_sha256'],'source_files':files,'model_calls':model['narrow_AES_calls'],'model_real_narrow_blocks':model['narrow_AES_real_blocks'],'only_executable_algorithm_delta':'Two public-width compile-time guards<=2 become<=4; no S-box,round,keydecode,table,feature or ownership-lifetime change.','secret_owner_scratch_bytes_for_four':80,'generic_target_probe_expected_checked_block_results':1792,'generic_target_probe_distinct_key_input_pairs':256,'ct_assumption':'Same explicit optional hardware SIMD register-swizzle supported-engine assumption as narrow1/2; source chain and primary source hashes preserved in prior review. No universal host CT or exact JIT-proof claim.','functional_findings':[],'scope':'Only scratch snapshots/model/oracle; actual build/native/Wasm/PocketIC remain root-owned.'}
(R/'source-review.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'status':result['status'],'patch_sha256':receipt['patch_sha256'],'model_calls':result['model_calls'],'model_real_blocks':14174},indent=2))
