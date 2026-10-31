# Round 3 final qualified images

The selected image is final001: SIMD public-zero AES with paired garbling and scratch reuse, composition changes 01/02/03, direct SIMD PRG output and the independent-secret batch API. The matched AES64 control, selected image and separate instrumented image share exactly the same complete frozen compiler-source map. The later constant-round AES candidate is archived separately as rejected.

Both primary images pass **88 populations**, 88 separate empty harnesses and 52 BLOCKED OT/full-protocol rows. Each body and harness has two fresh samples. Each primary audit checks 712 full captures, 48,524 per-output checksum items and all 51 bytewise batch cases (21,696 bytes and nine atomic rejections). The six-capture instrumented image confirms 28 Alice / 14 Bob hashes per equality; its costs are not primary measurements. The shared native reference checks 65,536 equality pairs; every installed image checks 1,024 bounded pairs, 64 BLAKE3 cases, 50 game-PRG cases, 32 AES cases and 51 batch cases.

Selected and instrumented `probe_aes` each check 32 × 8 = **256 real general-key SIMD AES lanes**, covering constructor plus `encrypt_eight`. This is not 512 lanes per image or qualification of every typed generic SIMD API. Generic AES32 benchmark rows still use the separate fixslice32 reference. Fixed public-zero AES setup constructs/retains a zero-sized owner; it is not general secret-key expansion.

The frozen GC BLAKE3 suite and named standalone ChaCha byte contracts remain unchanged. One batch call writes N independent 32-byte secrets equal to N matching stream calls, with actual N=1/100/1000 costs. The three ChaCha profiles have null GC suite IDs and distinct key contexts. Wasm64 IC OT integration remains blocked; no full private protocol or network transport was measured.

Counter 0 includes loops, output writes and helper retirement. Verification, checksums, replies, retained-owner cleanup and page fees remain in the authoritative whole update. Garbling whole updates also evaluate their outputs after timing. Page fees are included in whole cost. Wall-time statistics and peak live heap remain null.


Actual selected instruction costs (page fees are included in whole updates):

| Function/profile | Actual population | Raw body / operation | Whole / operation | Page fees / operation |
| --- | --- | --- | --- | --- |
| aes-block | N=1000 | 5,347.3 | 6,745.8 | 480.0 |
| and-garble | N=1000 | 9,391.3 | 39,472.6 | 720.0 |
| and-evaluate | N=1000 | 6,951.1 | 8,349.8 | 560.0 |
| eq8-garble-gate-only | N=1000 | 67,154.3 | 109,106.9 | 2,720.0 |
| eq8-evaluate-gate-only | N=1000 | 36,389.2 | 42,922.4 | 2,960.0 |
| prg-secret32 | N=1000 | 2,419.3 | 4,184.6 | 560.0 |
| game-prg-chacha8-v1.secret32 | N=1000 | 1,480.4 | 4,082.1 | 560.0 |
| prg-fill | 1 MiB actual fill | 15,774,481.0 | 58,019,756.0 | 4,160,000.0 |
| game-prg-chacha8-v1.fill | 1 MiB actual fill | 9,716,670.0 | 51,961,736.0 | 4,160,000.0 |
| game-prg-chacha8-v1.batch-secret32 | one call / 1000 secrets | 640.3 | 3,243.0 | 560.0 |

The full dated report retains all current populations and the actual N=1/100/1000 batch comparisons.

- [Control JSON](control-results/results.json), [selected JSON](selected-results/results.json) and [selected CSV](selected-results/results.csv) retain all 88 populations, both samples and complete attempt/page ledgers.
- [Independent summary](review/SUMMARY.json), [IC review](review/IC-REVIEW.txt), [control audit](review/control-ic-audit.json), [selected audit](review/selected-ic-audit.json), [counter audit](review/counter-ic-audit.json) and [source/model review](review/source-review.json) retain their exact original receipts. Host run/matrix source bytes are recorded separately from compiler inputs.
- [Selected source snapshot](selected-artifact/selected-source.json.gz) comes only from the frozen canonical source archive, including the four crypto owners, BLAKE3 vendor, benchmark and manifests/lock. No live source file is substituted. Full source/debug archives remain at original artifact paths.
- Prepared Wasm storage copies live under the three artifact directories; raw/debug Wasm duplicates are omitted. Curated gzip bytes are storage encodings; installation receipts preserve original submitted transport hashes.
- [All trace hashes](all-trace-hashes.json.gz) index 1,430 original captures. Representative full body/harness/probe captures are retained; every original compressed and raw trace hash was reverified. Complete originals remain at the historical run paths.
- [Batch API proof](proofs/batch-prg/proof/proof.md), [batch fixture proof](proofs/batch-fixture/proof/handoff.md) and [AES scratch proof](proofs/aes-scratch-reuse/README.md) retain the new proposal scopes. Earlier [composition/direct-writer proofs](../combined/README.md) and [AES/paired-garbler proof](../aes-screen/README.md) remain separate immutable checkpoints.

SDK pin `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`, runtime and allocator are unchanged: all 9,777 frozen SDK entries match round2 exactly. PocketIC normal13 executable SHA256 is `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. Primary images disable instrumentation. Exact prepared hashes, feature sets and source identities are in [manifest.json](manifest.json).

Original immutable run: `/srv/shared/code/newstack/playground/gc-20261031/round3-final-001`. No original raw artifact, failed evidence or receipt was removed. See the [dated cost report](../../../../benchmarks/2026-10-31-garbled-circuit-round3.md) for actual body/whole/page values and historical comparisons.
