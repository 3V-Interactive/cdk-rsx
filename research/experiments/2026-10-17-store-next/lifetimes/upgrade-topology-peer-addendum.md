# Topology-preserving upgrade peer addendum

Read-only review, 17 October 2026. No correctness blocker found in the selected
topology planner or its session/publication integration. This supersedes the
dense-leaf policy discussion in `upgrade-peer-review.md`; the earlier replay,
ownership and consuming-reuse limits still apply. No builds were run here.

## Exact reviewed source

The final selected source-only commit is
`ae4c0b28381c37a13f5c7d0d9e9f1734db8ce833` (actor grouping 128). The owner
supplied `upgrade/evidence/source-topology128.sha256`, inventory SHA256
`afb815dbd01436c85df5465384a55842a69c40e5c873282e09dcee99f9268ce1`.
I verified its before/after inventories are identical and every inventoried
current SDK input matches. The reviewed builder is
`ver1/crates/cdk-rsx-collections/src/map/sorted_build.rs`, SHA256
`ed46118f8ad36c09b0ab4ab36e1bb01123a9a48ccc41d3ce9457a913b3f0e5e4`;
the generic copy engine is `module/upgrade/tasks.rs`, SHA256
`273d1c193e9d3302ef97a237abdc0cd7291090fdd07793a3e4562418650d6245`.
The builder and copy engine are identical to the separately frozen topology8
inventory `3d21a48a1616f4fa34d1db2251cf77d70b02e54030874be99a9fff7f4b368693`.

## Planner and tests

For physical leaf capacity `c` and total cardinality `n > c`, ordinary ascending
insertion splits `c + 1` entries at `l = floor((c + 1) / 2)`. Its final leaf
count is `L = 2 + floor((n - c - 1) / l)`: the first `L - 1` leaves have `l`
entries and the rightmost has `n - (L - 1)l`. The new `leaf_limit` implements
those exact partitions. The remainder is at most `c` and at least
`c + 1 - l`, so both even and odd capacities meet ordinary minimum occupancy.
For `n <= c` the target remains one leaf, using the compact allocation exactly
when `n` fits that reserve. On resume, `meta.len - entries.len()` reconstructs
the completed-left count; there is no new durable planner state or tail pass.

Appending those leaves emits the same ordered separator/child sequence as
ordinary sorted `put`. The existing branch split handles overflow and promoted
minima; replacing the right spine after each split preserves its shape tags.
The target may have a partial right leaf between bounded turns, but remains
private until completion. Completed leaf and branch minima match ordinary Map.

I read `topology8-build-tests.log`: **four passing tests**, including recursive
preorder leaf/branch occupancy comparison against ordinary sorted `put` for
fixed and variable keys in both placements. Its boundary populations include
odd-capacity transitions and multilevel branches. The separate staged/reopen
test checks exact sorted values, separator minima and equal depth, then performs
nonsequential insertion, overwrite, removal, rebalance and root collapse.
Variable payload/reference cases additionally reopen each bounded batch.
I also read `topology8-replay-tests.log`: **31 passing tests** covering nested
work, replay drift, aliases, constructor isolation, abort, placement and budgets.
These are owner-run receipts, not new executions by this reviewer.

## Cursor, flush and ownership

The scan resumes strictly after the active cursor, or after the completed cursor
when there is no active entry. An active value is separately reread by its durable
cursor and replay-checked before insertion. A prefetched entry rejected by the
budget has advanced only the transient scan, so the next session reads it again.
The source remains frozen; its private payload capability never outlives a turn.

Each successful bounded return saves the right leaf and dirty spine and publishes
Map metadata **before** the engine saves its cursor/frame or validates completion.
Nested children flush first; only completed parents enter their target leaf.
New entry references are retained once in `push`; previously saved entries are
repacked with their ledgers without a second retain. Existing migration birth pins,
alias reuse and abort/disposal remain in control. A failure escaping this boundary
traps and requires IC rollback; a caught ordinary Result is not rollback.

Production contains one planner and no dense/headroom selector, fallback or
alternate builder. Rejected implementations exist only in research `variants/`.
The only ordinary `map.rs` change is the private module/export; normal operations
gain no branch, check or wrapper. Grouping still controls upgrade work alone.

## Acceptance limits

The final selection changes only `INSTALL_ITEMS: 8` to `128` from topology8, with
unchanged 64 KiB byte allowance and reclamation work. That file's new SHA256 is
`8e42d53916179dbfeff8fe9b58f80acfb0e65ef6b4e77c619df7be01da66dafa`.
The planner/replay conclusions extend across that constant change; the owner
reports its own selected-artifact qualification. Public staged budgets
remain strict and the private first-item progress exception is unchanged.

The final owner-reported six IC cohorts have 15 lower, 26 equal and one higher
post-upgrade operation count: stable 100-entry removal rose 193 instructions
(0.03883%). Allocation and backing extents matched; the 100k conversion prefix
was 1.253 billion retained and 1.220 billion stable instructions, down 85.53%
and 89.81%. This review does not reinterpret that
remaining positive delta as equality or make a new performance measurement.
The parent owns performance acceptance and final integrated-source qualification,
including whichever actor grouping is selected. Topology equality alone does
not prove identical allocation addresses, tracking costs or all future workloads.
