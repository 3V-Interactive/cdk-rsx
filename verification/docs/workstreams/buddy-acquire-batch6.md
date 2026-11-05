# Buddy split-loop composition

Factory starting point `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The SDK is unchanged. This is a
deductive composition of the actual acquisition split loop, following the
[existing local selection/split checks](buddy.md) and
[coalescing fragment](allocator-refinement.md). Native64 little-endian and the
existing explicitly imported primitive laws remain its target/trust boundary.

## Actual code and resource

The [runner](../../tools/buddy_acquire.py) extracts a contiguous SDK fragment
starting at `while found > order` and ending after `live_spans += 1`. It retains
every source byte, including the decrement, sibling address, insertion and
counter update. Only an enclosing function/unsafe block is added. Selection,
initial free-node removal, provider acquisition, global bins and returned
payload-pointer construction are outside this fragment.

The [checked shadow](../../proofs/allocator/creusot/acquire.rs) passes strict
source erasure against that exact fragment. Its caller supplies a genuine
`Perm<PageHeader>` tied to the actual pointer, correct summaries, a bounded live
counter, and an aligned selected interval with no free overlap. This is header
ownership, not a manufactured payload permission. In particular, the scalar
interval must still be connected to the provider's real live byte resource by a
future whole-acquisition consumer.

The checked contract preserves pointer identity and every named
nonallocation field, increments the counter exactly once, maintains summaries,
and connects **all 256 cells of the same input/output execution**:

```text
free_after(cell) + allocated_target(cell)
    = free_before(cell) + selected_pending_interval(cell)
```

Both sides remain at most one. The starting header is observed after removal
of the selected free node. Connecting that removal and the preceding numeric
selection to this contract is a separate handoff, rather than an assumed
high-level acquisition theorem.

## Universal lifting without replay

`split_coverage_all` receives two fixed snapshots of the eight metadata words.
A checked ghost loop ranges over cell indices `0..256`, preserving the result
for every already visited index. For each index it consumes the existing
independently qualified insertion fact and a newly checked split-geometry fact.
Neither snapshot changes and no allocator mutation is performed in this loop.
Its final universal result therefore concerns one transition, rather than
separate executions at different ghost-selected cells.

The real split loop snapshots its header around each actual `set_free`, consumes
that universal lemma, and carries a universal conservation invariant to the
requested final order. This proof structure can also lift an appropriate
pointwise merge primitive for the separate release workstream. All loops and
bookkeeping added by this composition are proof-only.

The two owning clients supply real fresh header resources and consume them
afterward. One splits the upper page half through all seven orders; another
executes the zero-split path. They establish reachable, useful preconditions
without asserting a complete physical allocator history or host allocation
availability.

## Acceptance and boundaries

The complete positive at `ca370268` passes **19 reports, 109 independently
inventoried main/imported goals and 304 closed leaves**. Within that population,
the five new acquisition reports have **36 goals and 117 closed leaves**. The
remaining fourteen reports recheck the existing geometry/bitmap/coalescing
producers. All eleven required positive native harnesses and four designated
native counterexamples are freshly checked before proof search and revalidated
at consumption. Strict erasure, complete task/translation/import inventories,
source/staged/metadata/checkout identities and pinned tool/configuration checks
pass. The original five-second/1000-MB profile and depth six are unchanged.

At `0d888867`, the first complete positive was unqualified: pure geometry closed
three of four leaves, and the actual split loop closed 56 of 58 main leaves.
Universal lifting and both owning clients closed. A read-only replay of those
failed tasks identified two exact `set_effect` conversion obligations. The
follow-up applies the existing bitvector mode to the split shadow and uses
finite-order cuts for the checked interval arithmetic; it changes no contract,
runtime body or primitive trust declaration.

All three designated controls pass at the same frozen source
`ca3702685a91f8f3626064e34c75f0c3bc669cac`:

| Control | Required and observed rejection |
| --- | --- |
| Changed decrement | Replacing `found -= 1` with `found -= 2` fails exactly the split shadow's strict-erasure check, with compiler exit one. |
| Wrong counter frame | All 19 reports/109 goals remain present; 310 leaves close and only the injected counter postcondition stays open. |
| Wrong universal conservation | All 19 reports/109 goals remain present; 309 leaves close and only the altered universal conservation postcondition stays open. |

Both logical controls require exactly exit one, the one designated main-goal
diagnostic, the two expected root error summaries, every imported/support goal
closed and exactly one open main leaf. Unrelated compiler/prover failures,
missing/extra reports or imported goals, crashes and changed inputs are rejected.
These strict diagnostic checks were added after integrating-agent source review.

All **329** verification-tool unit tests pass, including seven new
source-correspondence/control-admission regressions. Documentation checks pass
at 1,476 local links/224 Markdown files; research indexes and the committed diff
against `ee1a0883` are clean. No production bug or SDK change was found in this
workstream. Solver wall time is not a runtime instruction measurement.

The subsequent [release composition](buddy-release-batch6.md) strengthens the
shared coalescing producers and centralizes exact logical-rejection diagnostics.
At its frozen source `541b9d21`, this acquisition runner freshly passes the
expanded **25-report/137-goal/375-leaf** positive and all three controls. The five
acquisition reports retain their original source bodies; the larger population
also qualifies the shared universal release and actual-counter clients. The
earlier `ca370268` result above retains its original nineteen-report identity.

No new trusted function, allocator algorithm or changed solver budget is added.
The existing numeric, bitmap and per-cell insertion bridges retain their explicit
cross-verifier assumptions and independent source/report/log/tool checks.
Verification of the new ghost induction does not turn those imports into a
shared proof kernel. Generic raw physical semantics, full bin representation,
live allocation identities, provider provisioning/growth, and compiled Wasm
remain outside this proof.

```sh
python3 verification/tools/buddy_acquire.py all
python3 -m unittest discover -s verification/tools -p 'test_*.py'
```

Generated output belongs in ignored `verification/tmp/`; only these authored
findings, the proof, its runner and reusable regression tests are committed.
