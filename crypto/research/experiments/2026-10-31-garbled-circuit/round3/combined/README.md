# Round 3 combined checkpoint

Frozen checkpoint: equality composition changes 01/02/03 and the direct SIMD PRG writer. This archive does not include the subsequent AES kernel, eight-lane garbler or PRG batch proposals.

Actual normal13 Wasm64 result: **PASS: 79 primary populations**, 79 empty-harness controls and 52 explicitly BLOCKED OT/full-protocol rows. Every measured row has two fresh samples. All 79 native output transcripts match the prior frozen contracts.

Each pair below is **baseline → combined**, in IC instructions per actual operation/query at N=1000, or per actual fill at the stated size. Page fees remain included in whole updates. Baseline GC uses round 2 GC64; baseline game profiles use the qualified round 2 SIMD image. No extrapolation or harness/page subtraction is applied.

| Function | Actual population | Raw body | Whole checked update | Combined page fees |
| --- | --- | --- | --- | --- |
| and-garble | N1000 | 10,623.3 → 10,472.3 | 50,560.6 → 49,965.6 | 640.0 |
| and-evaluate | N1000 | 9,334.3 → 9, 224.1 | 10,733.1 → 10,622.8 | 480.0 |
| eq8-garble-gate-only | N1000 | 99,160.3 → 95,100.3 | 171,939.0 → 142,281.8 | 2, 640.0 |
| eq8-evaluate-gate-only | N1000 | 67,135.3 → 41,538.1 | 73,668.5 → 48,071.3 | 2,880.0 |
| prg-secret32 | N1000 | 2,419.3 → 2,419.3 | 4,184.6 → 4,184.6 | 560.0 |
| game-prg-chacha8-v1.secret32 | N1000 | 2,042.4 → 1,480.4 | 4, 644.0 → 4,082.1 | 560.0 |
| game-prg-chacha12-v1.secret32 | N1000 | 2,316.4 → 1,764.4 | 4,917.9 → 4,365.8 | 560.0 |
| control-prg-chacha20-v1.secret32 | N1000 | 2,862.4 → 2,308.4 | 5,463.5 → 4,909.6 | 560.0 |
| prg-fill | 65,536 B fill | 986, 643.0 → 986, 643.0 | 3,939,149.0 → 3,939,149.0 | 560,000.0 |
| prg-fill | 1,048,576 B fill | 15,774,483.0 → 15,774,483.0 | 58,019,758.0 → 58,019,758.0 | 4,160,000.0 |
| game-prg-chacha8-v1.fill | 65,536 B fill | 683,790.0 → 608,192.0 | 3,635,936.0 → 3,560,383.0 | 560,000.0 |
| game-prg-chacha8-v1.fill | 1,048,576 B fill | 10,932,750.0 → 9,716,672.0 | 53,177,771.0 → 51,961,738.0 | 4,160,000.0 |
| game-prg-chacha12-v1.fill | 65,536 B fill | 894,734.0 → 819,136.0 | 3,846,880.0 → 3,771,327.0 | 560,000.0 |
| game-prg-chacha12-v1.fill | 1,048,576 B fill | 14,307,854.0 → 13,091,776.0 | 56,552,981.0 → 55,336,948.0 | 4,160,000.0 |
| control-prg-chacha20-v1.fill | 65,536 B fill | 1,316,622.0 → 1,241,024.0 | 4,268,768.0 → 4,193,215.0 | 560,000.0 |
| control-prg-chacha20-v1.fill | 1,048,576 B fill | 21,058,062.0 → 19,841,984.0 | 63,303,189.0 → 62,087,156.0 | 4,160,000.0 |

Alice garbling whole updates evaluate/check outputs after the counter; their whole totals are not pure Alice protocol execution. Typed loops, black boxes, output writes and helper retirement remain in the body; verification, checksum and wrapper/cleanup work remains in the whole update. Wall-time statistics and peak-live-heap remain null.

Frozen GC suite: `c93cec6c2f3fd4e73d9928f5a2634786706b6691feddc055e990e1a6e00f0daf`. The same 272-byte garbling draw, gate identities, 224-byte half-gate tables, 128-byte Alice labels and 16-byte result remain unchanged. The three ChaCha profiles retain their separate profile/context IDs and null GC suite IDs; no cross-profile byte equivalence or frozen GC compliance is claimed.

Qualification retains 65,536 native equality pairs, 1024 actual-Wasm equality pairs, 64 BLAKE3 full-byte cases, 50 game-PRG full-byte/counter cases and 32 general-key AES cases. The independent [IC audit](review/combined-ic-audit.json) verifies all 639 traces and 41,918 checksum items. [Source/model review](review/source-review.json) remains a distinct proof scope; its original pending-runtime wording is preserved, with actual execution established separately by the IC audit.

The target-owned authenticated OT bridge remains unresolved. The portable OT reference uses another meter; it is not substituted for IC OT costs. No complete private protocol, network payload/framing/round count or application was measured.

## Evidence and source identities

- Prepared Wasm SHA256: `1d1efeb6d3b933bbf30af758674d7935c6025947f03e136453588d18488172ab` (485, 641 B); [gzip storage copy](artifact/gc-r3-combined.wasm.gz). Its gzip bytes are a curated storage encoding; the original submitted transport hash remains in [installation.json](results/installation.json).
- Parent source commit: `296c253b0cce63ed66168c888adc3013568fcb13`. Exact selected inputs come from the frozen [canonical source snapshot](artifact/selected-source.json.gz), not the live checkout; both original source/debug archives remain at the original artifact paths.
- SDK pin: `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. The complete archived SDK/source closure is identical to the round 2 optimized baseline (9,777 files, closure SHA256 `94835c88a4f8258587855f27664175cec8a7aedad438980ed3a6349d85fd905e`). No SDK/runtime/allocator change is attributed to this checkpoint.
- Features: `batched-aes, game-prg-simd, prg-simd, prg-xof4`; pinned PocketIC executable SHA256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`; instrumentation disabled in this primary image.
- [Complete JSON](results/results.json), [CSV](results/results.csv), [row transcript](results/rows.jsonl), [correctness probes](results/correctness.json), [native reference](native-reference.json), [native receipt](native-reference-receipt.json) and [artifact manifest](artifact/gc-r3-combined.manifest.json) preserve exact bytes.
- [All trace hashes](all-trace-hashes.json.gz) index all 639 captures. 115 selected body/control/probe captures are retained under `results/traces/`; full originals remain under `/srv/shared/code/newstack/playground/gc-20261031/round3-combined-001/results/traces`.
- [Composition proofs 01/02/03](proofs/composition/patches.json), [PRG writer provenance](proofs/prg/provenance.json), [PRG proof](proofs/prg/proof/proof.md) and [source-review receipt](review/source-review.json) preserve separate mathematical/source scopes.

Original immutable run: `/srv/shared/code/newstack/playground/gc-20261031/round3-combined-001`. Curated output is an evidence subset, not a relocated runnable canonical artifact. No original artifact, failed evidence, result or receipt was deleted or rewritten.
