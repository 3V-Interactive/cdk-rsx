# PackedGraph read-path refinement, 2026-10-23

This is a focused follow-up to actual IC measurements. It preserves the mutable
fence cache, suffix writes, bottom-up bulk builder, public graph API and stable
node format. It changes only `graph/pma.rs` and `tests/graph_pma.rs` in the
`pma-refine` worktree; this evidence note lives outside that disposable tree.

## Exact sources

- Original implementation: commit
  `e7163e9daf4bf3d54814cc6ce7e5bfbb6a269551`, `graph/pma.rs` blob
  `cf69fbf97e760f3bdd4bae57b1be7a78eaf4151c`.
- Rejected read-path optimization: commit
  `3ec7291640938d504108ed7265b0bc85148875c0`; inherited unchanged by starting
  worktree commit `e37d30735af171f5e865be437bddf2f447d6f1ea`.
  Before `graph/pma.rs` blob is
  `62d1f1f38320ff89bd890487a73181aeb68124d0`; before test blob is
  `f966b320f48b0e07a5d3f67e50830627b8fc67e8`.
- Refinement commit `ca50c89a`, `graph/pma.rs` blob:
  `fc7cceb95aedc3d91f13a5b6f5f72475b80f7bec`; test blob:
  `a30f6065930c47d08619238656abdd2becbbf353`.

All paths above are under `ver1/crates/cdk-rsx-collections-minima/`.
Common `graph/mod.rs`, harnesses and integration sources were not edited.

## Why this experiment exists

The qualified normal pair in `ic-before-final-normal/result.json` and
`ic-after-final-normal/result.json` has 275 matched operation rows, including
70 PackedGraph rows. Every PackedGraph steady read row costs more in the full
optimization candidate, despite its useful mutation and population gains.
The coordinator reports regressions of 0.0188–0.991% across those read rows.

For example, skewed scalar lookup rises from 583,043.4375 to 583,366.4375
complete instructions per update: exactly 323 instructions. Distant batch32
rises from 1,213,064.75 to 1,223,366.375; hot batch32 rises from 1,053,431.5 to
1,063,767.5. Both artifacts charge 560,000 heap-page instructions in each of
these rows. Population improvements of 16.8–21.7% and the improved sparse
mutation row motivate retaining the mutation/bulk work rather than reverting
the full candidate. These are measurements of the earlier artifacts, not of
the refinement.

The original search always returned 16 two-field descent frames. The rejected
candidate extended every frame with a saved maximum and last-child flag, then
still constructed the full frame array for read-only edge lookup and neighbor
pagination. Those readers never consume a path or fence maxima. This is a
source-based cost hypothesis; the refined artifact still needs actual IC
measurement before any instruction claim.

## Focused implementation

`Search<const PATH: usize>` and `seek<const PATH: usize>` specialize the same
descent. An inline constant assertion admits only zero or `MAX_HEIGHT` path
capacity. `GraphRead::edge` and `neighbors_into` use `seek::<0>`; their search
has no frames, and a compile-time false branch excludes depth updates, cached
maximum decoding and last-child flags. Every insert and removal uses
`seek::<MAX_HEIGHT>`, so the previously proved exclusive-borrow fence cache is
preserved unchanged. The result/leaf semantics and provider calls are the same.

The selected leaf was already left in the workspace and consumed directly by
`neighbors_into`. There was no redundant leaf fetch to remove. Node bounds,
height, geometry, provider/ownership validation and continuation cycle checks
remain. The existing bulk builder, reverse permutation, revision/no-op behavior,
leaf suffix writes and sequential mutation ordering remain unchanged.

## Verification and limits

The focused patch was completed and formatted as a batch. `git diff --check`
passes. No Cargo command was run by the implementation agent; all compilation
and measurements are delegated to the sole build coordinator.

The new deep-read test constructs 16,641 edges with three labels, 133 leaves,
two directories and one root in each direction. Independent `BTreeMap` answers
cover both sides of the root, incoming/outgoing pagination, present and absent
exclusive anchors, arbitrary maximum targets, relation filters and zero output.
Exact provider assertions require three distinct node reads for a full descent,
four for a 129-edge page crossing a leaf, and one for a root-level miss; reads
must never refetch the selected leaf, write or grow storage. Existing randomized
mutation/std-oracle, bulk/mutation, fence-cache and traffic-matrix tests remain.

Native correctness and traffic comparison are pending the coordinator. Actual
IC comparison must show all read rows at or below the original implementation,
while retaining useful mutation/population/bulk behavior. Native byte counts
alone do not qualify the change.
