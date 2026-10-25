# Persistent Request, origin and map-result qualification

Selected for adoption after the matched heavy runs and source/lifecycle reviews.
Production is `f297780a7911b4e55a5e36f59a5cdda8da340490`, based on main
`965b61e6` with the already selected `623f8d6b` runtime. The only production
changes are Request `f24f5e05`, immutable origins `639843aa` and map-result
selection `5236ba92`. Graph pool, tracing arena, saved-wire, projection, writer,
TinyVec and HRRT experiments are absent. This does not establish complete Motoko
feature parity or a universal workload improvement.

The [receipt](qualification/persistent-request-origin-mapper-2026-10-19/receipt.json)
indexes compact raw evidence and independent audits. Large canonical Wasms and
unchanged controls stay in the shared artifact directories, pinned by hash;
controls are not reconstructed or copied into another measurement.

| Matched actual IC run | Selected 623 instructions | Combined instructions | Change | Ordinary rounds |
| --- | ---: | ---: | ---: | ---: |
| Four short, 8 canisters | 65,729,539,381 | 59,180,516,187 | −9.9636% | 20 → 19 |
| Four full, 8 canisters | 710,154,671,751 | 648,637,181,992 | −8.6625% | 149 → 130 |
| Four full, 16 canisters | 707,559,999,015 | 640,136,929,516 | −9.5290% | 116 → 104 |
| Chat, 100k users, 250 rps/subnet | 1,390,344,540,736 | 1,301,355,976,114 | −6.4005% | 129 → 129 |

Instructions include every returning entry, deferred encoding, receives,
callbacks and timer tails, with matched observer overhead. Ordinary cycle debits
fall 7.8312%, 8.6488% and 3.7199% in full8, full16 and Chat respectively. They
remain separate from instructions. Ordinary runs determine production rounds and
latency. The full8 control observer took 150 rounds versus ordinary 149; the
candidate took 130 in both. Full16 placements agree. Chat batch placement and
measured-window membership differ between ordinary and observer runs.

Full Four completes exactly 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 deliveries, 27,600 blocks and 360,000 wire frames in each arm. Workload,
settings, topology, frame bytes, ordering checks, canonical block-prefix checks
and all error/tail conditions match. Full8 p50/p95/max ordinary latency changes
75/83.4/85.8 seconds → 63.6/72.6/73.8; full16 changes 51/63.6/67.8 → 42/55.8/60.6.

Chat passes its 15 correctness checks and exactly 79,920 commits, 323,676 visits,
83,916 attempts, 157,352 frames and 9,037 evictions, with empty tails. Its fixed
load still takes 129 rounds including 9 drain rounds. Ordinary all-load mean
latency increases 778.225 → 778.5875 ms (+0.3625 ms, +0.0466%); histogram percentile
bounds are unchanged. Ordinary batches increase 111,418 → 111,466. No Chat
latency or simulated-throughput improvement is claimed.

Prepared Four Wasm shrinks 6,061,972 → 6,044,840 bytes; Chat grows 4,029,809 →
4,040,424. Aggregate management-reported logical Wasm allocation after drain
falls by 61 MiB in full8, 43 MiB in full16 and 83 MiB in Chat. Stable allocation
is unchanged. These are logical high-water lengths, not live objects, physical
residency or RSS. Management binary metrics are separate from prepared file size.

Canonical native interface generation and Wasm compilation overlap: Four takes
153.70 seconds wall (native 98.66, Wasm 152.96), Chat 61.62 seconds (28.57/60.85).
All 566/522 source inputs remain unchanged; fresh Candid equals the control.
Both checksum freshness and content fingerprints are enabled with 16 jobs.
Host run walls overlap other independent work and are not sequential speed claims.

The mechanisms preserve the original access boundaries. Task.request becomes
`Option<ValueSlot<Request>>`; preparation, exact bytes, original addresses,
reader gates, retries and lazy owned reads remain unchanged. Bytes/text keep
owned Vec/String and deep Clone. A private hint only reuses unchanged external
native bytes after opening-session, full resource identity, owner/liveness,
revision and typed extent admission. Stale/retired/reopened hints copy the owned
value; they pin nothing and never enter codecs or Native ABIs. Trusted raw
NativeBytes mutations must publish revisions even for observers held as owned
clones. Constructor/migration/custom adapters default to copying. IndirectMap
selects put/replace results inside the mutation; old-slot reads, exact owning
reference deltas, initialization and revision publication remain in place.

Focused native gates pass 121 tests. Populated SDK96 verifies all 2,568 calls,
288 intervals, outcomes, state and memory. Heap/upstream instructions are exact;
retained/stable add 18 instructions per preview and 22 per transfer/checkout
(+576/+704 for distributed32), at most +0.002968%. These tiny deterministic
regressions are preserved. Broad API1024 was prepared but never launched and is
**deferred by the user's heavy-only iteration request**.

The broad native run initially exposed an existing pre-compact assertion in the
NativeMap screen: it expected head/fallback widths 512/384 instead of current
ABI2 widths 160/32. The exact selected control reproduces the same failure.
Test-only `4002e54b` corrects that expectation; production is unchanged. The warm
repeat completed 1,072 tests across 180 result groups with 3 existing ignored
checks just before the requested stop check. It is recorded as completed, not as
an interrupted passing gate. Sparse-source preflight failures are also retained.

Actual IC lifecycle qualification passes 56 checks: Reactor15, Takt16,
ValueSlot10, partial-join10 and maximum-Request5. It includes owning aliases,
large external/fallback bytes, last detach/reattach and bounded reclamation,
late-root trap rollback, original unresolved addresses and physical handlers,
partial joins with two stored outcomes and one waiter, and changed-binary KEEP.
The old selected Cell<Request> Task layout is rejected with SchemaMismatch
before typed access; module hash/public snapshot are preserved and the old
program still operates. No legacy reader or prototype migration is added.

The maximum-Request fixture `bc94b710` uses a bounded 70,000-byte **test engine**
budget to admit 65,536 raw argument bytes plus their ordinary encoded envelope.
Production and benchmark limits are unchanged. Exact patterned bytes, key,
address and attempt survive timeout and fresh-layout KEEP; the late reply settles
the original request once. Earlier hosts used the default 64-KiB combined budget
and correctly never prepared that oversized envelope; those failed fixture runs
and an initial cleanup-method typo are retained. Value/partial actual receipts
pin their harness/server/artifacts but lack separate process-receipt files;
this provenance limit is explicit in the independent audit.

The isolated Request native screen's reproducible 64-KiB work-plus-cleanup
regression, about +6.99%, remains relevant; it is not erased by the combined
heavy wins or by correctness qualification. Wider private heads can also worsen
small-map packing. No new broad or small-workload performance run was required
after the user's heavy-only steering.

Minimal implementation handoff is `1583a688`, `512c52df`, `f297780a`; independent
test correction is `4002e54b`. Reusable maximum-request fixture commits are
`8f82d2f6` and `bc94b710`; the host runner is retained with this packet and the
Takt test directory. Source and IC reviewers found no blocker. Main integration
must preserve the exact six production blobs and the required fresh Task-layout
boundary, while reconciling current documentation.
