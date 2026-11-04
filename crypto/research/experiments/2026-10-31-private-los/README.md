# Private LOS evidence index

The [dated report](../../benchmarks/2026-10-31-private-los.md) owns the measurement tables and conclusions. This archive retains the selected shared-workspace run, the initial per-query-workspace baseline, independent proofs and separate reference controls.

- Exact costs and comparison numerators; selected results and initial results.
- Map endpoints and program contracts, map drawing and generated circuit.
- Selected independent audit, initial audit, [geometry/source review](review/independent-review.md) and publication checks.
- Selected counter proof and initial counter proof; counter images supply no performance rows.
- Original 91-case execution repeat; separate WASI OT receipts and exact reproduction module.
- Native-reference receipt, original/selected binary mappings and [frozen compiler proof](compiler.md).
- [Measured source snapshots](source/measured/), [host snapshot](source/host/), complete source hash index and debug/source path index.
- Full trace hash indexes, representative captures under each run directory and retained-file hashes.
- [Report and curation generator](report_private_los.py).

Selected primary/counter qualification covers 90 actual N1/10/100 populations and 818 complete traces. Actual IC OT and the full private protocol remain blocked. WASI fuel covers the standalone reference fixture and is never translated into IC instructions or combined with circuit stages.

This is a compact, partial repository reproduction snapshot. Full SDK/debug/source archives and most raw captures remain at `/srv/shared/code/newstack/playground/private-los-20261031`; the indexes retain their exact hashes and original paths. Replaying complete raw audits requires those local originals. Rebuilding elsewhere requires the pinned SDK/compiler/dependencies and fresh canonical artifacts. The compact snapshots do not form a standalone full build closure, and recorded absolute paths are historical mappings, not fresh build receipts.

Current guide changes postdate measurement. Native/reference generation, canonical builds and host-runner commands were qualified separately; no new end-to-end packaging-script execution is claimed.
