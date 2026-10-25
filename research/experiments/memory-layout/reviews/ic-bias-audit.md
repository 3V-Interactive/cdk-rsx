# Fresh IC-specific bias audit

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Read-only review of the current simulator, [model notes](../simulator-notes.md),
[workload contract](../trace-spec.md), selected results and moving-maintenance
proposal. This review does not repeat the earlier replay qualification or add
PocketIC/Cargo runs. The target basis remains the
[pinned source and actual calibration](../../page-profiling/README.md).

**Finding:** no additional IC page-set/reset arithmetic defect is established
here. Several explicitly excluded costs can change the policy ranking or prevent
a synthetic policy from being a drop-in Store design. They need discriminating
controls before implementation selection. A declared limitation becomes a
reporting error if results are presented as complete IC cost or deployment proof.

## Missing controls that can change the conclusion

| Issue | Classification and ranking risk | Smallest useful falsifier or extension |
| --- | --- | --- |
| Fixed physical execution boundaries | Declared causal-control choice, not a bug. It isolates placement, but cannot predict budgeted packing, throughput or latency. More work may fit after a page saving; extra ordinary instructions or maintenance can instead force more entries and reset fees. | Keep fixed-trace results. Separately sweep a budget-feedback model with explicit assumed non-page work and safe yield points. Report break-even assumptions rather than fitting arbitrary costs to select a winner. |
| One allocator for retained-like data and temporary scratch | Declared limitation with potentially material, unknown-direction bias. It can share regions/reuse across lifecycles that current startup/reset rules keep separate, or create lifetime interference that a split avoids. | Add an explicit allocation-time backing/lifecycle class. Give classes disjoint absolute extents and appropriate controls, while retaining one joint page set per canister/execution. Compare common-heap and split-heap results on the same logical work. |
| Explicit 64 KiB backing layer versus ordinary shared small segments | Missing causal baseline, not an IC-metering bug. The charged interval is not an allocation requirement: sequential small extents can share its fee without a backing-header/summary layer. | Compare globally shared 4/16 KiB segments allocated sequentially, with equal physical bookkeeping and exact work, against the compact-backed policy. The experiment-review lane is testing this control. |
| Omitted wrapper, stack/global and codec-control traffic | Declared incomplete endpoint coverage. A common omitted cost can dilute percentages; omitted accesses that overlap allocator regions can change marginal fees and near-tie rankings. | Add a small, explicitly assumed entry-prelude R/W footprint, with disjoint and overlapping address variants. Do not price each part separately or assume every omitted region is additive. Later use actual complete-entry measurements. |
| Full logical-payload initialization | Declared assumption, not an implicit `memory.grow` rule. It can bias boundary cases or objects whose real constructor initializes only selected fields/ranges. Existing no-init sensitivity already changes a size-boundary result. | Prefer an extent/range-specific initialization sensitivity over treating `all` and `none` as two deployable constructors. Distinguish fresh-zero capacity, reused storage and subsequently written bytes. |
| Copy and API costs | Logical ranges are counted, but real codec/API byte instructions and exact fault behavior are excluded. Distinct temporary copies can change lifetime, footprint and scope; identical-address `memory.copy` can avoid a modeled dirty fee. | Hold distinct-buffer copy assumptions fixed, report their bytes and test a direct-buffer alternative separately. Do not add copy-byte totals to already counted page unions. Do not treat logical copy ranges as an exact fault oracle. |
| Heap-only model | Correct stated scope. It cannot rank stable placement by applying the heap formula to stable read ranges. | Keep stable excluded, or introduce a separate helper-aware stable address space plus heap destination/API costs. Do not extrapolate native-heap rankings to encoded stable collections. |
| Successful executions only | Correct stated scope, with no recovery qualification. A policy that traps, exhausts a bound or repeatedly restarts can consume work absent from committed counters. | Test explicit bound failures and atomicity separately. If adding failure/restart simulation, charge attempts separately from committed state; do not silently discard their cost. |
| Cleanup grouping | Explicit changed-trace sensitivity. It is a large amortization intervention, not a placement improvement. | Compare policies within the same grouping. Preserve default-1 traces and separately state job count, physical entry count, due times and work. Real batching still needs scheduler fairness/order validation. |

The lifecycle extension must not create independent fee sets for the two arenas:
they are still memory in one canister. A boundary may share a charged interval if
the actual disjoint extents permit it; conversely, no allocation or reset may
overwrite the other class. This is about real absolute geometry and lifetime,
not mandatory padding or a new ownership boundary. The model is not a startup or
upgrade proof for either arrangement.

For budget feedback, reaching a safe yield point and committing before a later
self-call is a new execution and pays fresh region transitions. A DTS slice of
the same execution is not. Merely splitting every N operations into fresh sets
would invent yield behavior, potentially split an atomic reducer operation and
overstate costs. Repacking also changes arrival/ACK overlap and fragmentation;
an eventual discrete-event extension must retain those dependencies and ordering.

Counter0 page surcharges are also not every scheduler cost. The pinned review
distinguishes dirty-page-copy round allowances from the executed instruction
counter and cycle conversion. These can matter to future large-heap scheduling;
they are not an established explanation for the current small simulated cases.
A projected A/D improvement alone must not be translated directly into replica
rounds or cycle savings.

The fixed-trace compact-summary result remains useful: identical payload
addresses and probe counts with fewer scattered metadata reads isolate an
address-span effect. It does not establish that the larger backing abstraction,
its geometry or its CPU search policy is necessary. Nor does success against a
scattered-scan control establish superiority to the strongest shared baseline.

## Initialization, first access and setup

Wasm growth exposes zeroed memory. It does not perform application writes over
all reserved capacity. Reused storage, however, cannot be assumed freshly zero;
a real representation must initialize all valid fields it subsequently reads.
An allocator model need not write padding or untouched spare capacity, and an
uninitialized-buffer constructor must not also be modeled as a redundant full
zero-fill unless the implementation does that work.

Two same-entry writes can have the same A/D price even when one is redundant, so
the current small-object no-init ties do not prove initialization is universally
irrelevant. A cheap falsifier is a large logical extent with a small initialized
prefix versus a whole-extent constructor, especially across an absolute charged
boundary. This should be an explicitly different constructor assumption, not
reading invalid uninitialized contents for free.

Unmeasured setup correctly preserves occupancy without warming a later message's
tracker. But setup placement and age distribution still determine later address
sets. Steady-state-only results do not include setup, growth or eventual
maintenance costs. Population/churn history is therefore a workload control,
not proof that old data is automatically cold or that a future collector knows
its access frequency.

## Stable helper and failed execution boundaries

The pinned stable helper can avoid native stable mapping access charges only
when every requested 4 KiB page is previously **unaccessed: neither read nor
written**. Its heap destination is still tracked; quotas and API/byte costs
remain. Repeated/mixed reads may take the mapping path. These facts cannot be
approximated by giving every logical stable read a heap-style 80,000 surcharge.

Fresh updates, timer entries, self-calls, reply/reject callbacks and cleanup
executions have fresh tracker state. Ordinary calls/future polls do not reset
it, and DTS preserves it while resuming the same attempt. Failed/abandoned
attempts require separate cost coverage. IC rollback restores application and
maintenance state on a trapping message; an in-canister committed-state report
cannot recover all work already performed by that failed attempt.

Current trace-bound and bounds checks are useful logical validation, but are not
a proof of dynamic object generation, ownership, aliasing or valid-bit safety in
the real Store. Static proofs may amortize checks; any remaining changing facts
and their actual metadata accesses must be retained and costed in a prototype.

## Moving maintenance must earn back its complete cost

The current model is nonmoving. A compacted end-state alone is an optimistic
oracle if the cost and protocol that produced it are missing. For an observation
horizon of ordinary executions, define:

`net projected saving = Σ(user-page-cost-before − user-page-cost-after)`
`                       − Σ(maintenance-page-cost)`
`                       − Σ(extra user mutation/forwarding-page-cost)`.

Ordinary copy/repair instructions and scheduler/cycle costs remain separate.
The maintenance term includes source reads, destination access/dirty transitions,
directory and generation updates, incoming-link repair, root publication,
forwarding records, progress cursors, and each new maintenance entry's fresh
tracking sets. Repeatedly slicing a scan into tiny messages may multiply those
charges even if total bytes copied stay fixed.

For a costed toy bound, copy 1 MiB from 16 cold source regions into 16 distinct
destination regions, with one separate control region read/written. The projected
sets are `A64=33,D64=17`, or 4 million. Writing forwarding information in all 16
source regions raises this to `A64=33,D64=33`, or 5.28 million. Saving one accessed
and one dirty transition in each later user execution needs 25 or 33 executions
merely to repay those page components. Pointer repair elsewhere, copy instructions
and mutation coordination can raise that threshold. This is an explicit example,
not an estimate of a current collector or object graph.

An ordinary timer/self-call is charged canister work, not a free parallel
background thread. It consumes scheduling opportunities and may delay users.
Pressure-triggered versus periodic maintenance, work caps and fairness are
explicit policies. Compare total cost over short and long horizons, and report
user delay and temporary old-plus-new capacity; freeing regions for allocator
reuse does not shrink Wasm memory.

Movement must occur outside active loans. A bounded batch must repair all
relevant references before returning, or preserve a valid forwarding/indirection
state between batches. Users can mutate state between committed batches, so the
model needs the chosen revalidation, mutation barrier, restart or dual-update
protocol. Those extra accesses may reduce or erase future savings. A trap rolls
back the current batch, not earlier committed batches. Saved progress and the
installed representation contract must survive supported upgrades.

The cheapest initial falsifier is to add explicit relocation events for a small
known-live collection, charge scans/copies/repairs/progress on actual addresses,
then replay 1, 10 and 100 subsequent user executions. Include a stale-hint case
with no future locality benefit, an interleaved mutation, and a long-lived alias
that pins old storage. If the model simply rewrites object addresses and forgets
old links or temporary capacity, it is not a valid relocation experiment.

The pinned Motoko collector prioritizes high-garbage partitions and evacuates
them subject to available space; its source does not establish access-heat
sorting or a 64 KiB co-use objective. Its feasibility depends on compiler/runtime
roots, forwarding and barrier machinery. See the exact-source
[Motoko mechanism review](../../rrt/motoko-tracing-transfer-2026-10-19.md).
Space compaction and grouping frequently co-accessed data are separate claims.

## Priority decision

Before proposing a production Store layout, first add the strong shared-small-
segment baseline and hard lifecycle split. Then test any residual advantage
against entry/prelude and initialization sensitivities. Keep throughput and
moving-maintenance claims out of the fixed-trace result until their feedback,
coordination and complete charged work are represented. None of these omissions
retroactively invalidates the checked A/D arithmetic inside its stated scope.

Only this review file was authored. No shared simulator/production changes,
builds, IC executions or commits were performed.

## Follow-up: fresh audit fixes and stronger baseline

Read the new [physical](physical-audit.md), [workload](workload-audit.md),
[experiment](experiment-audit.md) and [maintenance](maintenance-audit.md) reviews.
The physical audit identifies two concrete model-assurance/reporting defects,
distinct from the target-cost limitations above. Their frozen fixes pass all
46 Python tests independently, with unchanged sources during the test.

- Live slots, segment extents and outer reservations are checked when used,
  rather than only after the trace. The reproduced transient duplicate-slot
  fault now fails before either object's write/free. These interval structures
  are **unmetered host assurance**, not a proposed free runtime lookup. Actual
  Store admission, bounds, ownership and relocation costs remain outside this
  abstract model unless explicitly represented. This is not Rust or IC safety
  qualification.
- Active free slots now report 8-byte links within 16-byte header extents,
  separately from their reusable full-slot capacity. These are nested/overlapping
  residency categories, not new reservation. Inactive empty-segment header bytes
  are separately labeled stale. The new fields do not change A/D, high-water or
  historical capacity totals.
- `shared-segmented` is a globally shared size-class policy with sequential,
  8-byte-aligned 4/16/64 KiB segments. It has no packed-backing or summary layer,
  and retains the existing paid controls, links, reuse and explicit limits.
  A test matches it exactly against the experiment auditor's independent policy
  adapter. It is a stronger control, not a newly established universal winner.

Checked all 15 [selected](../audit-fixes/selected.json) and
[large](../audit-fixes/large.json) rows for price/phase arithmetic, memory-field
relationships and equal logical trace/work/state within each comparison. All
ten historical dense/compact rows preserve their prior page/counter, placement
and historical memory values exactly: host assurance has not acquired fictitious
runtime cost. Reproduced every output field of these four rows:

| Trace, seed 1, cleanup 32 | Policy | Projection | Reserved bytes |
| --- | --- | ---: | ---: |
| mixed-batched | dense | 149,360,000 | 2,621,440 |
| mixed-batched | shared-segmented | 114,080,000 | 1,867,776 |
| mixed-batched | shared-compact | 117,440,000 | 2,097,152 |
| reducer-large, common 128 KiB directory | shared-segmented | 84,560,000 | 31,711,232 |

The existing large dense/compact values remain 82.56/85.92 million. These results
strengthen the distinction between packing and an explicit 64 KiB backing layer.
The experiment audit also demonstrates offset reversals; the workload audit
demonstrates representation/scheduling sensitivities. None establishes complete
IC instructions, throughput, recovery, upgrades or a universal layout choice.

Frozen source: model
`f6a8cec5680c581f704dc0ac18e2f23a9f337bc881eeacf795fd2fbbb5b4a442`,
policies `47893c8f5023f351637a2ef3b9bc24044a7011d9a3279c3951dedbb14a396f9f`,
runner `ae436742dd1654bd64f40ee28b774761ee5fdbe03256b265f9ccc4206b2503fc`.
Packet SHA-256 values are
`6483f3b2919d0f916b7a56879951e29687f34ed123f7368e41300808bb83d05a`
and `2fc744d068d456cde449d3c571b0c6abe27cff01f789565bb9bbf3d126bf2fc0`.
All source/result bytes stayed unchanged across reproduction. Historical packets
retain their original source receipts; they must not be relabeled as new runs.

Final wording review of the paper, model notes, historical results, correction
packet and [audit summary](../audit-summary.md) found no remaining interpretation
blocker. They distinguish the historical 40-test source from the corrected
46-test source, host assurance from simulated runtime work, embedded free-link
residency from new reservation, and per-canister summary capacity from summed
usage. They claim neither throughput/upgrade qualification nor a universal
layout winner.

The clarified next target is several ledger B+trees totaling 2–4 GiB of live
state per canister. Current fixed tables and explicit-object runs do not cover
that scale: 512 summaries describe only 32 MiB of small-subslab backing. Even
2–4 GiB of backing capacity would require 1–2 MiB of 32-byte summaries before
other metadata, spanning 16–32 charged regions. That does not mean every call
touches every summary region; paid lookup/growth geometry and actual search
paths determine the sets. The documents correctly leave this as a future model
and qualification target. No additional experiment was run for that conclusion.
