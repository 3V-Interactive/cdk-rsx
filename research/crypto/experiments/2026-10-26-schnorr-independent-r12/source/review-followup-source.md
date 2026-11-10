# R12 cleanup and dense16 source addendum

Bounded source review passes for scalar cleanup
`1a70529871acd18784d87ccc80247f567558858f` and dense16
`64833754355632f10976b897485e13565122b7c7`. No runtime/source/cache/build/server
was changed by this reviewer. This supplements the frozen initial review
`review-notes.md` (SHA-256 `734efb0ed618ef322f32159077a894f51a81dd019f34fb20f0a0efa4f9b87aa0`)
without modifying that evidence. It is not an exhaustive audit or an emitted
Wasm, constant-time, cumulative stack or performance proof.

Cleanup leaves one public fresh equation API, delegating directly to the already
reviewed private global-Z implementation. The separate global-Z name, old native
fresh body and orphan PublicJacobian::matches_affine were removed. Private
global_z.rs is byte-identical to the four-attribute source `4aa5344d`; the cleanup
does not touch its math or attributes. Both possible parents44/4aa have the same
preimage for every cleanup-modified production/test file, so the API cleanup
also composes with the non-inline control. The public input contract, legal zero
s/e, compile-time G8/G12 restriction, identity rejection and full XY relation
remain in the selected private implementation. Deleted test assertions were
duplicate old/new-path comparisons; independent complete-group equations,
official19, fresh100, all bits/odd/lambda/ratio/identity/opposite/high-X coverage
remain. Old compiled code became noncompiled research evidence, not a runtime
compatibility path. The cleanup receipt's three source hashes, unchanged private
source hash and native33+60 log hash were independently verified:
`single/crypto/tmp/r12-single/global-z-cleanup-receipt.json`, SHA-256
`feb34f50b9bb02b08874dac04218eac5f59e10b6e22a6a409e9dae964033e1d6`.

Dense16 preserves sixteen separate scalar equations. At each of129 bits, the
first loop doubles every admitted accumulator row before any addition queues.
Jobs then traverse G0,G1,Q0,Q1 and ascending record ID. A u16 bit marks exactly
the IDs in the current vector: index<16, so shifting1u16 cannot overflow its
domain. Before a repeated ID enters, the entire previous pending vector flushes.
Thus the record's earlier term is already present when its later term gathers
the accumulator. A full four-job vector also flushes immediately. Both flush
paths clear count, pending mask and negative mask; every newly active entry is
overwritten. End-of-bit partial flush commits all remaining jobs before the
next doubling loop. Each record therefore retains precisely its scalar bit and
term order, while independent record updates may commute across lanes.

Every flush has count1..4, active indices are distinct and in0..len, and the
active prefix mask is exact. Existing gather_masked supplies identity for
inactive lanes without dereferencing their stale indices. Existing scatter
validates all active destinations before writing, and only those destinations
change. Inactive affine inputs are explicit identity, so a partially filled
vector cannot alter any real inactive record. Doubling/output groups use the
same mask rule: start+lane may exceed len only for an ignored lane. Gather and
scatter preserve each raw limb and infinity bit without encoding, normalization
or weakened bounds. The established field and complete public point formulas
are unchanged, retaining X<=6,Y<=3,Z<=2 and final zero-test differences<=8/5.

Each positive kernel call begins its fresh packed factory and overwrites the
digits and identity rows for every admitted prefix record before use. The factory
appends exactly that prefix, finishes one fresh normalization inverse, and only
then exposes its tables. Stored values outside the prefix are never consumed.
Every output uses the existing parent full-X-and-Y nonce comparison, finite
nonce/accumulator mask and original-P nonidentity mask. Typed identity P uses a
finite preparation dummy but still returns false. Zero s/e remain legal, and
every row is checked even after another equation is false. Zero-length kernel
calls do no work; capacity failures leave outputs unchanged.

The outer API retains the same shared equation admission and full standard
challenge. Malformed rows get their exact row-local Error; P-only rows use the
existing single verifier and later rows continue. Each admitted P+R row saves
its original index. Full groups16 map sixteen exact booleans back to those
indices. The final count0..15 is split into bulk=count&!3 (0/4/8/12) and exact
scalar tails1..3 using the admitted equation and stable fresh G8 API. A prior
full chunk cannot leak into a later partial chunk: every consumed equation/index
entry has just been overwritten, and the factory resets its active length.
Output suffixes and global admission/capacity failures remain atomic. There is
no probabilistic relation, per-call random coefficient, prior-key cache or
whole-N500 factory. For valid full-hint N100 the intended grouping is6x16+4;
N500 is31x16+4, subject to runtime entry-count verification.

The eleven source hashes, native41 batch/58 secp log hashes and Noble100 receipt
hash were independently checked against
`independent-chunk16/crypto/tmp/r12-chunk16-review.json`, SHA-256
`3d7ae8c40c858494704d0ffa7393b4bc7126af7f1bad80f8b4a8f009bb869f04`.
The native evidence includes512 complete-group equations,136 additional partial
prefix equations, official19, tails/boundaries through500, compacted errors,
malformed hints/scalars, arbitrary message lengths and raw Noble66 true/34 false.
Removing only child-module/reexport lines reproduces both original quad files
byte-for-byte. Native storage50,784 is a host layout only; target storage and
gather/scatter/copy/stack/page costs require canonical Wasm evidence.

Root integration was read without edits: N>=16 with present P/R hints selects
a separate never-inline dense helper; N4..15 selects the prior quad; smaller
and nonuniform hints stay on the existing single path. The helper constructs
workspace/descriptor/result storage and drops it inside timing, reports its
actual storage_bytes(), preserves every verdict/error, adds individual_checks
by N and adds scratch to aggregate-fallback accounting. Checked Some(R) and
quad scalar tails call the stable fresh API. No shared field, SDK, secret-X
arithmetic or validation change was found in these source deltas. Exact emitted
mapping, target sizes, X parity and whole-call cost/error/interop gates remain
pending the next immutable artifact.
