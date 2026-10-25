# Independent flat consuming-Map physical review

Read frozen source `6c8f999` from the driver worktree at research-only descendant
`1b18f15e62a9489d2da1af01fd0401650687fda2`, 2026-10-18. No SDK edits or builds
were performed. Map adapter SHA256 is
`9e30bb41f5fa93dda78a61373cd50c0ba031589606ac32cd7f427e1a4afbd0d0`;
generic consuming driver SHA256 is
`bbdd19aa72ba92425f9b4ff746f794ffe3280fabab1f30a1c3705cebbe99998e`.
The source files are unchanged between the source and research commits.

No Map allocation/traversal blocker was found for the documented **flat,
reference-free, directly attached, sole-inbound, atomic installation** probe.
This does not qualify generic child/ancestor consumption or IC performance.

The adapter first admits source metadata/layout and captures its leftmost leaf.
It then clears the source descriptor's root and length before freeing data.
Consequently ordinary source search is no longer legal. Only the adapter's
private next-leaf frontier can reach detached allocations. Every step reads one
bounded leaf, captures its next link and slab identity, charges before each
value decode/map, and persists that entry through ordinary target `put`.

After the entire leaf is represented in the target, the source slab is freed,
then the leaf index block. No decoded payload borrow or Stored address survives
release. The metadata node vector owns its keys; codec decoding returns owned
values. Ref-free key/value proofs mean no payload/key edge releases are omitted.
The index and payload allocation groups belong to the source resource, and the
trim calls use those saved source group identities. Returned fragments become
globally reusable; no target allocation silently changes owners in place.

Remaining branch blocks need not be detached one by one. They stay in the source
resource's allocation list as a dead private skeleton. Store disposal traverses
that allocation/edge list, not Map child links, so final source retirement does
not dereference freed leaves. Each successful free unlinks its old allocation
before reuse. New target allocations acquire a fresh incarnation/ownership and
are therefore absent from the old source's remaining list. The target uses
ordinary insertion throughout, retaining its ordinary topology/payload reserves.

The generic declaration checks one direct source occurrence, inbound count one,
and complete target omission of the source before `begin`. The mapper gets an
owned old value, with no Store capability or borrowed declaration reader.
Consumption starts after the one declaration is destroyed. These restrictions
are necessary: an ordinary replayable outer converter may legally inspect its
source again, so this adapter must not be substituted behind existing staged
`CollectionConversion` or abort APIs. Collection implementations and codecs keep
their existing trusted-author obligations; arbitrary raw Store use is outside
that application capability model.

Read `driver/evidence/native-flat.txt`: six controls passed, including declaration
invoked once, exactly-once mapped values, both placements/reopens, adopted identity,
visible/hidden alias rejection, first/middle/final release trap rollback, and
actual target reuse of source offsets with fresh incarnations. Expected native
trap panics in that receipt are part of the rollback controls. No tests were
rerun by this reviewer. Actual IC rollback, memory/access limits and full cost
remain the independent IC lane's gate.

Combining with the sorted writer is a later experiment. One writer
resume/push/finish per source leaf would establish persistent target publication
before each source free and requires no generic driver API change. Holding a
writer across those steps instead would require a reviewed publish boundary;
that extension is neither implemented nor implied by this review.

The later actual IC selection rejected both the original flat probe (P0) and
the bounded trim variant (P1). P0's matched six-cohort payload comparison has
18 higher, 33 lower and nine equal later-operation costs. The P1 worst-case
two-cohort comparison still has nine higher costs out of 20. Restored samples
repeat exactly in both reports:
[P0 comparison](../ic/comparison-consuming-candidate-repeat3.json) and
[P1 comparison](../ic/comparison-consuming-p1-worst-repeat3.json).
The separate [instrumented peak accounting](../ic/comparison-research-peaks.json)
measures Store header-counter maxima through cleanup; it does not measure
replica heap peak or qualify production instruction/cycle cost. The source
safety findings above therefore do not recommend integrating either rejected
engine. No consuming engine or combined writer/consuming path is part of this
Map lane's candidate.
