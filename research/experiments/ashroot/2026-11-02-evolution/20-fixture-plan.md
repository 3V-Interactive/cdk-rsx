# Evolution fixture: V3 and sustained CRUD

Design for the next fresh artifact generation, 2 November 2026. This extends the
current unreleased probe after the generalized migration and SetNull APIs settle.
The frozen first-generation source archives, receipts, binaries and results stay
unchanged. A newly built V1 image is not the original qualified binary.

The platform budget and one-synchronous-upgrade policy are established in
[the IC budget review](10-ic-upgrade-budget.md). No background migration,
application continuation message, progress cursor or call-denial state belongs
in this fixture.

## Retain existing business controls

Keep the current V1/V2 workload and independent oracle as the regression screen,
using the new `list!` schema/index declarations and explicit `from::<Source,_>`
migration actions. Native and handwritten native retain identical four-table
business work, constraints, operation order, complete snapshots and counters.
Mixed remains an actual three-engine database with one physical stable authority.

V1 and V2 root child types must name their actual schema versions explicitly.
They must not use a current-version alias which silently retargets when V3 is
selected. The active root can select V3, while previous-root admission describes
the fresh V1 and V2 source-generation types exactly.

The new target schema must not change the compiled meaning of its predecessor
through shared target-only feature flags. A V3 mixed target can admit the fresh
regular mixed V1/V2 schema; admission of an engine-switch V2 predecessor is a
separate explicitly built case.

## V3 target: table count, order, ownership and constraints change

Source tables are `(People, Cars, Passes, Locks)`. The V3 target order is:

1. Passes.
2. People.
3. Tags, a new initially empty table.
4. Cars, explicitly recoded into a new row representation.
5. Receipts, another new initially empty table.

This changes four tables into five, reorders retained sources, drops Locks and
adds two tables. Target-ordered migration actions are `from::<OldPasses,_>`,
`from::<OldPeople,_>`, `New`, `from::<OldCars,_>`, `New`. Unreferenced old Locks
retire through the library's owner path; no direct table extraction or raw
storage mutation is added to the application fixture.

| Table | Native target | Mixed target | Target indexes and references |
| --- | --- | --- | --- |
| Passes | Nyxus | Nyxus | Keep Car FK with Cascade; remove the direct People FK |
| People | Nyxus | Hylix | Descending bucketed score, unique name, ordered age; remove the country/score composite index |
| Tags | Nyxus | Hylix | Car FK with Cascade, optional Receipt FK with Cascade, unique name |
| Cars | Nyxus | Minima | Nullable People FK with SetNull and a derived unique attached-name key |
| Receipts | Nyxus | Minima | Pass FK with Cascade and optional Tag FK with Cascade |

The mixed source has Nyxus People, Hylix Cars, Minima Passes and Hylix Locks.
Consequently the target exercises Nyxus→Hylix, Hylix→Minima, Minima→Nyxus,
new stable-owner construction and dropped Hylix-owner retirement in one upgrade.
Native exercises the same logical transformation without changing storage engine.

People's score key becomes `score / 10`; its row fields stay unchanged. Name
remains unique. Age is present whether the selected source is V1 or V2. Retained
Pass rows keep their scalar fields, while the removed direct People projection
stops being a reference. Every target index and reference is derived from the
target rows, rather than trusted from source index bytes.

## Actual nullable representation and patch-overlay cases

V3 Cars use a resource-free portable record:

```rust,ignore
CarRow {
    has_owner: bool,
    owner: u64,
    score: u64,
    name: u64,
}
```

Recode maps old `a` to `owner`, sets `has_owner = true`, and retains score/name.
The existing four-u64 wire Row DTO represents V3 Cars as `a = 0/1`, `b = owner`,
score and name. A null row has false/zero. The storage row uses a real boolean,
not an unsupported retained `Option<u64>` layout or a reserved primary ID.

The nullable projection returns `Some(owner)` only when the flag is true. Its
reviewed preview copies this resource-free row, clears the candidate and lends
it to validation; commit clears only the flag and owner. This case establishes
portable scalar patching, not arbitrary owning-row cloning. Separate backend
tests must cover nested Hylix owners and inert decoded snapshots.

`AttachedName` is always a unique key: attached rows project their name, null
rows project zero. Existing fixture names are nonzero. This deliberate derived
constraint gives a precise cross-row preflight test:

1. Insert a second attached car referring to the same Person, with another name.
2. Remove the Person. Both prospective null cars would project zero.
3. Expect a uniqueness refusal before either car, any index, or the Person changes.
4. Remove the extra car, then remove the Person again. One SetNull patch succeeds.
5. Verify the surviving car's flag/owner, sparse reverse entry removal, derived
   unique entry, unchanged Pass rows, and every other primary/index entry.
6. Removing a second Person now conflicts with the already-null car's unique zero;
   that refusal also preserves the complete state.

This checks both conflicts between prospective patched rows and conflicts with
an unaffected live row. Check the documented deletion return count separately
from the oracle's additional patched-row count; do not label deleted rows as
the total number of physical/logical row writes.

## Cascade cycles and deduplication

The optional references between new Tags and Receipts allow a valid cycle to be
constructed through ordinary admitted writes:

1. Insert a Tag with its Car FK and no Receipt FK.
2. Insert a Receipt referencing its Pass and the existing Tag.
3. Replace the Tag to reference that Receipt.

Delete the Car. Pass, Tag and Receipt are reached through multiple paths; Tag
and Receipt also point to each other with Cascade. The final closure contains
the Car, Pass, Tag and Receipt once each. Verify exact deletion, no duplicate
maintenance, bounded row/edge/byte refusal before mutation, and correct survivors.
No deferred references, disabled constraints or raw index writes create the cycle.

## Migration companions and assertions

| Companion | Evidence |
| --- | --- |
| V3 native and mixed | Retained IDs, explicit Car transformation, empty new tables, dropped Locks, exact changed indexes/graph, writable target after KEEP |
| V3 missing-parent mapping | A recoded attached Car points to an absent Person; final target-domain FK validation refuses atomically after targets were built |
| V3 late trap | Target conversion finishes, then controlled target work traps; old code, rows, indexes and stable image remain usable and exact |
| Fresh V3 installation | Valid target-only construction/seed proves companions are executable, rather than failing because their root or schema is invalid |
| V2→V3 | Same target plan with explicit fresh V2 source selectors; keep predecessor root types separate from current aliases |

Where a case fails, preserve the actual reason, trace, source/target hashes and
old-state snapshot. Do not accept an admission failure as proof that a target
constraint rejected a populated conversion. New policy validation must happen
under the final target graph, including sources mapped later in target order.

## Paged verification and real DTS population

Retain complete small snapshots for the existing 32/1,000-row screen. Add bounded
primary and secondary page queries for larger populations. A primary page visits
the real backend range once; a secondary page uses its real index scan. Cursors
include the complete ordering key and ID, so tied scores cannot lose entries.
The host assembles the complete state, checks strict cursor progress/counts, and
compares every row/index entry against an independently transformed oracle.

Keep source seeding bounded per update, committing the earlier population before
upgrade measurement. Larger population setup is fixture data construction, not
application migration. Migration itself remains one synchronous install call.

Select a real populated conversion large enough to exceed the captured 2B install
slice. Start with a modest measured population and increase only as needed; the
300B total also pays for compilation/startup and final checks. Do not inflate
work with a spin loop. The frozen trace format exposes `attempt.slice_count`,
per-slice events and `slice_details_truncated`; assert multiple real slices and
complete telemetry rather than inferring DTS from elapsed time.

Trace the complete upgrade, retaining all pre-upgrade/start/post-upgrade Wasm
attempts and non-Wasm management instruction charges. Keep cycles, round work
and execution-instruction budgets distinct. The effective configuration must be
captured, benchmarking limits disabled, and all failures preserved. Temporary
install-debit refusal may use the existing narrowly matched, bounded host retry
after ordinary rounds; it must not raise limits or resume migration work through
application methods.

## Sustained stream and same-message batches

Use deterministic host-generated operations with a complete independent model,
including primary collisions, unique collisions, missing parents, unchanged and
changed projections, FK moves, deletes, clear/reseed and paged reads. Every
candidate/control receives identical IDs, input values, successful operations,
expected refusals and verification checkpoints.

Provide explicitly named same-message stream cohorts N1, N16 and N100. A stream
can return one compact outcome per operation and continue after expected refusal;
the fixture must describe that prefix/continue contract. It must not claim an
atomic batch API which the library has not supplied. A final injected trap proves
whole-execution rollback. If a true preflighted atomic batch API is added, qualify
it separately with failures at the first, middle and last operation and identical
control semantics.

Whole replicated instructions, completed work, included page/API charges,
cycles and memory stay together. Body intervals remain separate attribution;
the earlier 80K first-touch counter-boundary effect prevents interpreting a body
percentage alone as computation overhead. Preserve raw/prepared/code/gzip size
and source generation for each image. Repeated deterministic samples and a
separate timing cohort answer different questions.

## Implementation order

1. Integrate scalable Lists and explicit source selectors without changing the
   old business workload; compile it against the new core on root's target.
2. Settle and test SetNull candidate composition, cross-row uniqueness overlay,
   nested-owner handling and cyclic Cascade closure in the library.
3. Add V3 row/schema/root conversion plus exact host model and negative companions.
4. Add paged verification and complete-upgrade tracing, then select real DTS scale.
5. Add sustained stream/batch cohorts and new matched controls, preserving all
   previous failed and successful artifacts.

Rekey/on-update propagation is outside this fixture plan until its ownership and
preflight contract is separately accepted. The plan depends on SetNull and cyclic
Cascade only.
