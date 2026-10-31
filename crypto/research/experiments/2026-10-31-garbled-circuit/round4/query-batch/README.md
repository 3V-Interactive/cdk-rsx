# Round 4 frozen-profile BLAKE3 query batching

Two fresh matched Wasm64 primary images pass 91 populations and 91 separate harnesses with two samples each. The control retains SIMD AES, standalone SIMD PRG and BLAKE3 XOF4; selected adds only the independent-query batching feature. This control is not the historical AES64 round3 control. Full actual body/whole/page measurements and all samples remain in the JSON ledgers.


Actual primary costs per secret (whole includes page fees):

| N | Path | Raw body | Whole update | Page fees |
| --- | --- | --- | --- | --- |
| 1 | control scalar batch | 2,269.0 | 334,761.0 | 320,000.0 |
| 1 | selected SIMD4 batch | 8,497.0 | 340,989.0 | 320,000.0 |
| 100 | control scalar batch | 1,880.9 | 6,573.7 | 3,200.0 |
| 100 | selected SIMD4 batch | 891.0 | 5,583.8 | 3,200.0 |
| 1000 | control scalar batch | 2,037.4 | 3,802.6 | 560.0 |
| 1000 | selected SIMD4 batch | 1,004.4 | 2,769.7 | 560.0 |

At N=1 SIMD batching is more expensive; all reported costs use the actual population. Ordinary stream comparisons remain in the dated report.

The new `PrgSession::fill_secrets` path writes N independent 32-byte secrets matching the original stream for every query/purpose. GC suite ID and BLAKE3 key/material framing remain fixed. Batching independent query suffixes is distinct from the existing four-block XOF of one stream. Query admission finishes before writes; inactive final lanes repeat an admitted query without extra output stores. This does not change existing stream APIs or replace frozen GC randomness with ChaCha.

The first 88 native populations and first 51 batch-probe records preserve their previous exact outputs. Three populations at N=1/100/1000 and 17 frozen-GC probes are appended. Each installed image checks 68 secret-batch cases, including twelve atomic rejection cases; the added GC cohort covers all three purposes, carries, final partial groups and query-window limits. The separate seven-capture instrumented image confirms 28 Alice / 14 Bob hashes per equality and has no primary cost rows. Independent IC audits retain exact source/runtime identities and full-byte checks. Source/mathematical proofs are separate evidence from actual target measurements.

Session preparation is outside Counter 0. Streams construct/fill/retire one owner per secret, while batch calls include complete batch scratch cleanup. Retained-output cold references, checksums, reply handling, cleanup and page fees remain in whole updates. Page fees are already included in whole totals. Wall-time statistics, peak live heap and network traffic/rounds remain null. Pinned portable/WASI OT evidence exists separately; IC backend integration and a full IC private protocol remain blocked, with no fresh OT costs substituted here.

- [Control results](control-results/results.json), [selected results](selected-results/results.json), [CSV](selected-results/results.csv) and [native oracle](native-reference.json) retain all 91 populations and complete sample/attempt ledgers.
- [Source delta](selected-source-delta.json.gz) contains only changed or added frozen canonical inputs, plus a complete current source index and the hash of the immutable round3 base snapshot. Reconstruction was verified against every current file. No live checkout bytes or duplicate large vendor source archive are substituted.
- [Visibility correction](fixture-visibility-correction.json) records root's sole compile correction: `fixture_bytes` is public for the separate native reference binary; its function body is unchanged from the proposer packet.
- [All trace hashes](all-trace-hashes.json.gz) index every original capture; representative complete new-body/harness/guard/probe captures are retained. Both compressed and decompressed bytes were checked against capture receipts. Full raw originals remain at historical local paths.
- Prepared Wasm gzip copies are storage encodings; installation receipts retain original submitted transport hashes. Raw/debug Wasm modules and duplicate complete source archives are omitted; their immutable original paths and exact hashes remain recorded.
- [Algorithm proof](proofs/algorithm/PROOF.txt), [source-coupled model](proofs/algorithm/model-result.json) and [fixture provenance](proofs/bench/provenance-result.json) preserve proposer scopes. [Independent reviews](review/) and [manifest](manifest.json) record actual qualification separately.

SDK sources, root runtime and allocator match the previous frozen closure exactly. PocketIC normal13 executable SHA256 remains `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. Primary instrumentation is disabled. Historical round3 evidence is byte-identical; [preservation receipt](round3-preservation.json).

Original immutable run: `/srv/shared/code/newstack/playground/gc-20261031/round4-query-batch-001`. No prior evidence, rejected experiment or raw original was deleted or rewritten. See the dated report for actual N=1/100/1000 costs; no N=1 projection is used.

The separate [source-profile summary](selected-profile/summary.json) and [small-batch sweep](small-batch-sweep/README.md) are diagnostics, not replacements for the complete primary qualification. Their filtered-run whole updates retain their own values; no next-stage cutoff was applied.
