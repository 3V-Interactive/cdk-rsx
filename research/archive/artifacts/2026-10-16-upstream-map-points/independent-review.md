# Independent reference audit

Read-only reviewer: `/root/compact_review/upstream_bench_audit`.
Result: **PASS, no blockers**, reported 2026-10-16 UTC.

The reviewer independently checked:

- Actual deployed Wasm memory flags: upstream memory32; RSX control memory64.
- All 312 upstream samples, matching 52-case workloads, verified neighbors and
  exact three-trial repeatability. Search outputs, checksums and examined counts
  were recomputed independently.
- Frozen source archives/manifests; upstream package files against registry
  `.crate` archives, and their checksums against Cargo.lock.
- Host-runner equivalence, artifact hashes, before/after input guards and exact
  owned PocketIC cleanup.
- All 52 comparison JSON/CSV rows and the 12 initial research-report instruction
  rows; exact 430/441/488 body-minus-inner overheads.
- Source-derived node, allocator, lazy-value and translation-cache descriptions.
- Disclosure of lazy Find materialization, root-scope versus direct map access,
  pointer width, committed capacity accounting and the historical split probe.

This review applies to the frozen upstream reference and original format-8
comparison. Any later accepted RSX candidate columns have separate qualification
and provenance; this audit does not retroactively qualify a future candidate.

## Current RSX point additions

The same reviewer subsequently audited the current accepted point candidate at
`research/artifacts/2026-10-16-compact-access-final/points-candidate/`.
Result: **PASS**.

All 52-case body/inner columns for all six stacks, raw input hashes, exact
requests, results, checksums and neighbor-verification lists were checked.
The updated report's 12 instruction rows and four capacity rows match the raw
samples. The insertion median reductions versus direct upstream are
16.0012% retained and 3.19999% stable. The former comparison is preserved as
`comparison-before.csv/json`.

This addition qualifies the comparison arithmetic and matched point subset;
broader RSX qualification is owned and recorded by its measurement task.

## Candidate status correction

After the point-comparison audit, the broader RSX matrix found material deletion
and allocation regressions. The RSX figures above remain valid measurements of
the frozen point candidate; they are not qualification of an accepted final
implementation. Upstream sources, artifacts and samples are unchanged.

## Admitted-private-access candidate comparison

The same read-only reviewer audited the later private-access additions: **PASS**.
All ten stacks × 52 cases were checked against raw hashes, medians and logical
oracles, including the 12 main instruction rows, six body/inner progression rows
and four capacity rows. The private candidate insertion reductions versus direct
upstream are 7.4290% retained and 0.5431% stable, correctly rounded in the report.

The explanation of Store's unsafe private-read contract and its Map/Sequence
call sites matches the source. This is a comparison/source-description audit,
not a full safety audit or attribution of a fixed cost to individual accesses.
Broader candidate acceptance remains subject to its separate qualification gates.
The prior comparison is preserved as `comparison-2305-checkpoint.csv/json`.

## Final qualification status

The orchestrator accepted the same measured private-access iteration after the
separate broad gates passed: 944 overlapping native executions, 13 fresh Wasms,
and the complete 6,012-sample API matrix. Its 2,004 matched rows contain 1,966
improvements and 38 regressions; acceptance does not imply universal improvement.
See [correctness qualification](../2026-10-16-compact-private-access/qualification/qualification.md),
[full matrix](../../../bench-2026-10-16-234007.md) and
[comparison](../../../bench-2026-10-16-234007-comparison.md).
No upstream or RSX point measurements changed for this status update.
