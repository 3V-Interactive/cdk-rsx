# Ranked source graph pool: source review

No source blocker found in the frozen three-file prototype on selected `8b239b71`.
The [receipt](qualification/ranked-graph-pool-source-review-2026-10-19/receipt.json)
pins the exact reduced-check bytes; the author had not yet committed them at
review time. This review did not run a compiler or benchmark.

The private address proof is narrow. Only ranked sources promote, and their
targets have strictly lower ranks. No incoming reverse link or public handle
contains a pooled graph address. Traversal starts from an admitted current
source root, validates decoded children, and has no application callback or
await. Removal publishes the surviving link before reuse. The absent ninth
distinct target promotes a bounded fifteen-node tree, publishes its new root
and mode before freeing ordinary nodes, and recomputes the insertion path.
Allocator mutations reload the current source descriptor before publication.

Retired sources retain their graph controls until all graph edges are released.
The internal release keeps full source identity, owning slab/control, live-slot
and class checks; public pool operations remain active-only. Exact custody,
multiplicity, rank/cycle checks, mutation aborts and cache coherence remain.
The fresh Store format is 12, with no old-format reader.

Pooling changes cleanup work and memory geometry. A warm promoted class costs
4,352 bytes, and extra backing/control work can change intermediate retired
queues under the same budget of eight. The author's current native probe
reports 3,576 to 4,088 residual cleanup units for 128 one-fork executions, with
final retired count zero and live resources back at their initial count. Keep
those costs visible; neither intermediate metadata equality nor an IC gain is
established. The existing descriptor cache footprint assertions remain.

The author reports 119 focused native tests passing. Selection still requires
the early populated SDK screen and, if useful, actual format rejection/KEEP,
rollback, async lifecycle and matched complete-work IC gates. Host timings and
allocation reductions do not predict metered instructions or drain throughput.
