# Descriptor cache actual IC lifecycle fixture

Research-only qualification fixture on frozen candidate
`5388e6d2fa06e0b8d96e30b5f869261abbf8d427`. No production source changes.
It extends the existing ValueSlot fixture with one opaque module-owned table
of 128 Cell identities. The table deliberately supplies colliding descriptor
slots. All raw root replacement stays inside trusted Probe test infrastructure
and preserves Cell<u64>'s exact typed bytes.

The planned IC gate warms descriptors across returning Write updates, changes
colliding roots/revisions, traps after the full root scope returns, and makes
the first post-trap access another Write. It never manually reopens Store. Two
changed-binary KEEP upgrades reset ordinary runtime state; incompatible nested
contracts must reject without changing the prior binary or warm Write state.
Bounded reclamation must retire and reuse an exact descriptor slot with a new
serial while old transient copies reject. The existing owning ValueSlot,
external fallback, alias/move and bounded-churn checks remain.

All **17 actual IC checks pass in 5.733 seconds**, following three full canonical
builds with 319 unchanged source inputs. Two focused native cases also pass.
The source/runtime remains exact `5388e6d2`; the fixture freezes at `f388737c`.
The first fixture preflight used an unsupported array of Option<Cell> directly;
it was corrected to a derived Native table of initialized Cells before freezing.
The successful native test preserves retirement by replacing the removed table
entry with a sibling alias, then placing the fresh identity in that entry.
No invalid handle, uninitialized slot, bypassed reference accounting or production
test hook is introduced. This is lifecycle evidence, not throughput.


## Completed qualification

The three ordinary canonical binaries have fresh, identical native-derived DID
bytes (SHA `6e04743846badaf830bd7e85688787422832f55793d4d5697833bfc2348fd55b`).
Every six-file publication marker, inspect and Candid check passes. Build wall
sums are 31.940 + 20.893 + 21.096 = 73.928 seconds, separate from IC execution.
The released warm target has zero package/target lock-wait messages.

The new seven checks exercise returning Write cache reuse and full-key collision,
root/revision replacement with exact typed payload, late rollback without manual
Store reopen, two changed-binary KEEP resets with subsequent writes, rejection of
an incompatible nested contract, and exact-slot serial reuse with stale Write
rejection. The selected colliding slots are 10,374 and 18,566. A replaced root
moves from offset 30,208/incarnation22 to 185,600/incarnation407; the resource
revision advances from4 to7. Retirement drains in exactly two budget-one units;
slot10,374 reuses serial135 rather than7. No private cache-inspection API or
production instrumentation is added.

The existing ten ValueSlot cases also pass: 4-KiB owning bytes with repeated Cell
aliases, 64-KiB external fallback, moves and final detachment, scalar replacement,
late publication rollback, two KEEP upgrades and nested-contract rejection, stale
copies, and three 32-payload churn batches of exactly160 one-unit reclamation
calls. Every reclaim call reports at most one work unit and the queue ends empty.

The first post-trap cache access is a returning Write endpoint, before any state
query. Reopening Store would discard the cache and weaken that proof; neither
fixture nor runner does so. The IC restores heap cache and backing together.
KEEP runs normal checked startup, which reconstructs transient Store state.
The negative binary is separately installable; its rejection preserves state and
the prior module hash. These are focused lifecycle facts, not throughput or
whole-SDK nonregression evidence.

[receipt.json](receipt.json) indexes the deterministic `evidence.tar.gz` archive:
all three Wasms/canonical markers/DIDs, build logs, source snapshot and post-IC
guard, focused native log, exact runner/helpers and raw 17-check report. External
registry/compiler and PocketIC bytes are pinned by the build/runtime receipts;
registry source is not copied into the319-file local source snapshot. Existing
unchanged controls were not rebuilt.
