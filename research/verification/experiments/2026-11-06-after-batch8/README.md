# Verification research after batch 8

6 November 2026, factory `36cd38189716d40d7d3b6640d75b469ee5e8ad5c`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Four researchers audited separate
areas in isolated worktrees; integration reviewed assurance, proof reuse and
cross-layer dependencies. Reports inspect the current implementation and
authored proof/qualification source. No compiler, prover, target, benchmark or
verification-tool test suite was run by this research. No old cleaned evidence
was reconstructed or independently reconsumed. Documentation checks are separate.

| Area | Source audit |
| --- | --- |
| Receipts, trusted leaves, report admission, composition and peripheral coverage | [Assurance](assurance.md) |
| Physical byte ownership, sparse callbacks, native growth and Wasm authority | [Physical providers](physical.md) |
| Buddy-to-slab handoff, free-cell tickets, allocation and owning containers | [Allocators](allocator.md) |
| Stable authority, Hylix, Minima, Store and upgrade admission | [Engines and Store](engines-store.md) |
| Indexes/planner, parsing/publication, executor and durable workflows | [Application and protocol boundaries](application.md) |

The [next-batch proposal](../../../../verification/docs/next-batch9.md) selects ten small
contracts, their controls and dependency order. The [finished batch](../../qualifications/batch8.md)
retains exact historical qualifications. Neither a new report nor a sum of
overlapping proof counts establishes a whole allocator, engine, Store or
application theorem.

The highest-value work follows the same resource through actual operations:
metadata to payload loans; buddy bytes to slab header/cells; free cells to live
tickets; engine pages to initialized publication; module cells to scoped Store
loans. Small upper-layer contracts can proceed independently with explicitly
supplied lower-layer laws. Full entry/growth, general histories and VM resource
construction remain distinct design/feasibility frontiers. Research found no
additional confirmed runtime defect; the counter remains **2**.

## Peer-review corrections

Physical and allocator researchers reviewed each other's plans; engine and upper
layer researchers did the same. They also checked the synthesis; assurance
received a separate source review. Corrections made before integration:

- Buddy orders0/1 need new multi-split/bitmap/rebin proofs. A 256-byte class-0
  slab has a 32-byte header and 224-byte payload; the old 512-byte projection
  cannot be reused over it. Class15 retains a 96-byte tail. Typed headers follow
  initialization, with one split/moved permission and no duplicate image owner.
- Pop-two then nonempty prepend needs at least three initial free nodes and a
  live neighbor. The earlier two-node seed cannot witness that sequence.
- Sparse callback clients explicitly exclude growth/reentry, derive saved-image
  validity from the actual receiver origin, and cover reachable rejection and
  empty-boundary cases without dereferencing an empty slice.
- Executor generation exhaustion uses a separately admitted well-formed
  high-generation seed; bounded fresh-constructor histories establish ordinary
  reuse, not billions of transitions.
- Equal-key index updates need checked call exclusion or an erased call trace
  to prove zero maintenance. Final-set equality and body-mutation rejection
  serve different purposes and cannot establish that property by themselves.

These were planning corrections, not runtime defects or new proofs. Tool,
native, model and implementation correspondence limits remain explicit.

## Validation

All four agent research branches are merged. The maintained documentation
check passes 1,773 local links in 281 Markdown files; an explicit check passes
79 local links in all seven new packet/proposal files. Research indexes and
whitespace checks pass. Product, proof, runner and tool-pin source are unchanged;
no new performance result or formal qualification is claimed.

All four research worktrees and merged branches were removed after review and
integration. Exact factory/SDK roots were clean, every tip was an ancestor of
main, all 844 inspected locks were available, and no own-user process command,
working directory, executable or descriptor referenced the selected paths.
Only authored Markdown is retained; no generated evidence, tool installation,
push or external deployment was part of this research.
