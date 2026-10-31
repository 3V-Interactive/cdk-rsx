# Frozen-profile BLAKE3 query batching — round 4

At N=1000, the selected frozen-BLAKE3 batch uses 1,004.4 body / 2,769.7 whole instructions per secret, versus 2,419.3 body / 4,184.6 whole for ordinary streams. The N=1 batch is slower; all measured populations are shown below.

This round batches independent 32-byte BLAKE3 query secrets under the existing GC suite. Both freshly matched images pass 91 populations. The control keeps the round3 SIMD AES and PRG features; the selected image adds only `prg-query-batch`. It is not the historical round3 AES64 control.

The table reports measured IC instructions per actual secret for N=1/100/1000. The kernel creates N independent query domains; one batch call is compared with N ordinary stream constructions, fills and retirements. Counter 0 body, complete checked update and page fees remain separate; page fees are already included in whole cost. No harness subtraction or linear projection is used. Values are rounded to 0.1; exact numerators and denominators remain in the cost summary.

| Actual N | Image/path | Timed work | Body/secret | Whole/secret | Page fees/secret |
| --- | --- | --- | --- | --- | --- |
| 1 | control stream | 1 streams | 2,571.0 | 335,018.0 | 320,000.0 |
| 1 | selected stream | 1 streams | 2,571.0 | 335,018.0 | 320,000.0 |
| 1 | control scalar batch | one batch call | 2,269.0 | 334,761.0 | 320,000.0 |
| 1 | selected SIMD4 batch | one batch call | 8,497.0 | 340,989.0 | 320,000.0 |
| 100 | control stream | 100 streams | 2,262.1 | 6,954.7 | 3,200.0 |
| 100 | selected stream | 100 streams | 2,262.1 | 6,954.7 | 3,200.0 |
| 100 | control scalar batch | one batch call | 1,880.9 | 6,573.7 | 3,200.0 |
| 100 | selected SIMD4 batch | one batch call | 891.0 | 5,583.8 | 3,200.0 |
| 1000 | control stream | 1000 streams | 2,419.3 | 4,184.6 | 560.0 |
| 1000 | selected stream | 1000 streams | 2,419.3 | 4,184.6 | 560.0 |
| 1000 | control scalar batch | one batch call | 2,037.4 | 3,802.6 | 560.0 |
| 1000 | selected SIMD4 batch | one batch call | 1,004.4 | 2,769.7 | 560.0 |

Session construction and deterministic public fixture preparation happen before the counter. Both paths write the same packed 32-byte outputs and are checked against fresh cold `Prg::new` outputs after timing. The whole update therefore includes verification, checksums, replies and retained-owner cleanup. Batch scratch cleanup stays inside its timed call. The JSON preserves both samples, separate empty harnesses and complete attempt/page ledgers.

The frozen descriptor remains `c93cec6c2f3fd4e73d9928f5a2634786706b6691feddc055e990e1a6e00f0daf`. The material is `seed[32] || session[32] || LE64(query)[8] || purpose[1]` under `p2p-gc-bench/v1/private-rng`. Each output equals the first 32 bytes of the existing independent stream for `first_query+i`; this is distinct from the existing four-block XOF optimization for one stream. The new API admits the entire public query range before writing; empty batches, final partial groups, u32 carries, u64 end queries and atomic rejection are covered.

Same-round guard populations at N=1000 (per operation/query):

| Existing function | Control → selected body | Control → selected whole |
| --- | --- | --- |
| prg-secret32 | 2,419.3 → 2,419.3 | 4,184.6 → 4,184.6 |
| and-garble | 9,391.3 → 9,391.3 | 39,472.6 → 39,472.6 |
| and-evaluate | 6,951.1 → 6,951.1 | 8,349.8 → 8,349.8 |
| eq8-garble-gate-only | 67,154.3 → 67,154.3 | 109,106.9 → 109,106.9 |
| eq8-evaluate-gate-only | 36,389.2 → 36,389.2 | 42,922.4 → 42,922.4 |

These guard rows are actual measurements, not a claim that all compiled layout effects vanish. The previous [round3 selection](../experiments/2026-10-31-garbled-circuit/round3/final/README.md) at `d4ff60c0b43a1ac957c6999ef7513866ebf7d148` remains immutable historical evidence. All its 88 output transcripts and body/whole/page costs, and the original 51 byte-probe records, are preserved; only three matrix rows and 17 frozen-GC probes are appended.

Qualification and boundaries:

- The shared native reference checks 65,536 equality pairs. Each installed image checks 1,024 bounded equality pairs, 64 BLAKE3 XOF cases, 50 standalone PRG cases, 32 AES cases and 68 independent-secret cases. The last 17 cases use the frozen GC profile and include three before-write range rejections. The first 51 standalone cases keep their prior exact bytes and domains.
- The independent primary audits each cover 737 complete traces, 91 bodies and 91 separate harness populations with two samples apiece. Every fresh native row, same-round output and preserved historical transcript is checked. Mathematical/source proofs and native correctness remain distinct from installed-Wasm instruction measurements.
- The separate seven-trace instrumented image confirms 28 Alice / 14 Bob hashes per equality. Its costs are excluded from primary rows.
- The three ChaCha profiles remain separate standalone contracts with null GC suite IDs. This BLAKE3 batch path retains the frozen GC suite ID; it does not switch the GC randomness profile to ChaCha. Fixed-public-zero AES setup remains zero-sized owner construction, not general secret-key expansion.
- Wall-time median/p95 and peak live heap remain null. Pages describe capacity, not peak allocation. Network payload/framing/rounds are unmeasured and null. Wasm64 IC OT integration remains blocked: all 52 OT/full-protocol rows have null costs. No local label selection or portable-OT reference substitutes for a complete private protocol.

Exact prepared identities:

| Image | Prepared Wasm SHA256 | Actual explicit features |
| --- | --- | --- |
| Control | `9515a9f284a8a93a56033535fd5774134fb7f33d0e571bd5f2b993a09b24ae82` | aes-simd, game-prg-simd, prg-simd, prg-xof4 |
| Selected | `0d3b7840b3e7a91888906463be1da2ebe2e013f3a4391e8b6c279061e0360e2d` | aes-simd, game-prg-simd, prg-query-batch, prg-simd, prg-xof4 |

A separate three-population [source-profile diagnostic](../experiments/2026-10-31-garbled-circuit/round4/query-batch/selected-profile/summary.json) maps 396 of 409 queried block boundaries. At N=1000, `fill_query_secrets` has 844,075 attributed instructions (812,075 static + 32,000 dynamic), Its exact body is 1,004,424 and filtered-run whole update 2,769,618; the complete primary run's whole is 2,769,663. Function-boundary attribution is diagnostic; its difference from Counter 0 does not establish exact source-line or component costs. It is excluded from the unprofiled primary populations. Full profile/source file hashes remain recorded without duplicating debug sidecars.

A separate [small-batch sweep](../experiments/2026-10-31-garbled-circuit/round4/query-batch/small-batch-sweep/README.md) measures actual N=1..16 and N=32 on these existing images, with two body and separate harness samples per variant. It informs future cutoff experiments; the current 91-population selection and costs are unchanged.

The exact canonical archived sources identify these images; the parent commit alone does not. Source commits are control `d4ff60c0b43a1ac957c6999ef7513866ebf7d148` and selected `d4ff60c0b43a1ac957c6999ef7513866ebf7d148`. SDK pin `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`, its full frozen source closure, root runtime and allocator match round3. PocketIC normal13 executable SHA256 is `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. Primary instrumentation is disabled.

Evidence: [control JSON](../experiments/2026-10-31-garbled-circuit/round4/query-batch/control-results/results.json), [selected JSON](../experiments/2026-10-31-garbled-circuit/round4/query-batch/selected-results/results.json), [CSV](../experiments/2026-10-31-garbled-circuit/round4/query-batch/selected-results/results.csv), [native oracle](../experiments/2026-10-31-garbled-circuit/round4/query-batch/native-reference.json), [independent audits](../experiments/2026-10-31-garbled-circuit/round4/query-batch/review/IC-REVIEW.txt), [source/artifact manifest](../experiments/2026-10-31-garbled-circuit/round4/query-batch/manifest.json) and [proof scope](../experiments/2026-10-31-garbled-circuit/round4/query-batch/README.md). Complete raw originals remain at `/srv/shared/code/newstack/playground/gc-20261031/round4-query-batch-001`; curated gzip files are storage encodings, while installation receipts retain submitted transport identities.

The current reproduction script now selects the same SIMD-AES control as this experiment. Its component native/build/runner commands were qualified; the post-measurement script packaging was not rerun end to end. The visibility-only native compile correction (`fixture_bytes` made public, body unchanged) is recorded separately in the evidence.

Regenerate from the permanent evidence:

```sh
python3 crypto/bench/garbled-circuit/report_round4.py
```
