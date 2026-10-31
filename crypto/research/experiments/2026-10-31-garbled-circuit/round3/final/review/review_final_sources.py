#!/usr/bin/env python3
"""Independent source and finite range/geometry review; no Rust build."""
from pathlib import Path
import hashlib,json,re,random,itertools
ROOT=Path('/srv/shared/code/newstack');OUT=Path(__file__).resolve().parent
files=['crypto/algo/prg/src/lib.rs','crypto/algo/prg/src/wasm_simd.rs','crypto/algo/prg/src/tests.rs','crypto/algo/aes/src/simd128.rs','crypto/algo/aes/src/simd128/vector.rs','crypto/algo/aes/SIMD128-PROVENANCE.json','crypto/algo/garbled-circuit/Cargo.toml','crypto/algo/garbled-circuit/src/hash.rs','crypto/algo/garbled-circuit/src/circuit.rs','crypto/algo/garbled-circuit/src/lib.rs','crypto/bench/garbled-circuit/canister/Cargo.toml','crypto/bench/garbled-circuit/canister/src/aes32.rs','crypto/bench/garbled-circuit/canister/src/secret_batch.rs','crypto/bench/garbled-circuit/canister/src/api.rs','crypto/bench/garbled-circuit/canister/src/lib.rs','crypto/bench/garbled-circuit/canister/src/fixture.rs','crypto/bench/garbled-circuit/canister/src/bin/reference.rs','crypto/bench/garbled-circuit/matrix.mjs','crypto/bench/garbled-circuit/run.mjs']
def fid(p):
 b=p.read_bytes();return {'path':str(p),'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
ids=[fid(ROOT/p) for p in files]
for p in files[:3]:assert (ROOT/p).read_bytes()==(Path('/dev/shm/gc-prg-batch-r3-20261031/candidate')/p).read_bytes(),p
for p in files[3:6]:assert (ROOT/p).read_bytes()==(Path('/dev/shm/gc-aes-simd-r3-20261031/scratch-reuse/proposal')/p).read_bytes(),p
old=Path('/dev/shm/gc-prg-r3-20261031/direct-writer/crypto/algo/prg/src/wasm_simd.rs').read_bytes()
new=(ROOT/files[1]).read_bytes();assert new.startswith(old)
U=(1<<64)-1;rng=random.Random(0x883251)
firsts=list(range(17))+list(range((1<<32)-5,(1<<32)+6))+list(range(U-32,U+1))+[1<<63]+[rng.randrange(U+1) for _ in range(1000)]
counts=list(range(130))+[1000,U-1,U]
range_cases=groups=active_lanes=invalid=0
for first in firsts:
 for count in counts:
  ok=count==0 or first+count-1<=U
  code_ok=count==0 or count-1<=U-first
  assert ok==code_ok;range_cases+=1
  if not ok:invalid+=1;continue
  if count==0:continue
  # A group at g has 4g<=N-1. Check every group for small cases;
  # first/final groups plus exact inequalities cover unallocatable lengths.
  gs=range((count+3)//4) if count<=1000 else sorted({0,(count-1)//4})
  for g in gs:
   assert 4*g<=count-1 and 4*g<=U and first+4*g<=U
   m=min(4,count-4*g);assert 1<=m<=4
   q0=first+4*g;last=m-1
   q=[q0,q0+min(1,last),q0+min(2,last),q0+last]
   assert q[:m]==list(range(q0,q0+m)) and all(x<=U for x in q)
   assert q[m:]==[q[-1]]*(4-m)
   for x in q:
    # Exact nonce state words, including carry across the 32-bit low word.
    nonce=x.to_bytes(8,'little')+bytes([255,0,0,0])
    assert int.from_bytes(nonce[:4],'little')==x&0xffffffff
    assert int.from_bytes(nonce[4:8],'little')==x>>32
    assert int.from_bytes(nonce[8:12],'little')==255
   groups+=1;active_lanes+=m
for m in range(1,5):
 for lane in range(m):
  for row in range(2):assert row*16+16<=32
p=(ROOT/'crypto/algo/prg/src/lib.rs').read_text()
assert p.index('checked_query_range(first_query, count)?;')<p.index('wasm_simd::fill_secrets::<R8>')
assert 'first_query.checked_add(count - 1).ok_or(Error::Exhausted)?;' in p
simd=(ROOT/files[1]).read_text();kernel=simd[simd.index('pub(crate) fn fill_secrets'):]
assert 'for i in 0..8 {' in kernel and 'for row in 0..2 {' in kernel
assert 'let initial = SecretVectors(' in kernel and 'let mut s = SecretVectors(initial.0);' in kernel
cfg=(ROOT/'crypto/algo/garbled-circuit/Cargo.toml').read_text();hashs=(ROOT/'crypto/algo/garbled-circuit/src/hash.rs').read_text()
assert 'aes32 =' not in cfg and 'feature = "aes32"' not in hashs
assert 'aes-simd = ["dep:aes-kernels", "aes-kernels/simd128", "batched-aes"]' in cfg
assert '#[cfg(not(feature = "aes-simd"))]\n    aes: Aes128Enc' in hashs
assert '#[cfg(feature = "aes-simd")]\n    aes: aes_kernels::ZeroKeyAes128Simd' in hashs
probe=(ROOT/'crypto/bench/garbled-circuit/canister/src/aes32.rs').read_text()
assert 'simd.encrypt_eight(&input, &mut encrypted);' in probe
assert '(i as u8).wrapping_mul(29).wrapping_add(j as u8)' in probe
assert 'if encrypted[i] != reference {' in probe and 'return result;' in probe
source=(ROOT/'crypto/algo/aes/src/simd128.rs').read_text()
assert source.index('let mut rotated = Zeroizing::new(State::default());')<source.index('let mut round = 1;')
assert source.count('let mut rotated = Zeroizing::new(State::default());')==1
assert source.count('let mut sum = Zeroizing::new(State::default());')==1
assert ids==[fid(ROOT/p) for p in files]
record={'schema':'gc-r3-final-independent-source-review-v1','status':'PASS_SOURCE_REVIEW','source_files':ids,'source_snapshot_matches_frozen_family_candidates':True,'previous_stream_SIMD_source_is_exact_unchanged_prefix':True,'independent_range_cases':range_cases,'range_rejections':invalid,'representative_groups_checked':groups,'active_lane_cases_checked':active_lanes,'query_invariant':'After whole-request preflight first+N-1<=2^64-1, every group offset4g<=N-1 and active lane j<m equals first+4g+j. Inactive lanes duplicate the last active query. Counter12 remains zero, query13/14 are LE low/high halves and purpose15 is the same low byte.','failure_atomicity':'All length conversion and query addition checks precede either backend; empty returns before SIMD key scratch. Native 32-byte reads from fresh counter-zero streams cannot exhaust after valid preflight.','partial_output_math':'Only output words0..7 need feedforward; word-local addition cannot influence discarded words8..15. Two16-byte rows cover each typed32-byte secret exactly; out.len guards every optional lane.','secret_ownership':'Session remains immutable, caller retains output. Two SecretVectors arrays own/wipe complete initial and round states once per synchronous batch. No per-query key/cache or persistent derived state is introduced.','aes_reuse':'Only lifetime/borrows of rotated and sum change. First loop writes all8 slots in each before second-loop reads; source equations and rounds unchanged. Guards remain local to one synchronous encryption and Drop at exit.','backend_tree':'GC selects SIMD iff aes-simd enabled, otherwise AES64. Dominated GC AES32 selection was deleted. The independent generic AES32 crate and9 benchmark populations remain, with no compatibility adapter.','aes_target_probe_scope':'With aes-simd, probe_aes constructs each arbitrary-key SIMD owner and checks encrypt_eight on8 differentiated lanes against independent AES32. Direct general-key1/2/4 and in-place APIs remain native/model evidence. This is an explicit narrower scope accepted by root, not a missing runtime check claim.','probe_and_measurement_contract':'Secret batch51 cases use up to128 outputs/case and24KiB total, with canaries, u32 carry, final u64 query, empty max and9 overflow rejections. New9 performance populations append to the old79; each batch output checksum equals corresponding ordinary secret32 stream output.','findings':[],'scope':'Read-only source/proof review. Actual88-population IC audit and structural counter image pending.'}
(OUT/'source-review.json').write_text(json.dumps(record,indent=2)+'\n')
print(json.dumps({k:v for k,v in record.items() if k!='source_files'},indent=2))
