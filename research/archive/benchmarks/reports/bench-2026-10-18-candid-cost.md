# Candid instruction costs in the historical application comparison — 2026-10-18

Measured from the exact archived wasm32 binaries behind [the earlier application table](bench-2026-10-18-143100-app-targets.md). This is historical benchmark evidence; the current SDK remains wasm64-only. No SDK or Candid implementation changed.

Each canister was populated in earlier committed updates with 100,000 accounts, 100,000 stock records and 10,000 receipts. Each row averages 32 distinct requests from the original seeded trace, preceded by one untimed no-op. All twelve original complete-endpoint averages were reproduced exactly.

## Measured request decoding and response encoding

All counts are IC metered instructions per call, rounded to the nearest instruction. These are canister-side phases; client encoding/decoding is excluded. The percentage uses the complete endpoint measured in the same phase-instrumented execution.

| Operation | Storage | Request decode | Response encode | Combined | % of complete endpoint |
|---|---|---:|---:|---:|---:|
| Transfer | RSX retained | 18,637 | 71,303 | 89,941 | 5.22% |
| Transfer | RSX stable | 15,912 | 65,926 | 81,838 | 3.91% |
| Transfer | Ordinary heap | 2,192,313 | 4,488,989 | 6,681,301 | 84.77% |
| Transfer | Upstream stable | 93,162 | 52,452 | 145,614 | 5.85% |
| Three-item checkout | RSX retained | 33,402 | 71,739 | 105,141 | 4.56% |
| Three-item checkout | RSX stable | 28,187 | 66,155 | 94,341 | 3.10% |
| Three-item checkout | Ordinary heap | 2,876,044 | 3,284,417 | 6,160,460 | 74.65% |
| Three-item checkout | Upstream stable | 104,222 | 52,825 | 157,047 | 4.30% |
| Preview | RSX retained | 33,132 | 51,337 | 84,469 | 5.34% |
| Preview | RSX stable | 31,510 | 51,460 | 82,970 | 11.09% |
| Preview | Ordinary heap | 3,773,765 | 2,010,610 | 5,784,375 | 79.95% |
| Preview | Upstream stable | 104,374 | 39,812 | 144,186 | 5.34% |

## What these costs mean

The heap control receives the same logical requests and produces the same logical responses. Its stored maps are not serialized through Candid. Candid decoding and encoding allocate temporary objects and buffers; costs incurred inside those phases include allocator work and IC memory-access tracking. Thus the large heap percentages locate the expensive execution intervals, but do not establish that the codec itself performs millions of instructions of parsing or byte conversion. This experiment does not separate allocator work from tracking charges.

The frozen RSX controls use the same ordinary runtime allocator. Only the heap control places its 210,000 application entries in ordinary `BTreeMap` nodes alongside Candid temporaries; retained and stable collections use separate Store-managed storage. Allocating/freeing temporaries can touch block headers and neighboring free-list links whose addresses depend on that population history. The allocator uses bitmap-selected bins, not a scan over every stored entry. This is a source-supported candidate mechanism, not a measured allocator-versus-tracking decomposition. Transfer requests contain only four `u64` values and return a small variant; the stored maps are never part of that Candid payload.

Re-encoding the recorded values and declared types gives the following small wire sizes (local reconstruction, not a packet capture):

| Operation | Request bytes | Response bytes |
|---|---:|---:|
| Transfer | 42 | 74 |
| Three-item checkout | 52 | 74 |
| Preview | 52 | 75–83 |

The [allocation-path review](../../../experiments/2026-10-18-candid-cost/allocation-path.md) traces the shared allocator and separates source facts from the remaining cost attribution.

The measured core spans deserializer/serializer construction through successful internal destruction. It excludes caller-side configuration, input-buffer acquisition and disposal, reply syscalls and output-buffer disposal, business logic, and executor cleanup. Input acquisition and reply are reported separately in the detailed report; the remaining instructions are unclassified, not all business logic.

The new phase probes increase the observed complete-endpoint counter by exactly 1,914 instructions per call in every row. Some probe validation and recording follows the final counter read, so this observed increase is not the exact cost of all instrumentation. The percentage denominator includes the observed increase; no estimated subtraction is applied. Both the original whole observer and phase observer have small probe/basic-block metering overhead.

## Validation and limits

Three execution variants—original, whole-observed, and phase-observed—were run for all four controls: 1,152 business calls in total. All outcomes, affected state, and observed memory matched. Each phase executed exactly once per measured call; every reported whole baseline matches all three historical trials. Source/artifact hashes and original function-body reconstruction were checked independently.

This is one new trial per trace and one fixed population history. The preview trace includes four missing-stock responses. These results do not establish universal Candid costs or current wasm64 performance.

- [Detailed counters, phase boundaries and instrumentation overhead](../../../experiments/2026-10-18-candid-cost/report.md).
- [Machine-readable summary](../../../experiments/2026-10-18-candid-cost/summary.json) and [compressed raw evidence](../../../experiments/2026-10-18-candid-cost/results.json.gz).
- [IC and independent evidence review](../../../experiments/2026-10-18-candid-cost/ic-review.md).
