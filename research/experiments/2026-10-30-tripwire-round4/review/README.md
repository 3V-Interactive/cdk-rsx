# Round 4 independent IC review

The [final factual signoff](final-signoff.md) supports root's balanced selection
of `b4cc74d1`: all six complete audits and the selected image's 20 actual IC
checks pass. [Compiler-class review](compiler-class-review.json) records the
automatic LZ4 dependency-class change with zero aliases; the upgrade scope is
fresh installation and current-image drained KEEP in the selected class.

The [baseline certificate recheck](baseline-certificate-recheck.json) passes.
It independently rehashes all 24 outer-manifest artifact outputs, all 999
archived source payloads, the retained raw-audit/result identities, and the
frozen PocketIC binary and explain document. It reuses the preserved Round 3
full raw audit rather than rereading its indexed trace shards. No Cargo build,
server, canister call or benchmark was run by this reviewer. Writes are confined
to this Round 4 review directory.

The baseline is installed Wasm `12f01f912ba783fd001a8644b2d5a657cdf496f911b3d869cd8f24f5cf842e7a`
(3,659,913 bytes), raw Wasm `b10e6927ffa96f8df60f3caf8f63bfaffccba1852d3c7f08d05e2c7d9fcdb395`
(3,548,892 bytes), measured factory source `4851c084`, SDK `d0e53afc`.
Its complete ledger is 81,740,424,932 replicated instructions, including
42,200,160,000 page instructions, and 343,267,008,864 cycles. Exact work remains
19,200 workflows, 594,000 steps, 180,000 endpoint deliveries, 360,000 frames and
1,024 verified canonical blocks. Peer calls/charged bytes are 2,428/23,367,143;
self calls are 856. Complete simulated time is 29,400 ms; root p50/p95/max is
4,800/12,600/19,800 ms. Grown heap is 269,484,032 bytes; stable memory is zero.

The review context is factory `bb17d953` / SDK `d0e53afc`. Unrelated main-tree
modifications are preserved. Current neighboring IC HEAD is `49a94778` with a
modified working tree. All 13 files in the previous time-source proof still
match their saved hashes. That source is not asserted to have built frozen
PocketIC `6a9a75ad`.

The frozen binary's saved explain (`bc0db6fd`) confirms `time` costs 500 I,
`performance_counter` costs 200 I, and `call_data_append` costs 500 + 50 I per
argument byte. Captured Normal/Application/13-node tariffs charge 2 cycles per
Wasm64 instruction, 5,000,000 cycles per physical execution, 260,000 cycles per
request pair and 1,000 cycles per transmitted request/reply byte. Request bytes
include the UTF-8 method name. Page costs are already included in complete I.

For unchanged physical entries, calls, ingress and reply bytes, a candidate's
cycle delta must reconcile as `2 * delta_I + 1000 * delta_request_bytes`.
The instruction delta already includes append charges: do not add those twice.
Compression is not presumed faster from byte savings alone. CPU, additional
append bases, scratch placement and retained ownership can erase the savings;
the selection gate requires both instructions and cycles, plus exact work,
latency, grown memory and approximately stable installed Wasm size.

Current IC source returns stored `ApiType` time from `ic0_time`; update/task,
response and cleanup continuations retain the original execution timestamp
across DTS. Cleanup uses the response's original timestamp, independently of
the request's call-context creation time. The published
[IC System time contract](https://legacy.internetcomputer.org/docs/references/ic-interface-spec#system-time),
read on 2026-10-30, also guarantees constant time within an entry-point
invocation. These support lazy reuse inside one synchronous
`Controller::run_turn`; they do not authorize an SDK global or logical-method
cache. Scheduler callers must retain the injectable changing `FnMut` clock,
and progressing instruction-budget counters remain live. A fresh closure per
turn cannot cross an await, later callback, cleanup execution or upgrade.

Metadata and compression candidates change the positional peer contract and
require matching fresh installations. Preserve full mixed/empty/arbitrary
values and arbitrary payload bytes, original frame selection/order, exact
saved retry identities, authenticated producers, subscriptions and waiting
visits. Authenticate and bound compressed input/output before heavy work;
keep temporary decoding on the heap and retain only the accepted packet chunks
under the existing ownership/admission rules. No registry, domain narrowing,
compatibility decoder or workload reduction is acceptable.

The [fresh control source comparison](control-source-vs-measured-archive.json)
matches all 999 measured source-closure files. Its installed artifact is
`b99e32e8d6cd6c5a107400cc1f44fe322766b1d98dd1ac99c0f9bb5dbb4d3467`
(3,659,917 bytes). Its [exact section comparison](fresh-control-section-comparison.json)
shows changed function, element, code, data and name section hashes, so source
equality alone was not used as performance evidence. The fresh
[complete raw audit](control-raw-audit.json) independently rereads all 1,648
indexed shards and 44,252 execution rows, with no failure, truncation or cycle
residual. Its [comparison with the preserved result](fresh-control-vs-preserved-comparison.json)
matches instructions, pages, cycles, exact work, request/reply bytes, calls,
latency and grown memory exactly.

The [complete capture availability check](control-captured-api-availability.json)
finds no instruction-profile records or per-name System API counters in any of
those shards. `time`, `performance_counter` and `call_data_append` invocation and
cost totals are unavailable, not zero. Do not infer those counts from aggregate
instruction or tariff deltas.

Frozen [clock source/native review](clock-source-review.json) passes at
`5802b666` / SDK `d0e53afc`. Frozen
[metadata final source/native review](metadata-final-source-review.json) passes
at `3f71c504` / the same SDK; its preserved first compile-only inference failure
and two-line type-annotation fix remain visible. Compression's
[primary dependency source review](compression-dependency-source-review.json)
passes independently against the downloaded crate checksum. Canonical artifacts,
actual IC lifecycle/callback checks and candidate Heavy measurements remain
separate gates.

The frozen [compression source/native review](compression-source-review.json)
passes at `82128a67` / SDK `d0e53afc`, including independent rehashing of all
2,312 materialized frozen source records and the recorded test logs. The
[actual shared Cargo registry check](compression-registry-source-review.json)
also matches all 19 archive files against the checksum-verified primary crate.
The [optional fast-encode review](compression-fast-encode-source-review.json)
finds no source blocker for an independently qualified experiment through the
crate's public initialized-Vec API, with safe decoding retained. It records the
`shrink_to_fit` and heap-table costs and makes no performance claim. That encoder
variant was not selected; the measured workspace keeps safe encoding/decoding.

The [clock plus envelope source composition](combined-envelope-source-review.json)
passes at `485c80a0`. Stable patch identities match both reviewed component
patches in both directions, with no extra merge logic or common-route mode.
Its combined native, canonical, lifecycle and measurement gates remain separate.
Their recorded results and the final workspace result are summarized in the
[final signoff](final-signoff.md); the earlier source-only reviews retain their
original gate scopes.

[The result table](result-table.md) and [selection input](selection-input.json)
use the fresh Round 4 control. Candidate rows are added only after independent
raw audits and callback-role comparisons complete. Their generator is
[`summarize-selection.py`](summarize-selection.py); the preserved raw-audit and
comparison scripts are copied into this new directory unchanged.
