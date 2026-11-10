# WorkingSet coherence, batch 12

Qualified producer: factory `5329cbf91dab18c8f6f082bef364b1746632cd30`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The integration owner independently
reconsumed all nine original artifacts, freshly enumerated the Coma inventories
and reviewed the projected source and explicit standard-library laws before this
notes-only closure. Later commits do not change that producer identity.

The [runner](../../tools/working_set_coherence.py) and
[admission tests](../../../tests/verification/test_working_set_coherence.py) qualify three
separate advances. They do **not** establish the complete WorkingSet invariant.

| Result | Checked relationship | Remaining boundary |
| --- | --- | --- |
| Arbitrary finite metadata induction | Dirty-vector membership and inverse positions are exact through mark and removal; mark appends once and computes the exact range union; removal consumes one identity, clears the victim and preserves the resident-map domain. | Exclusive metadata projection; shared Cell/Rc refinement and physical resources are unproved. |
| Actual pinned metadata cut | Source-selected mark/remove execute real Vec, Rc, Cell and initialized Scoped buffers; a moved dirty neighbor's position changes while its immutable payload pin, address and bytes survive. | Explicit resident argument/lookup seam, two identities and eight-byte verification payloads; no actual HashMap producer or production segment geometry theorem. |
| Complete native history | Actual full WorkingSet, Pool, Buffer and std containers publish a dirty victim before a partial recycled refill failure, repair its pinned dirty neighbor, release the slot, retry, finish and reopen correctly. | Four finite dirty-order cases and one native failure history; no general formal backing/alias/IC theorem. |

## Conditional metadata theorem

The [relation and witnesses](../../proofs/working-set-coherence/creusot/metadata.rs)
connect an arbitrary dirty Seq to an FMap of segment metadata in both directions.
A clean segment's stale dirty position is deliberately irrelevant. The removal
predecessor includes the victim in the relation while the actual resident map
already excludes it, matching load's map-removal prefix.

The projection turns metadata Cells into exclusively owned scalar fields,
Rc-held metadata into map values and the moved-neighbor lookup into get_mut.
Every source transformation reverses exactly to the selected SDK body.
Creusot also checks annotated-body erasure against the raw **projection**;
that check does not prove the shared representation refinement. The
[mark contract](../../proofs/working-set-coherence/creusot/mark.attrs) frames the
returned metadata loan, and a checked wrapper closes that loan without changing
metadata. The [remove contract](../../proofs/working-set-coherence/creusot/remove.attrs)
requires the tracked victim and exact predecessor relation. Empty and nonempty
relation witnesses are proved.

The only added [standard-library leaves](../../proofs/working-set-coherence/creusot/stdlib.rs)
are HashMap get_mut's functional update law and Vec swap_remove's exact move and
return law. A private key trait admits only ordinary u64 offset keys, with
lawful hashing/equality. These contracts do not assume any State outcome or
Cell/Rc alias law and do not prove library allocation or implementation internals.
The producer has nine inventoried files, 27 generated goals and 27 proved leaves
under the unchanged Why3 5-second/depth-6 configuration.

## Actual alias cut, controls and native complement

The [pinned callers](../../proofs/working-set-coherence/kani/embedded.rs) preserve
complete production mark/remove control flow with reversible resident seams.
Their eight-byte Scoped allocations are verification resources; production
WorkingSet geometry and pooled backing are excluded. Actual Rc::get_mut,
immutable byte slices, Cell mutation and Vec bookkeeping remain. The two
positive callers have 15 source-inventoried assertions and four reached covers;
Kani retains normal safety/unwinding checks, unwind10 and the 90-second cap.
The pinned-position negative exits1 only at its designated source assertion.

The deductive negative adds an incorrect unchanged-length claim on tail removal:
27 inventoried goals remain present, 41 leaves prove and exactly one designated
main leaf stays open, with actual prover exit1. Changing the moved inverse
assignment to position+1 fails the exact erasure check, exit1. Independently,
canonical staging rejects a resealed mutation of the original SDK body.

The [native caller](../../proofs/working-set-coherence/native.rs) compiles the
entire original WorkingSet module and actual Memory interface with the existing
pinned production compiler. Its sole owning Vec image supplies initialized bytes.
Four dirty insertion/removal orders and one valid 512-byte/two-resident pooled
history pass; compile and run exits are0. The failed read follows successful
victim publication, so this work imposes no universal no-effects-on-Err law.
This direct-source native fixture is separate from an installed IC execution.

An exact Segment/clear_dirty attempt with actual std Cell and an unused unit
Buffer stops at the two missing Cell::set contracts, exit1. The diagnostic is
sealed and exports no proof. Adding an ordinary value axiom for set(&self) would
hide the mutable-alias problem; a sound permission bridge remains open.
The first actual two-resident HashMap/Rc pilot, producer `e7922bc1`, timed out at
90,007ms with actual tool exit1 and zero reported checks. Its original diagnostic
seal is `c1614e970d9c46dbdd9093b6f7ac3533752e7f76f05b53c6ec4aead861e99bf5`.
No cap was raised and no whole-World SAT run was repeated.

## Original qualification identities

The original map SHA256 is
`41c68a374f00ac2195ca7d42374e5c717b3704f10630cbb66dac8b6d27ae34da`.
The table gives suffixes after `working-set-coherence-` in ignored output paths.
Seals bind original inputs, canonical stages, tools/imports, commands, fixed
settings, actual exits and complete assertion/cover or generated-goal inventories.

| Artifact | Original output identity | Original seal SHA256 |
| --- | --- | --- |
| native | `20261107T012616Z-native-39e7f486` | `2089a74d5891764a6a13a2498665059b62e93e9addcd1029abc90769d125aa6b` |
| body control | `20261107T012617Z-body-control-3dcf5bd1` | `deab9d5702722bdd2d852b70676a1a355cd5865fbc423e6f70c2690ba39c741b` |
| pinned mark | `20261107T012621Z-mark-8ab15436` | `7a36576b95457efe895a967d7731dfbd3ec7c4e00ec42117ff5c37367ea8a163` |
| pinned remove | `20261107T012639Z-remove-1c711bb8` | `d8b535b177f0d3583c17dd282a80963066278ab5ed246f810a6323f0e3f5b5a4` |
| pinned negative | `20261107T012700Z-position-negative-e14785e6` | `31b6f9aeca744ea9f1451f7c3b409e80c88687840df8c504652dd4997fea07c9` |
| metadata induction | `20261107T012708Z-deductive-inductive-ead7baed` | `41f408f423df54a5d14978c8d0bb3a1692b4dde5620bc899ea16cd299ad84019` |
| metadata negative | `20261107T012731Z-deductive-inverse-negative-f097a62a` | `283d2b9b76301923337e8a08bf0a1f55c059235cbb228b592fb8f14bf15c52b7` |
| erasure negative | `20261107T012828Z-deductive-erasure-b716c6e2` | `d3cd64345907c35477440aadff79b2be0cbbd383139f98e5b9e2eddd2af36207` |
| Cell diagnostic | `20261107T012829Z-cell-feasibility-f6673b39` | `0d883e24cf062f5b40c588a044bf761f03bfb6c2c9836108b1a1ccaa6a015868` |

Fresh reproduction uses `python3 -B verification/tools/working_set_coherence.py all`.
Original artifacts use its `audit --output ... --seal-sha256 ...` command at the
frozen producer; old absolute-path receipts are not fresh qualifications.
All15 focused admission tests, documentation links, research indexes and
whitespace checks pass. Owned jobs ended and the component lease is free; original
ignored evidence remains for integration cleanup. No SDK/runtime source changed,
no new runtime defect was found, and the confirmed-fix counter remains2.

Whole WorkingSet coherence remains open: the actual HashMap/Cell/Rc mutation
refinement, FIFO membership through every load exit, pooled slot permissions and
one logical backing image through arbitrary eviction/refill/finish histories.
The batch-11 cache/memmove and batch-10 selected flush results retain their own
original identities and have not been silently composed into this claim.

## Complete environment replay

The latest nine-artifact population was reproduced at factory
`6cc06ace6a792184fefbd55a715281bba09c7e11`, unchanged SDK above. Kani, native
execution, Creusot and raw goal-inventory printing now receive complete
deterministic environment dictionaries. The recorded dictionaries are exactly
those passed to the subprocesses. No ambient Cargo, loader, compiler or search
settings are inherited. Proof sources, projections, contracts and caps are unchanged.

A separate worker independently reviewed the diff and readmitted all nine
originals, with fresh report-free raw inventories and clean identity checks after
each. The original map `verification/tmp/environment-working-set-map.json` in
the `runner-environment` worktree has SHA256
`1553eb31a324c22ec7392bf11e7e70261caf3b80474fc45b8544437532b4fa06`.
It binds the exact producer and all original paths/seals. All 30 combined
Store/WorkingSet admission tests pass. The earlier `f82b99a7` hardening replay
is superseded by this final coherent source.

The conditional metadata theorem, bounded pinned transitions, separate native
history and unqualified Cell diagnostic keep their original distinct scopes.
This is no new actual shared-mutation, Pool or backing-image proof. No SDK or
runtime source changed; counter **2** remains unchanged. Later notes do not
refresh original qualifications. Evidence is ignored and removed after review.
