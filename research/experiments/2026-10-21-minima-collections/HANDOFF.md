# Minima publication checkpoint — 2026-10-21

Publication is **not sealed**. Root requested this checkpoint to free an agent
slot for four further user-requested candidates. No current guides, package
READMEs, Rust, Cargo, existing research indexes or benchmark catalog were changed
during this publication task. The preceding documentation task is already frozen.

## Existing completed evidence

All run inputs remain under
`playground/minima-collections-20261021/results/`:

- `artifacts/good-v2` and `artifacts/reject-v2`: exact prepared modules,
  canonical manifests/build receipts, source archives, interfaces and toolchain.
  Their source archives are identical:
  `7863a03653f1545646c42aa5a06ff67fadb16a5b2edc0570c242753ec57ffba5`.
- `ic-v2/results.json`: complete PASS, independently audited: 159 series,
  5,088 distinct fresh physical updates, 17 complete profiles and five actual
  lifecycle stages. Result SHA256:
  `3bb69f7bc93bde14762c2eaa019b43ad9410046a0314ab5d37675ed1b084d391`.
  Normal prepared Wasm:
  `445b5e3cf4ccb8c581970c7e284eb74521e3915686d3e09d6567efc6e4bd2c48`.
  Rejection prepared Wasm:
  `5ca7b2512886b9bca54955c6db1e86bc6faa4b815b8a7b64e4a87a8a8c408a4d`.
- `review/ic-audit-ic-v2.json` and `review/profiles-ic-v2.json`: independent
  PASS; all 17 unprofiled/profiled companion deltas are zero. Existing
  runtime/engine/Store directories remain unchanged in `runtime-unchanged.json`.
- `ic-v1`: distinct partial qualification, 146 completed timed rows. The
  sorted 4096-item diagnostic hit the profiler stack-observation limit before
  mutations/lifecycle. Do not call this a lifecycle pass. All 14 captured cost
  ledgers reconcile, including the failed diagnostic, in
  `review/profiles-ic-v1.json`; stack attribution there is incomplete.
- `final-native.log`: 79 focused native tests/doctests pass in total.

An exact copy of all selected parallel owner notes, receipts, logs, oracle
drivers/vectors and review scripts is in `evidence/checkpoint/notes/`. It includes
foundation/indexed/filters/frozen/hll/review. PDFs, extracted paper text, Ertl
headers and executable oracles were excluded. The official XXH64 header retains
its embedded BSD license. Ertl headers only have copyright notices and the
pinned upstream tree has no explicit license; preserve their hashes/revision and
download externally rather than vendoring them. Root logs are in
`evidence/checkpoint/logs/`. These are checkpoint inputs, not a finalized packet.

## Packaging implementation prepared, not executed

`evidence/packet.py` contains a draft content-addressed tar.xz builder/verifier.
It has **not** been run end to end or qualified. Review it before publication.
No final archive, sidecar, benchmark report or catalog row exists yet.

Proposed use after final selection and independent audits:

```sh
python3 -B research/experiments/2026-10-21-minima-collections/evidence/packet.py \
  build --selected ic-v3 --control ic-v2
python3 -B research/experiments/2026-10-21-minima-collections/evidence/packet.py verify
```

Use the actual selected run name. The draft requires completed PASS results and
both PASS audits for each selected/control run; it preserves v1 separately.
It includes canonical source archive contents once per content hash and stores
source files as deduplicated objects. Exact original gzip bytes are reconstructed
from their retained headers, DEFLATE level, CRC and source bytes; the builder
checks original SHA256. This avoids duplicating the same SDK across versions.
Trace gzip is similarly represented losslessly. A preliminary local check
proved source archive level 9 and Node trace level 6 reconstruct byte-for-byte
with zlib 1.3.1. The finalized verifier must check every logical SHA256 as well as
the outer tar.xz hash; a different zlib may require the pinned version.

Exclude raw/debug Wasm, native Wasm tools, copied PocketIC binary, server state,
caches, targets and raw downloaded papers. List omitted canonical outputs and
external compiler/PocketIC/reference inputs explicitly. Preserve exact prepared
normal/rejection Wasms, interfaces, canonical receipts and source archives;
raw traces/receipts, host sources and all notes/oracle vectors. A source archive
also captures the old v1 host sources needed after live harness changes.
Only a few-megabyte compact packet is expected after source/object dedup, but
actual size has not been measured. Report it before sealing. Root owns the
required `.gitignore` exception for the final tar.xz.

## Reporting constraints and next work

Write the final concise experiment README here and the selected result report
under `research/benchmarks/minima/`; then add only Minima's own row to
`research/benchmarks/README.md`. Do not finalize selection before the additional
candidate experiments finish. The span experiment was motivated by v2's
measured overfetch: FixedVec 32 distant scalar mean 993,228.375 instructions,
full-node grouped 1,128,942.71875. Bloom grouped can lose saved page fees to copy
and sort work. New user candidates may change the final selected scope.

Always separate whole endpoint means from body Counter0. V2 one-item distant
means include FixedVec 976,930.375 (body 406,444), frozen hash 901,554.65625
(331,068.28125), frozen sorted 911,132.375 (340,646), bitmap 896,552.375
(326,677), Hylix Vec 1,179,430.3125 (603,597.9375). These are scoped SDK
calls, not pure CPU or the historical raw tree's 16k path. The selected bounded
profile observes a single 8-byte read with 28 API instructions; dynamic retained
metadata and mixed-root wrapper/heap costs still dominate complete calls.

V2 Bloom, 100 keys: all-hit exact-only mean 2,066,981.78125 versus filtered
2,306,183.78125 (about 11.6% regression). At 99% misses, exact-only
3,455,371.21875 versus scalar-filtered 1,150,492.5 (about 66.7% reduction).
Grouped is 1,152,279.5625. Across 3,200 inputs, filtered exact lookups are 61,
including 29 false positives. Do not claim a universal win.

HLL P12/P14/P16 update/batch/estimate costs and accuracy are separate. V2
100k-cardinality estimates are 99,874.5019 / 100,762.9612 / 100,300.4744;
nominal RSE is 1.625% / 0.8125% / 0.40625%, not an exact-cardinality guarantee.
Native seed ensembles are in the HLL receipt. Each sketch reserves one 64 KiB
block, even if its dense registers use 4/16/64 KiB. Report layout JSON as whole
reserved blocks, not live records; it excludes retained Root/authority/directories
and its total includes Hylix virtual blocks plus a separate block-zero marker.

Fresh physical updates reset IC page tracking, not Hylix cache history. Runs
reuse one populated actor and have a preceding warmup; cache/history can persist.
Hylix controls share Minima's virtual map and all same-actor SDK costs. Ledger
claims apply only to the selected bounded profiles; do not subtract a universal
no-op or infer universal page costs from the scalar byte count.

RingLog, FixedMultiMap and Column were **deferred**, not measured/rejected:
no distinct workload advantage was established over current sequence carriers,
composite fixed keys/ordered scanning, or separately composed fixed vectors.
No implementation or performance claim exists for them. Frozen builders consume
bounded whole transient vectors and immutable indexes must be rebuilt for edits.
Retain only candidates with a useful measured role in the final experiment.
