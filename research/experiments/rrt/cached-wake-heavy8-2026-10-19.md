# Cached Takt wake: RRT heavy result

The RRT driver from `0c34661c` passes the matched heavy Four8 gate with 0.73445%
fewer complete-message instructions and 114 → 108 ordinary rounds. The selected
import is only `rrt/crates/cdk-rsx-takt/src/driver.rs`, SHA256
`98a390510a005ab00ed0963b3cb75f57f42647df76c1387f2ed0cbf5d916ddf2`.
The HRRT driver change from the same seed is outside this adoption.

The transient driver now constructs one callback capturing a weak driver pointer
and clones that callback for subsequent steps. Targets remain callback arguments;
FIFO/deduplication, lease notifications, recovery order and physical call handling
are unchanged. The weak capture does not keep the driver alive. No persistent
layout, Wire action schema, retry byte format or benchmark setting changes.

| Metric | Qualified Wire control `5938b760` | Cached Wake `0c34661c` |
| --- | ---: | ---: |
| Whole returning-entry instructions | 548,096,775,754 | 544,071,287,525 |
| Ordinary charged cycles | 1,282,108,569,301 | 1,274,958,555,797 |
| Ordinary rounds | 114 | 108 |
| Transport batches | 2,518 | 2,593 |
| p50 / p95 / maximum latency, seconds | 53.4 / 60.6 / 63.0 | 49.2 / 57.0 / 58.8 |
| After-drain aggregate logical Wasm length, bytes | 9,168,224,256 | 9,145,417,728 |
| Ordinary artifact size, bytes | 5,291,218 | 5,292,445 |

Ordinary charged cycles fall 0.55768%; batches increase by 75. Initial logical
Wasm length is unchanged, and aggregate stable length remains 524,288 bytes.
The after-drain difference is 21.75 MiB of logical address-space length, not a
measurement of live retained allocations or resident memory. The artifact grows
by 1,227 bytes. Ordinary and observer round/batch/latency placement agree within
both arms.

All four runs complete the same 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 logical deliveries, 27,600 blocks and 360,000 offered frames. All 512 typed
canonical samples and certificate checks pass; certified tips reach 3,449 on
every canister. Reoffers, failures, traps, pending visits, transport work and
physical callback tails are zero. Callback/executor counts close. The workload
uses eight canisters, 30 arrival rounds at 1,000 requests/second, 600 ms virtual
rounds, a 500 million instruction budget, batch limit 1,024, concurrency 4,096,
1.9 MB batch bytes and 40 callback permits. The existing control artifacts and
raw results were reused by hash; no control was rebuilt.

The complete sum is the performance result. Its entry composition changes:
`reactor_turn` grows from 811 to 816 calls and costs 2.5534 billion more
instructions; `start` retains 18,000 calls and saves 5.2295 billion. Receive and
reply entries save 1.1257 and 0.2682 billion respectively. This does not isolate
the cost of creating a wake callback, nor establish a reduction in persistent
turn cost. Lower cost and changed budget yields alter where work executes and
how it batches, while the limits and completed work remain fixed.

Qualification belongs to the exact frozen `0c34661c` artifacts. That source also
contains the separately reviewed raw archive upgrade follow-up and unused codec,
market and generator cleanup. The archive upgrade path is unused by this heavy
workload, and the unrelated packages/schema cases are outside its execution path.
The later parent-constant and host-fixture fixes are separately checked,
unmeasured follow-ups; this record does not claim byte identity for a rebuilt
main artifact. Source and harness deltas are pinned in the
[receipt](qualification/cached-wake-heavy8-2026-10-19/receipt.json).

The 564 guarded inputs stay unchanged. The fresh native interface matches the
Wire control. Native compilation takes 103.64 seconds and Wasm compilation
162.55 seconds, overlapping within 163.30 seconds of canonical build wall time.
The observer preserves all 4,458 original function bodies and covers the four
actual callback slots. The reviewed host changes factor verifier preflight,
initialize that verifier for correctness helpers, and return null for an absent
detailed profile; they change no offered load, IC calls or round boundary.
The independent artifact and full-run audits are archived byte-exact beside the
receipt, along with the comparison and external raw/artifact pins.

Only heavy Four8 was run. This adds no broad SDK, API, lifecycle, Chat or heavy16
qualification. Host run times are recorded but are not a matched wall-throughput
comparison because independent team workloads overlapped. Both PIC processes
and all build workers exited; the shared source tree remains unchanged.
