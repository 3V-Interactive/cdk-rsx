# Private LOS evidence index

The [dated report](../../benchmarks/2026-10-31-private-los.md) owns the measurement tables and conclusions. This archive retains the selected shared-workspace run, the initial per-query-workspace baseline, independent proofs and separate reference controls.

- [Exact costs and comparison numerators](cost-summary.json); [selected results](selected-results/results.json.gz) and [initial results](initial-baseline/selected-results/results.json.gz).
- [Map endpoints and program contracts](maps.json), [map drawing](maps.svg) and [generated circuit](source/generated/programs.rs).
- [Selected independent audit](review/reuse-actual-audit.json), [initial audit](review/actual-audit.json), [geometry/source review](review/independent-review.md) and [publication checks](publication-checks.json).
- [Selected counter proof](counter-checks/correctness.json.gz) and [initial counter proof](initial-baseline/counter-checks/correctness.json.gz); counter images supply no performance rows.
- [Original 91-case execution repeat](algorithm-regression/results.json.gz); [separate WASI OT receipts](ot-reference-repeat/) and [exact reproduction module](ot-reference-repeat/reproduction.wasm.gz).
- [Native-reference receipt](native-reference-receipt.json), [original/selected binary mappings](native/binary-mappings.json) and [frozen compiler proof](compiler.md).
- [Measured source snapshots](source/measured/), [host snapshot](source/host/), [complete source hash index](source/source-archive-index.json.gz) and [debug/source path index](source/debug-sources-index.json.gz).
- [Full trace hash indexes](all-trace-hashes.json.gz), representative captures under each run directory and [retained-file hashes](file-index.json).
- [Report and curation generator](report_private_los.py).

Selected primary/counter qualification covers 90 actual N1/10/100 populations and 818 complete traces. Actual IC OT and the full private protocol remain blocked. WASI fuel covers the standalone reference fixture and is never translated into IC instructions or combined with circuit stages.

This is a compact, partial repository reproduction snapshot. Full SDK/debug/source archives and most raw captures remain at `/srv/shared/code/newstack/playground/private-los-20261031`; the indexes retain their exact hashes and original paths. Replaying complete raw audits requires those local originals. Rebuilding elsewhere requires the pinned SDK/compiler/dependencies and fresh canonical artifacts. The compact snapshots do not form a standalone full build closure, and recorded absolute paths are historical mappings, not fresh build receipts.

Current guide changes postdate measurement. Native/reference generation, canonical builds and host-runner commands were qualified separately; no new end-to-end packaging-script execution is claimed.
