# Parent closeout IC review

No IC blocker remains for the selected implementation and measured scope. This
is a read-only review of main after integration, not another build or test run.
Only this note and its [audit receipt](evidence/parent-closeout-audit.json) were
added by this closeout task; no SDK code or benchmark input changed.

The reviewed SDK source is `00fd490426f612f3987d1d3580110691a30a2f5f`;
its 356-input inventory remains
`19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`.
I checked the current bytes of all 356 inputs, all five successful phase
receipts and before/after guards, their script/log hashes, and owned-process
cleanup. The [final packet](../../../archive/artifacts/2026-10-17-store-next/qualification.json)
correctly combines native, applications, memory, pinned collections and raw
lifetime batches. Native has 1,349 executions in 260 suites, with three existing
ignored examples. All thirty distinct general correctness Wasm hashes match
their execution reports/manifests: 14 application binaries, three memory
binaries, twelve collection binaries and one raw-lifetime binary. The focused
migration controls retain their separate fixture/artifact boundary.

The pinned collection rerun additionally has twelve verified compiler-input
units, 141 distinct verified source inputs, 62 matching artifact files and ten
successful worker reports. Every recorded worker/server is stopped and reaped,
and owned temporary directories are removed. The earlier collection wrapper's
exit 1 remains a failed guard receipt: runtime cases passed, then dependency
regeneration changed lockfiles. The research infrastructure correction preserves
the original libc 0.2.190 pin and records the missing optional Principal entry;
the explicit locked rerun exits 0. It does not change the SDK freeze or the
already measured benchmark inputs. The report does not relabel the first wrapper
as successful or count its repeated cases as additional coverage.

The [full comparison](../full-comparison/summary.json) has no positive residual
to waive. I verified the CSV hashes and recounted both scopes: 2,850 of 2,940
rows are equal and 90 save exactly 22 instructions. Of 10,634 message positions,
10,544 are equal and the same 90 save 22. Body and inner deltas agree. All 177,696
available committed operation-memory comparisons and 429,648 step-memory
comparisons are equal; unavailable counters remain unavailable. This is a
preservation gate, not a meaningful general throughput or peak-memory claim.

The final [migration summary](final-summary.json) supplies the separate stronger
fixture checks: 42 scalar operation rows and 60 payload rows have no increases;
the latter has three exact restored-state repeats and baseline-identical memory
counters, including prepared growth/fill/split boundaries. The 128 MiB source
payload contains 96 MiB actually transformed and 32 MiB adopted unchanged.
Both placements pass every-byte/identity checks, late-trap restoration and queued
update version checks. A fresh default-configured stable instance passes one
attempt without snapshots or an earlier failure. All four oversized independent
Stack installation cases pass; baseline's four expected `BudgetExceeded` cases
remain separate. Rejected bulk builders are not qualified production variants.

The [central report](../../2026-10-17-collection-notes/2026-10-17-store-next.md),
[entry paper](../../../../docs/kernel.md) and
[canonical paper](../../../archive/docs/ver1/design/kernel.md) keep the relevant limits:

- The 300-billion installation instruction allowance and 8 GiB stable access/
  dirty allowances remain finite across slicing. Distinct stable tracking is
  at 4 KiB; writes also count as access. Source and destination do not receive
  separate access allowances. Wasm growth uses 64 KiB units.
- The 500 GiB stable-capacity maximum does not qualify a full rewrite of that
  capacity. There was no 8 GiB boundary experiment or 200 GB rewrite. Above-4-GiB
  address tests preserve sparse markers; they do not populate 4 GiB of records.
- Startup instructions cover the post-upgrade prefix through bind after
  conversion, activation and cleanup. They exclude the lifecycle tail,
  pre-upgrade and compilation. Timed ordinary bodies have their own Candid
  boundary. Charged cycle intervals and client ticks are not exact conversion
  instructions or DTS slice counts.
- The approximately 541 MB allocation and 956 MB backing extent are different
  from 128 MiB payload. Post-run extents are reusable capacity, not measured
  intra-call peaks, replica RAM or node disk.
- Controlled rate gating is explicitly disabled without enlarged instruction/
  page budgets. The fresh default control is separately identified. The measured
  binary is PocketIC 16.0.0, pinned to IC `fc21803c…`; newer nearby source is
  reviewed separately and its cost model is not substituted.

The [consuming design](../upgrade/consuming-design.md) remains an unimplemented
research proposal. Keeping transient continuations does not preserve arbitrary
future source reads or prove alias exclusivity. Source groups must actually
return free fragments to allocation usable by the target; merely unlinking a
record does not establish physical reuse or ownership transfer. The proposed
flat reference-free sole-inbound Map is explicitly narrower than the existing
generic converter. Whole-installation rollback does not recover earlier
committed messages; any multi-message consumer needs its own access and forward
recovery contract. Reuse cannot reset the IC's finite page/instruction budgets.

The coordinator incorporated the wording refinements from this review:
previous committed snapshots are not described as certified query responses;
the independent Stack's actual IC proof is acknowledged; the selected path is
ordinary target insertion rather than a bulk builder; and restricted consuming
source reads/staged abort are distinguished from external snapshot queries.
Existing typed PocketIC helpers and canonical Candid/export checks remain the
client/build contract; no new client framework or universal ABI proof is claimed.
