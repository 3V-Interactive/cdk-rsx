# Upgrade candidate peer review

Read-only source review of `596d856d2e5dce8ca30a6a0149582769acc63506`
and qualification record `ba69e2e522b8a6bfb76ed3a9f8b70e48b623f3f0`.
The consuming note is from `ac62965e85bda1489bdcf45eb36677448286c641`.
No builds, tests or upgrade-worktree edits were performed for this review.
Lifetime implementation commit `95bb739` remains unchanged.

No correctness blocker was found in the reviewed change. This approves the
source-level ordering and ownership argument below, subject to the independent
IC correctness and performance gates. It does not qualify a different leaf
density or claim measured instruction or memory improvements.

## Publication, replay and references

- `upgrade/tasks.rs:30–46` opens the session after the saved active cursor,
  runs copying, calls `C::finish`, then either validates/frees the frame or saves
  its continuation. The persisted target prefix therefore precedes the saved
  continuation on every successful bounded return. A failure during either
  publication traps that Store write; no partial return or savepoint is exposed.
- An active parent is reread separately by durable cursor with `Entry=None`.
  Its saved declaration operations and encoded converted value are checked
  before resuming children. The newly opened scan excludes that cursor, so
  completing the parent neither skips the following entry nor inserts the parent
  twice. Previously charged parents are not charged again on replay.
- `finish_entry` advances each completed child index, inserts the parent only
  after all its children finish, then releases active operation/value blocks.
  A still-active child's own session flushes before its parent frame saves.
  Earlier completed scalar entries in the same session flush with that prefix.
- `SortedBuilder::push` retains the new entry's complete key/value reference
  occurrences. Resaving old leaf entries does not retain them again. Its cached
  metadata changes only root/length/group fields; `set_meta` uses the current
  descriptor revision and preserves the descriptor's ownership/edge state.
  `MigrationWrite` tracks newly born resources, and `Job::capture` pins them
  before scope finalization. Delaying the parent leaf's flush therefore does not
  leave a newly created child unprotected at a committed boundary.
- Alias lookup still produces one compatible replacement and one owning task
  for each source identity. Reused aliases do not open a second builder for the
  same target. Target entry retains happen before later source retirement;
  sources remain unchanged until activation. The frozen source cursor can
  therefore keep exact payload addresses within a session without a per-entry
  revision test. Metadata-only incoming reference changes do not invalidate
  those payload addresses.

## Tree completion and later mutations

For the committed dense builder, let `c` be compiled leaf capacity,
`L=max(1,ceil(n/c))`, `q=floor(n/L)`, and `r=n mod L`. The first `r` leaves receive
`q+1` entries and the rest receive `q`. For a multiple-leaf tree this stays
between the ordinary minimum `floor(c/2)` and `c`; a single root leaf has no
nonroot minimum. `meta.len - current_leaf.len()` selects the same planned leaf
after reopen. Only the private unfinished right leaf may temporarily be below
minimum. Cardinality validation precedes activation.

Branch overflow uses the existing split at `c_branch+1` separators. Both halves
meet `floor(c_branch/2)`. The right spine keeps only the new right half; existing
parent links still name the saved left half, and promotion installs the new
right child. Root creation preserves leaf/branch shape tags. The current leaf
is initialized before a successful `finish` returns, including when an earlier
leaf already links to it. Leaf `next` links and promoted separators use the next
leaf's first key. No completion-only representation or ordinary-operation
fallback is needed afterward.

The recorded builder tests exercise variable/fixed keys, both placements,
reopen boundaries, topology minima and subsequent insert/overwrite/delete/root
collapse. I inspected their assertions, but did not rerun them. The committed
code adds no checks to ordinary Map operations. Dense initial occupancy can
still make later inserts split more often, so unchanged operation code is not
evidence of unchanged post-upgrade cost.

During review the upgrade worktree acquired an uncommitted three-quarter leaf
fill experiment in `leaf_limit`; the rest of the reviewed files matched the
committed candidate. This report's formal source pin and recorded tests are for
the committed dense builder. A selected density variant needs its own pinned
qualification and matched measurement.

## Budgets and overhead limits

`WorkBudget::new` stays strict. Only the actor installer constructs the internal
first-item allowance. An oversized first item consumes its item and saturates
remaining bytes to zero; a subsequent positive-size item cannot use that
allowance again in the same turn. Resuming an entered parent does not recharge
it, leaving the following turn's first allowance available to a nested child.
The new Stack tests directly cover the flat 80,052-byte item and strict staged
rejection. Nested oversized progress is supported by the reviewed shared-budget
control flow, rather than a newly executed nested-large-item test here.

The extra session setup, source seek, target right-spine load and bounded flush
occur during conversion. `next` can decode a bounded leaf's keys before the
next value is admitted, but value decoding/conversion follows its static
cursor+old+new charge. These are logical codec bounds, not a heap or instruction
budget. Ancestor replay still rereads source values and reconstructs converters;
the patch removes completed-entry continuation writes without claiming to
remove that existing cost. No whole-map gather, ordinary per-field revision
check, ownership scan, journal or runtime collection registry was introduced.

Performance acceptance still requires total installation prefix cost and
isolated post-upgrade ordinary operations on the actual selected artifact,
including inserts that expose density/headroom tradeoffs. Peak allocation and
backing extent also remain measurement questions.

## Consuming reuse decision

The consuming note correctly identifies two independent obstacles: replay and
later converters may read arbitrary source prefixes, and a future alias may
adopt bytes that consumption would already have destroyed. A pure entry mapper
alone proves neither source-read independence nor graph-wide exclusivity.
Resource-owned groups, allocation lists, incarnations and reference ledgers
also prevent merely repointing existing source blocks into a target.

The proposed single directly attached, reference-free Map experiment is
feasible as a separate atomic installation kernel: call the outer converter
once, restrict later reads, capture each next leaf before freeing the current
one, use normal free/trim/allocate ownership transitions, and inject traps after
early/middle/late destruction on the actual target. A numeric inbound count is
adequate only with that exact fixture's known sole root attachment and excluded
aliases; it is not a general consuming capability.

Deferring implementation until the non-consuming bulk path passes its gate is
appropriate. No measured peak-memory bottleneck relative to the selected bulk
layout has been established here. A small experiment remains worthwhile if
that measurement supplies a reason; it must not silently replace staged
unchanged-source/abort semantics or imply unbounded IC installation capacity.
