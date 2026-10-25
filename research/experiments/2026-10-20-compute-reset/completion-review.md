# Independent addressed-completion coalescing review

**PASS for ordinary Heavy16 and actual-IC completion rollback/lifecycle.**
Coalescing one authenticated completion's lookup, payload lifting and final node
publication reduces complete instructions **6.07%** from the qualified scheduler
runtime. Combined instructions are **19.26% below original af2**. Source review,
native cases and the actual fixture support integration; no independent blocker
was found. Integrated as `a356adfa`, with production Takt/Reactor source identical
to the measured `b0c6aa72`. The performance result is for the ordinary artifact,
not the probe.

Frozen source `b0c6aa7222da523b003d456d281ea6b7de35133d`; canonical Wasm
`991e1f76990c1ebb4549922874a766b00e7def382784883d6331c114c3d2a6ca`.
Its source snapshot has 694 files. Relative to scheduler `05e7991e`, the captured
changes are exactly Reactor's mailbox mapper and README, Takt engine/types and
addressed-completion tests. Graphs, ordinary controller, SDK, admission settings
and codecs match. The auditor pins the two intentional Reactor changes by their
reviewed hashes; it does not call the entire Reactor unchanged. There is no
diagnostic feature. Canonical application build takes 235.7026s; run takes 175.7631s.

| Complete ordinary Heavy16 | af2 control | Scheduler | Scheduler + completion |
| --- | ---: | ---: | ---: |
| Instructions | 386,486,115,834 | 332,208,434,502 | 312,051,604,022 |
| Included heap-page charges | 69,843,600,000 | 67,266,080,000 | 66,030,640,000 |
| Remaining instruction charges | 316,642,515,834 | 264,942,354,502 | 246,020,964,022 |
| Complete rounds / simulated time | 64 / 38.4s | 62 / 37.2s | 62 / 37.2s |
| Workflow latency p50 / p95 / max | 19.8 / 27.6 / 31.2s | 17.4 / 25.2 / 29.4s | 16.2 / 24.0 / 29.4s |
| Peer batches | 2,396 | 2,149 | 2,089 |
| Fleet logical Wasm capacity | 656,867,328 B | 653,590,528 B | 642,187,264 B |
| Fleet logical stable capacity | 1,048,576 B | 1,048,576 B | 1,048,576 B |

The immediate reduction is 20,156,830,480 instructions: heap charges fall 1.84%
and remaining charges fall 7.14%. The latter still include runtime, system API,
copying and allocation costs, not pure CPU. Grown Wasm capacity falls 11,403,264
bytes. These are single matched runs; different message packing and batch counts
prevent treating the whole-entry delta as an isolated helper's cost.

The [independent audit](completion-audit.json) validates 43,531 raw rows, 24,176
finished replicated entries, all source/build/run receipts and trace hashes,
per-file/fleet primary and complete totals, ranges, dirty subsets, each
`80000*(access64+dirty64)` charge and tail subtraction. The ordinary tail adds
2,907,160 instructions in three entries. Exactly 19,200 workflows, 594,000 visits,
202,800 attempts, 180,000 deliveries, 360,000 accepted frames and 27,600 blocks
complete. All 1,024 sampled blocks and sixteen certified tips 1724 pass. Retry
bytes match; there are no rejected starts, reoffered frames, observed errors/traps
or pending workflow/transport/callback/permit/runnable state or Store debt.
Result SHA256:
`0195766d019c5caa76ec156f8414ed20147a24e5e9038b96607635a5bf7fa5cb`.

The source keeps the result mailbox visible while the synchronous reply mapper
runs, using owned bytes with no Store borrow held across the mapper. It retires
that exact mailbox only after mapping succeeds. Address, key, attempt, workflow
version/signature and task state are checked before mapping. A late negative may
remain unable to resolve uncertainty, while its validated completed address is
still retired, as before. The final node and progress are published once. Reply
mappers follow the existing non-reentrant interpreter callback contract; the
new trait documentation makes that constraint explicit.

The [actual-IC report](completion-lifecycle/actual-ic.json) passes five cases on
Wasm `af7c6e6554e332d037dc7d6ae3b5ee0c289b1ffe31d5244cee875d2180b29e9c`:

1. A stale attempt leaves the completed mailbox and exact Calling visit untouched.
2. The mapper observes the original mailbox, then traps; IC rollback restores the
   mailbox, Calling phase, absolute deadline, key, address, request and accounting.
3. Retrying that same mailbox before upgrade succeeds once, consumes once and
   drains; duplicate capture returns false without another request.
4. Logical timeout preserves the unresolved Reactor address, saved request and
   uncertainty; explicit retry returns Pending and cannot launch a replacement.
5. Same-artifact KEEP preserves that unresolved identity; its original delayed
   inbox reply later succeeds and settles exactly once.

The [independent fixture receipt](completion-lifecycle/review-receipt.json) checks
the report/script/build/Wasm/Wire identities and all 898 original source inputs.
Only the host script differs from the original fixture build: it corrects a
millisecond time advance and waits through the saved inbox retry backoff. Both
failed script attempts are archived. Takt and Reactor runtime source is identical
between performance `b0c6aa72`, fixture build `bde237be` and final script
`7dc29a4e`; no runtime rebuild was needed for those corrections. The consumer is
deliberately manual in this probe, with ordinary Reactor transport and explicit
recovery at KEEP. The [exact script](completion-lifecycle/completion-rollback.mjs)
is archived. The gate does not claim arbitrary-input equivalence or a new physical
request identity/transport policy.

Replay the performance audit from the [compact build archive](completion-build):

```sh
node research/experiments/2026-10-20-compute-reset/scheduler-audit.mjs \
  research/experiments/2026-10-19-page-locality/runs/rrt-completion-coalesced-500m-complete \
  research/experiments/2026-10-20-compute-reset/completion-build
```

As for the region serial build, the old unused parallel coordinator is omitted
from the original source inventory; its unchanged exact content is separately
archived and explicitly checked. Finished-entry tracing omits aborted DTS attempts
and scheduler-only round accounting. Common pinned server is `1fc9e6f5`.
