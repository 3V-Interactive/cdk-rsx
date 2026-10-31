# Round 3 AES screening checkpoint (build002)

Qualified screening checkpoint: SIMD AES public-zero kernel and paired eight-lane garbling, before scratch reuse. This is the completed 79-population build002, not the later 88-population final image.

Actual normal13 Wasm64 result: **PASS 79 primary populations**, 79 empty-harness controls and 52 explicitly BLOCKED OT/full-protocol rows. Every measured row has two fresh samples. All 79 native output transcripts match the prior frozen contracts.
The fixed public-zero AES owner is zero-sized and reads one immutable public schedule. Its setup row measures ZST construction/retention, not general secret-key expansion. Generic AES32 APIs remain a separate reference primitive.


Each pair below is **combined → AES screen**, in IC instructions per actual operation/query at N=1000, or per actual fill at the stated size. Page fees remain included in whole updates. The baseline is the preceding round3 combined checkpoint, with identical frozen contracts. No extrapolation or harness/page subtraction is applied.

| Function | Actual population | Raw body | Whole checked update | AES-screen page fees |
| --- | --- | --- | --- | --- |
| aes-setup | N1000 | 18,801.3 → 7.1 | 28,961.8 → 7,184.4 | 400.0 |
| aes-block | N1000 | 7,716.3 → 5,909.3 | 9,114.8 → 7,307.8 | 480.0 |
| gate-hash | N1000 | 8,352.3 → 6,484.3 | 9,749.3 → 7,881.3 | 480.0 |
| and-garble | N1000 | 10,472.3 → 9,924.3 | 49,965.6 → 42,317.6 | 720.0 |
| and-evaluate | N1000 | 9,224.1 → 7,529.1 | 10,622.8 → 8,927.8 | 560.0 |
| eq8-garble-gate-only | N1000 | 95,100.3 → 69,373.3 | 142,281.8 → 113,502.9 | 2,720.0 |
| eq8-evaluate-gate-only | N1000 | 41,538.1 → 38,566.2 | 48,071.3 → 45,099.4 | 2,960.0 |
| prg-fill | 65,536B fill | 986,643.0 → 986,641.0 | 3,939,149.0 → 3,939,147.0 | 560,000.0 |
| prg-fill | 1,048,576B fill | 15,774,483.0 → 15,774,481.0 | 58,019,758.0 → 58,019,756.0 | 4,160,000.0 |
| game-prg-chacha8-v1.fill | 65,536B fill | 608,192.0 → 608,190.0 | 3,560,383.0 → 3,560,381.0 | 560,000.0 |
| game-prg-chacha8-v1.fill | 1,048,576B fill | 9,716,672.0 → 9,716,670.0 | 51,961,738.0 → 51,961,736.0 | 4,160,000.0 |
| game-prg-chacha12-v1.fill | 65,536B fill | 819,136.0 → 819,134.0 | 3,771,327.0 → 3,771,325.0 | 560,000.0 |
| game-prg-chacha12-v1.fill | 1,048,576B fill | 13,091,776.0 → 13,091,774.0 | 55,336,948.0 → 55,336,946.0 | 4,160,000.0 |
| control-prg-chacha20-v1.fill | 65,536B fill | 1,241,024.0 → 1,241,022.0 | 4,193,215.0 → 4,193,213.0 | 560,000.0 |
| control-prg-chacha20-v1.fill | 1,048,576B fill | 19,841,984.0 → 19,841,982.0 | 62,087,156.0 → 62,087,154.0 | 4,160,000.0 |

Alice garbling whole updates evaluate/check outputs after the counter; their whole totals are not pure Alice protocol execution. Typed loops, black boxes, output writes and helper retirement remain in the body; verification, checksum and wrapper/cleanup work remains in the whole update. Wall-time statistics and peak-live-heap remain null.

Frozen GC suite: `c93cec6c2f3fd4e73d9928f5a2634786706b6691feddc055e990e1a6e00f0daf`. The same 272-byte garbling draw, gate identities, 224-byte half-gate tables, 128-byte Alice labels and 16-byte result remain unchanged. The three ChaCha profiles retain their separate profile/context IDs and null GC suite IDs; no cross-profile byte equivalence or frozenGC compliance is claimed.

Qualification retains 65,536 native equality pairs, 1024 actual-Wasm equality pairs, 64 BLAKE3 cases, 50 game-PRG cases and 32 generic AES32 cases. The generic AES32 probes in this build execute fixslice32; the compiled GC hash/gate/equality paths qualify the fixed public-zero SIMD target. General-key SIMD qualification here is source/native/model scope only. See the independent [IC audit](review/aes002-ic-audit.json) and exact 12-file [source review](review/aes-source-review.json). Do not infer the later final generic-SIMD or batch probes from this 79-case image.

The target-owned authenticated OT bridge remains unresolved. The portable OT reference uses another meter; it is not substituted for IC OT costs. No complete private protocol, network payload/framing/round count, refund/retry protocol or application was measured.

## Evidence and source identities

- Prepared Wasm SHA256: `358cb214f71799dccd04853c0b8ae9eb2ecbfa7555d032b8b9db71b49968d894` (507,083B); [gzip storage copy](artifact/gc-r3-aes-simd.wasm.gz). Its gzip bytes are a curated storage encoding; the original submitted transport hash remains in [installation.json](results/installation.json).
- Parent source commit: `4561b26e4e726c8871b2001dda61e5cebc669665`. Exact selected inputs come from the frozen [canonical source snapshot](artifact/selected-source.json.gz), not the live checkout; both original source/debug archives remain at the original artifact paths.
- SDK pin: `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. The complete archived SDK/source closure is identical to the round2 optimized baseline (9,777 files, closure SHA256 `94835c88a4f8258587855f27664175cec8a7aedad438980ed3a6349d85fd905e`). No SDK/runtime/allocator change is attributed to this checkpoint.
- Features: `aes-simd, game-prg-simd, prg-simd, prg-xof4`; pinned PocketIC executable SHA256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`; instrumentation disabled in this primary image.
- [Complete JSON](results/results.json), [CSV](results/results.csv), [row transcript](results/rows.jsonl), [correctness probes](results/correctness.json), [native reference](native-reference.json), [native receipt](native-reference-receipt.json) and [artifact manifest](artifact/gc-r3-aes-simd.manifest.json) preserve exact bytes.
- [All trace hashes](all-trace-hashes.json.gz) index all 639 captures. 34 selected body/control/probe captures are retained under `results/traces/`; full originals remain under `/srv/shared/code/newstack/playground/gc-20261031/round3-aes-simd-002/results/traces`.
- [AES proposal and scope](proofs/aes/PROPOSAL.md), [AES model](proofs/aes/research/model-results.json), [paired garbler oracle](proofs/paired-garbler/oracle-garble8-result.json) and [source-review receipt](review/aes-source-review.json) preserve separate proof scopes.

Original immutable run: `/srv/shared/code/newstack/playground/gc-20261031/round3-aes-simd-002`. Curated output is an evidence subset, not a relocated runnable canonical artifact. No original artifact, failed evidence, result or receipt was deleted or rewritten.
