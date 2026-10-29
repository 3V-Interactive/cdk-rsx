# Independent compute-path runtime review

Status: both exact compute cohorts pass independent audit. All 768 recorded
updates, four excluded startup receipts, four canonical artifact/source
archives, payload digests and summaries were checked. No blocking finding
remains. The reviewer ran no Cargo, builder or server and changed only review
notes. This is input preparation plus a three-byte consumer, with no storage,
FNV, full-body application scan, RRT or throughput qualification.

## Exact measured sources

| Cohort | SDK product commit | Result SHA256 |
| --- | --- | --- |
| Zeroed final-buffer baseline, `run1` | `392ad8626d4167fec3d5c0eef7b8b658300174a1` | `4f13809cf70fe03abaa9c2aadb240ea7e90430805f61ea35952f111211eb9441` |
| Initialized-span candidate, `uninit1` | `78fa70be4f30663a993804c944f2c03675e966b9` | `823d245842640e54c6f2254b5c5cab7b37d65de110d86671c0287aa21104b9d5` |

Original results are under
`/dev/shm/tripwire-path-20261029/results/{run1,uninit1}`. The later SDK
`fe0bd48d72c939c81a5babd545b6d72027561d87` adds a lazy subrange helper and tests;
it is not the measured compute candidate. These results do not qualify that
later SDK or its use by RRT.

Each of the four manifests verified 394 original source records and 18 output
files: 1576 source-record checks and all 72 output files. Embedded archive paths,
base64 contents, lengths and SHA256 values exactly match source-before records
and canonical build receipts. All 378 captured SDK source records independently
match the corresponding Git commit above. Within each cohort, Wire and Tripwire
have identical source sets. The cohort change is confined to Tripwire's Source,
owned read, crate lint, docs and tests, plus the two fixture docs; fixture Rust
business logic and host producer/runner code are unchanged. The factory receipt
commit `c09ceced2ad9475122d36ce0e414b52992c235d1` is distinct from the SDK pin.

The zeroed cohort source archive SHA256 is
`dfa50fedc4b8c49b1fe1fe160b9cb464598e0af1d22ce25ecf787f6d152e8043`;
the initialized-span archive is
`9baeb6b9539703b777eb006995fe1f1f483322de0540861f8e7f5a100e09b9c5`.
The two images in each cohort preserve that identical archive. Compiler,
Rust flags and preparation fields match across all four: wasm64,
nightly-2026-10-15, opt level 3, thin LTO, one codegen unit, panic abort and
canonical tool SHA256
`cd68ddb86c270684f7212a09e6d484529d5f6cc956cd7c27f2ec7eb1a77c6c48`.

The freshly rebuilt Wire control is byte-identical in both cohorts:
prepared 215587 bytes, SHA256
`d17fe07ecbece9fd7c15f0d643353a0d6cfd287672e61224dd6ffafd8b0d1470`;
raw 210763 bytes, SHA256
`ae732578688955e1ce408d4d2018a7259f384e5e53d0cd0bd1dbe005f412b0c9`.
Tripwire prepared bytes change from 209613
(`42992075f7f5c196363578e19e8ff3f1c7dd6d4674f7326037d407447d7916fc`)
to 209544
(`a20dddd9fab1abbf8c60a07e13bf85e51f1074c48068092d7e76d9c5bf7fa374`).
These three-method artifacts are not an empty-control codec-size comparison.

All 19 actual host source pins were checked for each run. The baseline closure
is preserved under `/dev/shm/tripwire-path-20261029/baseline-host`, including its
original zeroing descriptions, rather than compared misleadingly with later
live docs. Candidate pins match its actual closure. Both use runner SHA256
`d86ebb9ce9059851b17248ffc457d930833bdb8242eb2f453763dde6c949280e`,
oracle SHA256
`375071a2dd40f055d858461e4f4221766181576d2c5ee48a40ab644d2cbf4fc6`,
and native layout SHA256
`4c9503d3d7ce881df7ba4442389e0ffd05e692fa36047ef6641a6ed6683ffbcf`.

## Full trace and semantic checks

Each run contains exactly 384 recorded updates: three profiles, eight sizes,
eight repetitions and two codecs, following the independently reconstructed
cohort-major schedule with rotating codec order. One physical 32-byte compute
startup update per codec precedes tracing. All eight recorded repetitions,
including the first, remain in their summaries. Numeric boundaries and content
seeds vary, so the range is not repeated timing of one identical input.

Every raw gzip capture and receipt was checked for its exact raw/compressed
length and hash; expected installed uncompressed module and update method; one
distinct ingress identity and completed committed attempt/slice; agreement of
slice, round, row and summary instructions; complete memory details; no drops,
truncation, aborts, query or inspection executions; and cycle-debit agreement.
Heap range order/bounds and dirty containment hold throughout. Stable access is
zero. Every heap fee equals
`80000 * (accessed_64KiB_regions + dirty_64KiB_regions)` and is already included
in complete instructions. Runtime-cost completeness/truncation flags are clean.
`rows.ndjson` equals each result array. All 96 cohort mean/min/max/total summaries
were recomputed.

Both sessions use the verified PocketIC 16.1.0 SHA256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Their copied binaries and computation-catalog receipts match. Baseline totals
are 382534288 instructions, including 293120000 heap-page instructions;
candidate totals are 371741280 instructions, including the same 293120000 heap
fees. Raw trace JSON totals are 204377541 bytes in each run; gzip totals are
23242924 and 23243324 bytes. All 192 Wire samples have identical instructions
and cycle debits across runs, not merely equal averages. All reject/prefix
sample costs and all matched page ranges/counts/fees are unchanged.

All 768 exact request digests and all 768 expected reply digests were reproduced
from the input recipes and actual artifact codecs/generated Tripwire layout.
The four startup request/reply digests also match. Every reply field agrees.
The timed compute consumer reads only length and first/middle/last; full-copy
correctness is separately supported by native all-byte SourceSpy tests and the
reviewed exact-span IC copy implementation. Copy counts in result rows are
correctly labelled source-proven expectations, not IC syscall instrumentation.
Native fixture logs report two Tripwire and one Wire test passes. The optimized
Tripwire log includes all eleven focused owned-read tests, including safe
foreign/short-span rejection and partial-error/panic cleanup. Native checks are
correctness evidence, separate from IC performance.

## Results and interpretation

Complete compute means, including heap fees:

| Body bytes | Wire, both runs | Zeroed Tripwire | Initialized-span Tripwire |
| ---: | ---: | ---: | ---: |
| 0 | 166353.125 | 166639 | 166637 |
| 32 | 328277.125 | 329392 | 329236 |
| 128 | 330191.125 | 329333 | 329081 |
| 512 | 331242.125 | 330000 | 329364 |
| 4096 | 338338.125 | 337343 | 333123 |
| 32768 | 714669.125 | 554127 | 521235 |
| 262144 | 2293421.125 | 1492879 | 1230611 |
| 1048576 | 7706526.125 | 4985743 | 3937043 |

At 1 MiB the candidate saves **1048700 complete instructions (21.034%)** versus
the zeroed version. Heap-page fees remain **2880000**. Instructions outside that
heap component fall from 2105743 to 1057043; this is a metered debit, not a
hardware CPU-instruction count. The delta is consistent with removing one
byte-charged 1048576-byte fill plus small static/control costs. Local IC source
research supports that explanation; no new detailed instruction profile was
captured to attribute every remaining instruction. The independent whole-call
measurement establishes the actual gain without a page reduction.

The candidate is 48.913% below Wire at 1 MiB. Tiny regressions remain: empty
compute is 0.171% above Wire and 32-byte compute is 0.292% above Wire. Reply
framing, Wire's encoded-request scratch boundary and allocator history are
included naturally. Tripwire's eight compute samples at each size have equal
min/max instructions despite varied content; this does not establish statistical
confidence or application throughput. Header rejection and prefix16 remain
supplementary selective-access results, separate from full-copy compute.

This evidence supports the initialized-span copy optimization for the exact
measured SDK and input path. It makes no storage-upload, Minima, upgrade,
application algorithm, full RRT, later SDK or network-memory claim. Stable upload
and same-candidate lifecycle receipts require their own audit.
