# Consuming installation conclusion

P0 (`6c8f999`) and P1 (`2c0564e`) are rejected performance experiments for this
round. Neither API/adapter belongs in main. Import the research directory and
archived patches, not those source commits. The normal actor, replayable staged
conversion and ordinary collection paths remain the selected implementation.

The narrow proof worked: a once-declared flat source with one persistent inbound
edge and reference-free values can be consumed under an installation-wide trap
boundary without replaying source reads. The declaration reader cannot escape
into its mapper. Actual IC traps after early/middle/final release restore callable
V1, both backings, all payload/adopted data and reference counts. Large controls
cover 49,152 changed entries plus 16,384 adopted entries (128 MiB logical payload)
in both placements, with failures at 16/24,576/49,152 changed entries. The IC
lane owns the full raw receipts and exact source-instrumentation archives.

The separately instrumented original candidate also demonstrates real target
reuse and Store peaks, not merely lower final live counts. At the large cohort,
allocated peak falls from 947,037,440 to 541,493,504 bytes; group reservation peak
falls from 947,112,960 to 541,542,400 bytes. There are 3,358 exact original-start
reuse events, versus none for the copying baseline. The derived
[peak/rollback summary](evidence/ic-original-peak-summary.json) pins the raw
receipt hashes. These are overlapping Store accounting metrics, not additive
memory totals, transient frontier measurements or replica RAM. Instrumented
instructions/cycles are excluded from the performance decision.

That success does not meet the ordinary-operation gate. P0 has material costs up
to 21.28% higher. P1 holds old Index allocations until cutover and removes most
of the largest stable penalties, but retained maximum insertion remains 6.45%
higher. Every measured triplet is exact from the same restored population; raw
increases are retained. Detailed results and source pins are in the
[flat report](README.md), [P1 report](payload-only.md), and IC lane receipts.

## What the traces establish

Recorded capacity/reservation changes match. A concrete persistent alignment
difference exists: the same 43,344-byte retained payload write occupies one
64 KiB region in the copying baseline and two in the consuming candidate.
The complete persistent dirty union in that native reconstruction grows from
three to four regions. P1 does not remove this difference. Thus recycling has
changed a later operation's physical footprint without deferring slab growth.

This does not fully attribute every instruction. Native backend traces omit
Wasm heap/stack and use logical offsets translated with the retained anchor;
different installation histories may also change surviving allocator bins,
scratch and binding placement. The IC peer's pinned replica source explains
80,000-instruction retained access/dirty quanta, but those charges are neither
subtracted nor treated as a waiver. The unexplained small residuals remain
unexplained.

Direct handoff of the original tail slab would not by itself fix the known small
cohort. Its V1 block starts at logical 156,160, with payload capacity 65,472.
A 43,344-byte target write would occupy actual retained
`[16,933,504,16,976,848)`, spanning regions 258/259. The source layout already
straddles; preserving that address is not a locality proof.

## Design-only next options

- **Whole-payload handoff.** A bounded collection-owned leaf workspace could
  decode/map all needed old bytes before transferring one complete allocation.
  A Store operation would need fresh ownership/incarnation and exact source and
  target allocation-list, group/live/reservation, cache and stale-authority
  accounting. No old handle could remain valid. This may avoid free/allocate
  traffic and peak coexistence, but it inherits source alignment and does not
  predict a fix for retained 100. Different slot widths, capacities and leaf
  shapes require explicit eligibility or a non-destructive fallback chosen
  before consumption. No such API is implemented.
- **Placement policy.** A collection/group refill policy could account for the
  actual backend anchor and physical tracking boundaries when placing payload
  and index regions. It must retain ordinary topology and payload capacity
  history, and qualify padding, backing growth, allocation/reclamation and all
  later operations. Aligning one example is insufficient; neither a role tag
  nor holding old Index blocks guarantees the target's physical footprint.
  No normal allocator path is changed by this research.
- **Owned continuation through bounded scopes.** Reusing the existing job pins
  and birth capture while retaining a transient task could test whether more
  scope-equivalent allocation lifetimes reduce heap-history differences. All
  source declarations must still finish before destruction; no ancestor replay
  or unrestricted later source reads may return. A general graph also needs
  bounded dynamic-child capture, not the complete-budget birth vectors. This is
  a separate research direction, not a default actor switch.

The [exclusive opaque-child design](exclusive-child-design.md) is likewise
deferred. Every ancestor requires its own exclusivity and target-replacement
proof. No child implementation, P2, broad P1 matrix or 256 MiB test was added
after rejection. Future work needs a concrete prediction and matched footprint
and cost evidence before another production candidate.

## Reproduction and integration

Both complete source-only patches, source inventories, exact reconstruction
receipts, native outputs, and actual-build compiler contracts are tracked under
this research directory. They do not depend on retaining an experiment branch
or ignored SDK snapshot. Follow [source/README.md](source/README.md) to reconstruct
the chosen SDK on baseline `1eadee2` before invoking its native or IC commands;
unpatched main does not contain the consuming APIs.

The IC and allocator lanes separately archive their raw receipts, tracer sources,
instrumentation patches and artifact/source hashes. Their claims remain bounded
to those pinned measurements. No journal, compatibility API, dormant feature flag
or second migration engine needs to be carried into main for reproduction.
