# Rejected Hylix singleton node records — 22 October 2026

The inline singleton NodeTable candidate is **rejected**. Its complete matched
60-root screen costs 1,436,639,547 instructions versus 1,371,401,158 for the exact
qualified Hylix control: **+65,238,389 (+4.757%)**. The implementation remains in
experiment commit `6f9b6bac`; none of its source belongs in Main.
The [candidate patch](candidate.patch) preserves the implementation independently
of the disposable worktree.

The candidate keeps a one-node execution's row in its shared NodeTable record,
spills fanout into a sorted stable vector and moves back inline when only one
node remains. Full sparse IDs, ordering, sharing, explicit retirement, borrow
loans and callback boundaries remain intact. Nyxus and the shared SDK are
unchanged. This replaces the fresh development layout, without an old-format
reader or migration.

| Complete diagnostic screen | Qualified control | Inline candidate |
| --- | ---: | ---: |
| Replicated instructions, including normal maintenance | 1,371,401,158 | 1,436,639,547 |
| Heap tracking fees, included above | 404,560,000 | 402,800,000 |
| Completion rounds | 13 | 13 |
| Workflow latency p50 / p95 / max | 2.4 / 6.6 / 6.6 s | 2.4 / 6.6 / 6.6 s |
| Fleet grown heap / stable capacity | 67,371,008 / 2,359,296 B | 67,371,008 / 2,359,296 B |
| Fresh ingress calls / total instructions | 60 / 64,293,776 | 60 / 64,293,776 |

Both runs complete 60 roots and four children, 1,980 visits, 676 task attempts,
600 endpoint deliveries, 1,200 frames, 92 blocks and 80 physical calls. All four
certified tips reach 22. There are no rejects, traps or execution errors. Every
individual ingress instruction sample matches. Processing timer executors cost
839,071,102 → 906,032,674 instructions, despite lower heap fees; callback and
receive costs improve slightly. The larger fixed record must also be read and
encoded in fanout and empty states. That is a source-based explanation of the
regression, not an instruction-profile attribution of its exact delta.

The existing benchmark harness runs four canisters with one arrival round at
100 roots/s, normal 600 ms rounds, the unchanged weighted heavy graphs, 1,024
batch items, 1,900,000 batch bytes, a 500M cooperative budget, concurrency 4,096
and 40 callbacks. It verifies exact work, typed block bytes, certificates and
normal maintenance. The paired launcher checks all artifact/source hashes before
and after each run. An independent audit recomputes every completed trace,
compressed/raw hash and heap fee. This is a diagnostic screen, **not Heavy16**;
the negative result did not justify another full Heavy16 run.

The candidate passes 188 native RRts checks and all five composed actual-Wasm
lifecycle gates: populated drained KEEP, preserved history/replay/counters,
fresh work afterward, pending-work upgrade rejection preserving the exact
snapshot, and continuation followed by drained KEEP. The rollback observation is
the actual pre-upgrade/installation failure, not a new ordinary-update trap
fixture. These gates use the same candidate artifact on a fresh layout; they do
not claim migration from the old NodeTable representation or unresolved remote
work support. Public Wire contracts match exactly.

The control Wasm is `bd0064ee9be015333cb684dbe51a81d090d9cc23646392e097101227c63e66d0`;
the candidate is `f1c8ac137a2f2a6a508358348cb18792e2fd1d3eab54500c903fd0fd651988f1`.
Both use PocketIC `2e1dae35…`. A documentation-only stale input in the control
manifest is relocated to its exact canonical source-capsule bytes. Original
artifacts and their executable bytes are untouched; the relocation receipt is
preserved.

The earlier bounded control profile records one 181,160,524-instruction
processing execution: 130,719,922 static, 32,297,999 bulk, 5,239,657 other API,
2,182,946 stable API/copy, 6,400,000 heap tracking and 4,320,000 stable tracking.
Its ledger reconciles with zero adjustment or unexplained cost. Arena lookup,
copying, allocation and row codecs rank highly. This one drainage window does
not attribute the complete 370.69B-versus-93.13B Heavy16 gap. Physical stack and
runtime origin tables are partial; an unprofiled matching window was not run.

The existing 4 KiB / 256-segment byte-cache policy remains unchanged. A wholly
untouched logical stable range can use the direct first-read helper; its heap
destination still pays copying and tracking costs. A repeated source range may
use mapped stable memory, whose region fees are paid once per physical execution.
Larger buffering requires an actual avoided-work counterfactual. Typed row
staging would also have to integrate retirement, coherent publication, loan
exclusion and teardown; broad guards cannot span application callbacks. The
[IC source review](ic-source-review.json) distinguishes current read-only source
inspection from the qualified binary and recorded ledgers.

[The compact result](result.json), [screen comparison](screen-comparison.json),
[paired source guards](screen-pair-receipt.json), [native gate](native-tests.json),
[artifact/lifecycle gate](artifact-lifecycle.json),
[control reuse receipt](baseline-artifact-rehost.json) and
[qualified original controls](qualified-controls.json) preserve the decision.
Full artifacts, exact raw traces, scripts, logs and canonical source capsules
remain outside the disposable worktree under
`playground/rrt-engine-20261022/hylix-rounds/`; a second compact evidence copy is
under `playground/rrt-engine-20261022/experiment/hylix-rounds/`.

The separate [Minima and HotRoot peer review](peer-review-minima-hotroot.json)
finds no ownership, retirement, reopen, source-contract or shutdown blocker in
the frozen candidate sources. It pins 16 source blobs and checks the exact
history-probe, HotRoot and hybrid artifact hashes against their existing actual
lifecycle receipts. This source review makes no performance recommendation and
does not qualify a later scheduler-plus-HotRoot build.
