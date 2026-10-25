# Terminal node ownership: negative short IC screen

The status-owned node-map candidate is **not selected**. It saves 0.28145% whole
returning-entry instructions in the matched short workload, while requiring
19 drain rounds against the selected trim control's 18. The native mechanism
win does not justify this private layout change. No full performance or actual
lifecycle/KEEP gate was run for this candidate.

The control is `87e836c42a64d11b16ab4bc604e124b378662d75`, the selected trimmed
NativeMap-head runtime. Candidate logic is `13a5bb78`, with exact native-tested
formatter bytes frozen separately as `65afd0b4`. Source `59dc7a7f` imports the
same reviewed parallel canonical builder used by the control (`ccfa6430`);
there is no descriptor-cache change. [The native report](takt-terminal-nodes-native-2026-10-19.md)
records the representation, ownership audit, 52 focused tests, 40 fresh native
processes and mixed parallel allocation result.

The new canonical build generates `root::candid()` afresh and compiles raw Wasm
in parallel using separate, exclusively owned targets. Both stages pass with
`fresh=false` for the application and both checksum-freshness flags enabled.
Native interface generation takes 268.511 s, raw Wasm 347.107 s, and the complete
canonical pipeline 347.827 s. All 523 guarded source/build inputs remain
unchanged. Fresh Candid equals the control byte for byte. Canonical transformation,
inspection, Candid validation and the six-file completion marker all pass.
Both compiler workers are reaped before the shared targets are released.

The ordinary and observer runs each use a fresh PocketIC 16 instance, populated
from the newly built candidate. No saved state crosses the incompatible private
Native layouts. The unchanged heavy workload uses eight canisters, three arrival
rounds at 1,000 requests/s, 600 ms rounds, 500M instruction budget, concurrency
4,096, batches of 1,024, 1,900,000 byte batches and 40 callback units.

| Metric | Trim control | Status-owned candidate |
| --- | ---: | ---: |
| Returning-entry instructions | 100,180,282,363 | 99,898,326,611 |
| Returning entries | 3,258 | 3,259 |
| Ordinary cycle debits | 224,321,603,552 | 223,761,806,592 |
| Feed plus drain rounds | 18 | 19 |
| Physical batches | 503 | 500 |
| Admission latency p50 / p95 | 7.2 / 8.4 s | 7.2 / 8.4 s |
| Maximum admission latency | 9.0 s | 9.6 s |

Every run completes 1,800 root and 120 child workflows, 59,400 workflow steps,
18,000 endpoint messages, 2,760 dispatches and 36,000 wire items. Traps,
rejections, failed work, pending visits, event waits, transport queues, physical
calls and scheduler permits/tails all drain to zero. Ordinary and observer
rounds, batches and latency distributions match exactly for each runtime.
The independent entry totals are recomputed from all observer rows, and the
reply/reject callback closure is checked. This is a small scheduling screen,
not proof of full workload or unsupported rich-history/inspection parity.

The independent IC audit passes: it verifies all 523 current source hashes,
six canonical output hashes, four raw result hashes, configuration equality,
20,280 attempts, complete work/tails and endpoint/callback instruction sums.
It reproduces the scheduling/latency regression and supports withholding full
and lifecycle gates. Its receipt is included in the evidence packet.

The observer preserves every original function body and changes only its
documented measurement scaffolding/query. Counter0 totals include complete
returning update/timer/callback work plus small matched observer overhead;
trapped attempts would roll back their counters. Ordinary cycle debits improve
0.24955% and remain a separate metric. Neither cycle debits nor native host
timings are presented as instruction counts. Build time is separate from
roughly 16-second short-screen process execution time.

[The IC evidence receipt](experiments/native-head-engine/evidence/status-nodes-ic/receipt.json)
indexes both raw candidate runs, both reused control runs, canonical source and
Cargo provenance, the comparison/audit recipe and observer checks. The final
Wasm binaries remain in the ignored immutable artifact directories and are
identified by hash; they are not duplicated into the evidence packet. The
canonical ordinary Wasm hash is
`98ba1157a3357172318bdb38a1e0f912da1627d5d295c4831db74ce968364831`.
This evidence retains the rejected experiment for research and does not change
the selected runtime or promise cross-layout KEEP compatibility.
