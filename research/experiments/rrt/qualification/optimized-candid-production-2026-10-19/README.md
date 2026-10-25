# Optimized Candid production qualification

[Compact index](qualification.json) pins the existing source, native checks,
artifacts, raw results and independent audits. Raw evidence remains in ignored
`rrt/tmp/perf-round8/` directories. No source snapshots or full audits are
duplicated here. See the [adoption report](../../optimized-candid-adoption-2026-10-19.md).

Runtime source is `553d134d`; `37f67faf` changes only host source-root selection.
The named Candid/derive forks preserve archived optimization `ee0667f9`, with
documented mechanical edition 2024 edits. Management 0.11 Rust schemas are
unchanged. Direct dependencies provide one canister Candid trait identity, with
no downstream patch. Public Candid format and internal Wire remain unchanged.
Historical `d5bba17e` measurements stay bound to their original binary.

- HRRT16: 158.386064097B instructions, −14.65115%; 53 rounds versus 54, tail 0.
- RRT16: 531.854008571B including tail, −0.552638%; 88 combined rounds versus 86.
  Ordinary 86+2 tail and observer 87+1 tail differ by one primary round.
  p95/max increase 600ms; this is not a throughput win.
- SDK screen: 100/100000 accounts, one trial, 856 measured updates per arm.
  Workload-weighted instruction savings: 5.397% retained, 5.5081% stable,
  6.1115% heap; upstream is exact. Equal-case means are separately pinned.
- Focused native checks and the actual IC codec fixture pass. The latter covers
  arguments held across await, competing query/trap/pressure, fallback and
  reallocation/drop. Changed-binary KEEP happens after work drains; root data
  survives, transient state resets, and the post-KEEP async call passes.

Both heavy workloads finish all work, 1024 block checks and final certified
prefixes 1724 on all 16 canisters. Tail costs precede administrative memory
inspection. Memory figures are logical capacities, not live bytes or RSS.

The pinned formatting check **fails** on 17 new/vendor/test paths and 15
preexisting Store/Collections paths. Frozen vendor formatting was retained for
source attribution; no full formatting-gate pass is claimed. Mechanical edition
compiler failures, the first native fixture error and reporting-only containment
failures remain recorded. Reporting was fixed without rerunning the workload.
