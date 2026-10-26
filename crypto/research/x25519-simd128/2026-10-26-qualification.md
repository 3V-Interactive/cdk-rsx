# X25519 Wasm SIMD128 qualification — 2026-10-26

The opt-in four-ladder SIMD128 implementation with one global final inverse uses **86,585,349 whole-call IC instructions** for 100 independent raw key/peer pairs, versus **202,678,692** for the matched scalar implementation: **57.28% fewer instructions**, a 2.34× cost ratio. Every output is checked. All three fresh-message samples have identical whole/body/page counts. This is an instruction-cost result, not a wall-time throughput result.

For one raw local secret and 100 peers, SIMD/global uses **86,584,732** whole instructions. The fastest scalar control in that topology uses shared inversion and costs **189,479,149**: SIMD reduces that cost by **54.30%** (2.19× ratio). The ordinary scalar one-local control costs 202,660,749.

## Matched measurements

All rows use the same canonical artifact, size 32, N=100, distinct inputs, valid peers and fresh physical update calls; three samples per row. Counts below are instructions for all 100 operations. Raw scalar imports/clamping, workspace/context construction, all outputs and owned secret/scratch wiping/drop are inside the timed operation. Whole-call counts include the generated fixture-request Wire wrapper, checking, reply, runtime and actual page fees. Body counts include the driver loop/probes/checksum writes and page faults between probes. Page fees are already included; nothing is subtracted.

Raw inputs, expected answers and caller output buffers are staged in setup. This does **not** measure the ingress/decode cost of transmitting 100 raw key pairs as Wire bytes. No prior-call parsed secret or DH workspace is retained for the operation.

| Topology | Method | Whole call | Body | Page fees |
|---|---|---:|---:|---:|
| Independent keys | Scalar | 202,678,692 | 202,252,552 | 480,000 |
| Independent keys | Scalar + global inverse | 205,151,383 | 204,725,243 | 480,000 |
| Independent keys | SIMD + per-four inverse | 93,459,873 | 93,033,733 | 400,000 |
| Independent keys | SIMD + global inverse | 86,585,349 | 86,159,209 | 480,000 |
| One local key | Scalar | 202,660,749 | 202,234,715 | 480,000 |
| One local key | Scalar + global inverse | 189,479,149 | 189,053,115 | 480,000 |
| One local key | SIMD + per-four inverse | 93,459,256 | 93,033,222 | 400,000 |
| One local key | SIMD + global inverse | 86,584,732 | 86,158,698 | 480,000 |

## Correctness and small cohorts

All **144** installed validation rows passed: all eight cases at N=1/2/3/5/100/500, valid/invalid/mixed peers and fresh distinct inputs. All four implementations have identical retained checksums within each topology/batch/pattern group (36 matched groups). Every result is checked against the scalar fixture answer. Invalid peers are all-zero u; mixed rows alternate those peers with valid peers. The 1/2/3/5 cases exercise incomplete SIMD groups; N=500 exercises the larger workspace/output path.

The native gate additionally covers RFC7748 Alice/Bob and both scalar vectors, iterations 1 and 1000, all 19 noncanonical aliases p..p+18, ignored u bit255, twist and low-order coordinates, clamping aliases including raw all-zero secrets, zero peers in every lane, independent random outputs through N=500, both inversion modes, one-local parity and atomic length errors. Combined root serial32 Ed/X tests passed before this artifact was built.

Padding makes SIMD a poor single-operation choice in this measurement: at N=1, SIMD/global costs 4,077,410 versus scalar 2,515,981. At N=2 it costs 4,079,261 versus scalar 4,537,992. These are measured diagnostics, not a universal dispatch rule. At N=500, independent SIMD/global costs 430,822,528 versus scalar 1,011,494,037.

## Compiled arithmetic and constant-time review

The actual field multiply body contains 100 low and 100 high unsigned widening extmul instructions; square contains 55+55. Both are branch-free. The ladder has only two conditional backedges: public four-lane decoding and the fixed 255-bit loop. Its private bits feed vector mask negation and bitselect; scalar addresses use only the public bit index and fixed lane offsets. Caller/inversion/codec/zero-check leaves were reviewed: branch predicates follow public lengths, tails, algorithm mode or fixed byte/squaring counters. No secret-dependent branch or memory address was found in this targeted inspection. This is **not** a formal or external constant-time proof.

The guarded raw scalar buffer's Drop body has 128 byte-zero stores and no conditional branch, and the profile observes 25 calls for 100 scalars. Scratch Drop has 30 vector-zero stores plus four mask stores. Owned buffers are erased; this does not promise erasure of every compiler register, spill or arithmetic temporary.

Explicit linear-memory frames are 1,552 bytes for either batch entry, 2,736 for the ladder, 3,200 for vector inversion and 320 for output. The largest explicit X-core frame chain is 4,752 bytes, excluding caller/runtime frames and VM operand locals. The measured global case reads heap regions 16,17,26,34 and dirties 16,34, costing 480,000 instructions (0.55% of the call). Per-four inversion omits region26 in these calls and costs 400,000 page instructions, but performs more inversion arithmetic and is slower.

## Bounded profile

One fresh reference/profile pair for independent SIMD/global returns identical checksums and identical whole/body/page counts; observer delta is zero. The instruction ledger fully reconciles: static 80,881,502; dynamic 5,218,795; API 5,052; heap pages 480,000; unexplained 0. Instruction, page and origin-map data are complete. Bounded physical-stack detail is truncated/partial; it is not used as a complete dynamic stack proof. DWARF/source resolution found archived source at 417 of 433 queried points. Prepaid block costs are not claimed as individual source-line costs.

Attributed function costs are field multiply 37,250,875; square 21,037,500; ladder 27,116,700; batch entry 214,136. Five 160-byte bulk copies per ladder step account for **5,100,000 measured instructions** across 6,375 loop iterations. This identifies an explicit-output/in-place-kernel experiment; it is not a measured additional speedup. No further optimization is part of this frozen baseline.

## Pins and retained evidence

- Installed artifact SHA-256: `f386de949a32e74f8a1c417f5aec3e6e910a0ce2664b1be556af1daa7a32d017`.
- Raw debug Wasm: `2c7f4e0da68488355ac485b0cc6c1c949b70f0f79d06602e2ded56fdc9a03bd4`.
- Montgomery SIMD source: `f9b63bc054bb8a5f5639fd4da24dc9d9963e745e7afd24b6bb4dc574ed56a4ae`.
- PocketIC: `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

Fifteen inspected raw function bodies have identical SHA-256s in the installed artifact through its origin map. The build manifest reports unchanged source during compilation and contains the frozen source hash above. The [machine-readable report](../../bench/results/r4-x25519-simd-20261026-analysis/qualification.json) includes exact case IDs, source hashes, extracted disassembly and result paths. Primary results: [valid N=100](../../bench/results/r4-x25519-simd-20261026-valid-n100/results.json), [boundaries](../../bench/results/r4-x25519-simd-20261026-boundaries/results.json), [profile](../../bench/results/r4-x25519-simd-20261026-profile-global/profiles.json). Each run owns its server; all servers shut down normally. Redundant completed PocketIC binaries may be hardlinked to the identical pinned executable, preserving their receipt paths/bytes/hash and every trace.

The [primary-source design research](research.md) records NEON crypto, Donna SSE2 and Sandy2x128-bit schedules, exact source pins/licenses and the IC cost rationale. No SDK/runtime/instruction changes or global secret-backend dispatch change are involved.
