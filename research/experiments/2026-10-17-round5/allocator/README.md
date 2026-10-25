# Direct publication of coalesced group extents

Isolated candidate against `a86104512464a5c1f25e7bf1491f4347144469ce` and
full benchmark `041451`. Source/tests are patches plus baseline-bound hashes;
there are no copied source trees, new public APIs, layouts or compatibility paths.
No performance result is claimed before the measurement owner's screen.

## Removed work and scope

A grouped free currently re-admits its control, coalesces and publishes a free
fragment to the group, scans five large-order heads, then may immediately unlink
that fragment and return it globally. The candidate coalesces into an unlinked
extent and publishes once to its final destination. Small fragments keep the
existing group-local reuse and last-live single-fragment trim policy.

The same fragment invariant bounds grouped allocation's free-head search below
64 KiB; larger requests refill directly. Map, Set and NodeStore use these groups.
Hash/Radix/private slots use a different allocation path and are controls, not
promised beneficiaries. The shared ordinary-release helper is factored through
the same coalescer, so actual Wasm code-generation effects still need broad checks.

## Invariants

One private `GROUP_RETURN_ORDER` constant supplies the refill ceiling, search
bound and release threshold. Group refill splits a maximum 64 KiB extent for
smaller requests, producing only smaller free siblings. Larger requests reserve
exactly their requested order and create no siblings. Every free-created extent
at least 64 KiB immediately returns to the shared allocator. Trimming only removes
fragments. Consequently a valid group has no older free fragment at or above the
threshold; the old large-order scan could only select the just-coalesced result.

`free_member` still admits the resource and exact live allocation through the
independent live-start bit, incarnation and owner. Its immutable allocation
header supplies the group identity. That live member pins its group control:
public writes cannot alter either header, and control free/reclaim rejects while
members remain. Only this private, freshly admitted member path skips repeated
group admission. Public allocation/trim/control operations retain their checks.
Checked live/member/reservation arithmetic remains unchanged.

The coalescer returns an unlinked FREE extent. Its caller publishes before
returning or invoking application code. No handle grants authority to the extent
in between: the released member's live bit is cleared first and free buddies
already have no live authority. Every buddy-state/group check and neighbor unlink
inside coalescing remains. The IC restores partial mutation on traps; no journal
or deferred work is added.

Large-result reservation subtraction, global coalescing, resource revisions,
root clearing and bounded retirement preserve their existing behavior. Small
last-live frees still trim one fragment, and a large return still does not add
an extra small-fragment trim. Initialization and zeroing are unchanged.

## Verification

Pinned formatting and patch applicability passed. `source.patch` changes only
`storage.rs` and `storage/placement.rs`. `tests.patch` is independently applicable
to the baseline and candidate for matched native backing-call counts.

The new boundary test covers a pair of order-7 allocations coalescing to order 8,
exact order-8/9 release, root clearing, busy control protection, stale identities,
other-resource sentinels, zeroed ordinary reuse, reopen and budget-one retirement
in both placements. Existing churn, group ownership, rollback, pool and collection
reference tests remain required. The diagnostic prints allocation/free reads,
writes and bytes across four sizes; these are not IC instruction or tracking-region
measurements.

Suggested gate: Store unit tests and `group_allocation`, `placement`,
`storage_invariants`, `storage_access`, `private_pool`, `storage_limits`; then
Map/Set/NodeStore mutation, bulk reference-cleanup and upgrade suites. The ordinary
screen should run complete catalogs for all 13 families at 100 and 100,000 in both
placements, retaining whole-body and inner intervals and every memory metric.
Final acceptance requires repeated combined benchmarks and lifecycle qualification.

The possible IC benefit is avoiding actual backing operations, including temporary
free-list links. It does not imply that every removed write would otherwise incur
a fresh tracking-region charge. See the [round-five research](../../2026-10-17-collection-notes/2026-10-17-round5-ideas.md)
for the coalesce-before-publication precedent and IC interpretation.
