# Independent derived-index scheduler review

**PASS for the matched ordinary Heavy16 performance run.** Transient,
Engine-owned ready/call/wake indexes reduce complete instructions by **14.04%**
against the qualified ordinary `af2eb51d` control. The separate actual-IC
rollback, immediate retry, KEEP and restored-timer gate also passes. The
qualified implementation is integrated in `e4883a4f`.

Frozen source `05e7991e20e337f9bffb80f370e4d2074ae04a7a`; canonical Wasm
`266a24853df3bfdd5adecb6ac43d05628e7c1abbd2f7ac6a8b6a88813212c522`.
The 695-file source archive validates against its hashes. Relative to the af2
source, changes are Takt engine/memory/migration/index code, Fourcans wiring,
README and tests. All captured workflow JSONs, SDK/codec sources, admission code
and Reactor/controller sources are unchanged. The artifact has no diagnostic
feature. Canonical build took 235.4385s; the run took 169.36s wall time.

| Complete ordinary Heavy16 | af2 control | Derived indexes |
| --- | ---: | ---: |
| Instructions | 386,486,115,834 | 332,208,434,502 |
| Included heap-page charges | 69,843,600,000 | 67,266,080,000 |
| Remaining instruction charges | 316,642,515,834 | 264,942,354,502 |
| Complete rounds / simulated time | 64 / 38.4s | 62 / 37.2s |
| Workflow latency p50 / p95 / max | 19.8 / 27.6 / 31.2s | 17.4 / 25.2 / 29.4s |
| Peer batches | 2,396 | 2,149 |
| Fleet logical Wasm capacity | 656,867,328 B | 653,590,528 B |
| Fleet logical stable capacity | 1,048,576 B | 1,048,576 B |
| Observed cycles | 954,051,204,740 | 842,145,704,133 |

Instruction reduction is 54,277,681,332: heap charges fall 3.69%, while remaining
charges fall 16.33%. The latter are not pure CPU. Logical Wasm capacity falls
3,276,800 bytes; this is grown memory, not live payload or resident RAM.
Whole-run endpoint delivery throughput rises from 4,687.5/s to 4,838.7/s.
These are single matched runs, with different execution packing and peer-batch
counts; do not equate a function's instruction delta with isolated code cost.

Both complete 18,000 roots plus 1,200 children, 594,000 visits, 202,800 attempts,
180,000 deliveries, 360,000 accepted frames and 27,600 blocks. All 1,024 sampled
blocks and sixteen final certified tips 1724 pass. There are no rejected starts,
reoffered frames, observed errors/traps, pending workflow/transport/callback/
permit/runnable state or Store debt; saved retry bytes match. Timing, batch,
concurrency and ordinary DTS settings match the control.

The candidate's complete total is primary 332,204,326,779 plus 4,107,723 normal
tail instructions in three finished replicated entries. Its 24,318 replicated
entries include the tail; query entries are excluded and retained separately.
The [independent audit](scheduler-audit.json) checks all 43,671 raw rows across
16 archived traces, per-file/fleet primary+complete totals, hashes, sorted and
in-bounds page ranges, dirty subsets, every `80000*(access64+dirty64)` charge,
tail subtraction, work counters, closure and source/build/run receipts.
Result SHA256:
`fc6e9433db4d6d7a8d31a10fb16dc0d23f4bca8198aacd28e813dd1a4d397f8e`.

The [auditor](scheduler-audit.mjs) reuses the exact trusted trace summarizer
embedded in the run, rather than replacing the benchmark harness:

```sh
node research/experiments/2026-10-20-compute-reset/scheduler-audit.mjs \
  research/experiments/2026-10-19-page-locality/runs/rrt-derived-indexes-500m-complete \
  research/experiments/2026-10-20-compute-reset/scheduler-build
```

The build-evidence argument can point to an archived packet with its manifest,
source-before gzip and receipt; no original build worktree is required. Original
unchanged-source/binary guard results remain explicit recorded evidence.
Finished-entry tracing excludes aborted DTS attempts and scheduler-only round
accounting. Source review and native cases support the queue reconstruction,
fired-wait recovery and deadline ordering.

The corrected lifecycle fixture at `92b6d2f8` uses the identical Takt runtime
source as `05e7991e`; only the probe and its test script change. Its canonical
Wasm is `b4ccbea38ed93ceb77b1f0c683a8951e32deb70298d8461adc3036e130a1cdff`.
The [strengthened actual-IC report](scheduler-rollback-strengthened.json) passes
on pinned server `1fc9e6f5`, using an owned instance that is deleted afterward:

1. Trapping after a due-wake pop restores saved state and permits immediate retry.
2. Trapping after a ready pop permits successful retries on that same queue,
   before KEEP can reconstruct it; two work items advance Waiting to Ready,
   then evaluate Succeed.
3. Exact-artifact KEEP reconstructs a separate fired continuation and preserves
   the other wait's original future deadline.
4. The restored timer completes that future wait, with zero pending workflows,
   logical/physical calls, callback units or permits.

The [review receipt](scheduler-lifecycle-review-receipt.json) records the exact
script/report hashes, artifact identity, pinned server-file hash, unchanged
runtime comparison and 1,224 original fixture inputs checked after the run.
[Compact build evidence](scheduler-lifecycle) preserves the corrected build
receipt and original gate. The first fixture's automatic-pump interleaving is
retained there as an incomplete test. A subsequent strengthened-script assertion
initially expected two interpreter items to finish in one; its
[test-only failure](scheduler-rollback-strengthened-first.json) is preserved.
The corrected [script](scheduler-rollback-strengthened.mjs) passes without any
runtime change or Wasm rebuild. These gates test queue rollback and restoration;
they do not claim a general changed-layout Store upgrade contract.
