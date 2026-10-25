# Independent diagnostic review

Approved by `/root/compact_review/round2_profile_review`, with a separate collector-safety audit and raw numerical audit. This record was transcribed by the profiling owner from the reviewer's final approval. The reviewer performed no edits or builds. The IC interpretation was separately reviewed by `/root/ic_target`; allocator relocation formulas were supplied and reviewed by `/root/compact_store`.

The approved narrative is `research/2026-10-17-round2-store-profiling.md`, SHA-256 `be718cbe628787ac14de27c4573d451019db46bc0542a4213be71905117f8ccf`.

| Reviewed artifact | SHA-256 |
|---|---|
| source-manifest.json | `78bc2e4012d916086ac06d8c78f5fc45fe8b64488c752fdc1b8323827845f79e` |
| source-inputs.tar.gz | `347882e1c9b288f3355151f0fee9d1fda768206c3807117f3edd7e2537a8c04d` |
| execution.json | `7a1f489b3a12db2e232299cdd9fbad581c5177f1ebcc3ea6a9dbf123f9bcc07d` |
| results.json | `1953bf1c50d83b750dd6cf4e9d701c833fa58ade440fd8307c07c2b103bcfbbb` |
| report/derive.py | `e5ee7eadcb3670cde99e63652b751836ceca9757ddb83c66c47cf3b47966fae7` |

All 225 live and archived source inputs match. Reversing the Store, collection, binding and Actor instrumentation recovers committed `d8635bf` exactly. The only prebuild-to-final input change is Cargo.lock adding the local RTree fixture; external dependency versions are unchanged. All 106 unique compiler-local dependencies from ten dep-info files belong to the frozen manifest.

The phase collector ends global-state borrows before allocating output. Runtime allocator hooks touch separate phase state, not the trace collector; callbacks run after collector borrows end. Fixed buffers are reserved and prepared in both controls and profiles. The depth and event limits fail closed in the runner. The previous collector aliasing defect is absent.

All ten executed Wasms, runner and PocketIC server hashes remain unchanged before/after execution. The owned driver/server processes are gone and the owned temporary directory is removed.

The 117 samples cover 13 workload/placement combinations, three modes and three exact full-data repetitions. All 78 diagnostic calls have clean collector status; all 39 enabled profile ledgers reconcile exactly. The 2,868 phase CSV records match raw results. There are 27 traced calls, 2,454 events total and 818 first-trial events; maximum depth is 16 and maximum event count per call is 160.

All 117 requests and outputs match the corresponding accepted 005041 cases and trials. All 234 before/after memory snapshots match in every common field, including Wasm/stable capacity and collection state/counters. The diagnostic omits the redundant total_capacity_bytes field; deriving it as Wasm plus stable capacity matches all baseline totals. This does not assert equality of memory traffic, dirty pages or peak transient memory.

The separate post-run helper is approved. It emits 27 enabled-trace footprint rows and omits disabled tracing from that presentation. Zeros in the older frozen analyzer's disabled-trace output mean no observations, never zero accessed pages.

The numerical tables, operation counts, ordered offsets, phase names and links in the report pass review. The largest observed instrumentation inflation is 109.198553% (505,188,846 instructions) for the retained full scan. All phase costs are gross diagnostic attribution, not production cost shares. The IC first-access explanation and allocator candidate geometry remain distinct from measured candidate performance.
