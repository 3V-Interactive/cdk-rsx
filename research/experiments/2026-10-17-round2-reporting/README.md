# Round-two reporting

All new comparisons use the single [round baseline pin](../../archive/artifacts/2026-10-17-round2/baseline.json): commit `d8635bfe951e98561d0b25703155a030d6e7054d`, full run `005041`, and its frozen Map points. Historical helpers and measurements remain unchanged. No baseline is inferred from a helper's historical default.

Run from the repository root. The existing focused planner/runner is reusable; its comparison command must receive the explicit control:

```sh
python3 research/experiments/performance-candidates/gate.py compare bench/results/CANDIDATE --baseline bench/results/2026-10-17-005041/merged/api.json
python3 research/experiments/performance-candidates/compare-points.py --baseline research/artifacts/2026-10-17-optimized-store/points --candidate research/artifacts/2026-10-17-round2/CANDIDATE/points --output research/artifacts/2026-10-17-round2/CANDIDATE/point-comparison
python3 research/experiments/compact-access-bench/compare.py bench/results/2026-10-17-005041/merged/api.json bench/results/FINAL/merged/api.json research/artifacts/2026-10-17-round2/comparison
```

Only completed, qualified final evidence belongs in the full report:

```sh
python3 research/experiments/2026-10-17-round2-reporting/report-final.py \
  --baseline-metadata research/artifacts/2026-10-17-round2/baseline.json \
  --comparison research/artifacts/2026-10-17-round2/comparison \
  --points research/artifacts/2026-10-17-round2/FINAL/point-comparison/points-comparison.json \
  --full-report bench-FINAL.md --decision-record research/ROUND2-DECISIONS.md \
  --qualification native=research/artifacts/2026-10-17-round2/FINAL/native-summary.json \
  --qualification ic=research/artifacts/2026-10-17-round2/FINAL/ic-report.json \
  --candidate accepted=research/artifacts/2026-10-17-round2/CANDIDATE/report.md \
  --output bench-FINAL-comparison.md
```

All paths must exist; the output must be new. Repeat qualification and candidate options as needed. The helper validates complete 54-cohort/three-trial API data, both instruction counters, all body-or-inner regressions, committed population memory, actual Wasms, point oracles and evidence hashes. Qualification/disposition links describe the measurement owner's decision; the helper does not infer acceptance from their filenames.

The baseline points retain their original `004522` source identity. The metadata pins the historical point comparison and the strict single-test `004522→005041` refreeze receipt; the reused validator checks that lineage against the baseline full run. This exception applies only to those exact baseline points. New candidate points must have the same source manifest, Map Wasm and PocketIC identity as the candidate full run. No candidate refreeze override exists.

Read cases execute inside updates. Body and inner counters are separate intervals, neither a whole IC-call cost. One-trial screens stay exploratory; they cannot serve as this final report's full-suite input.

RTree full paged loops run within one update using an in-memory cursor, so transient admission survives between pages. They do not measure client pagination across messages: decoded cursors readmit their frames.

Offline checks perform no builds or canister calls:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 research/experiments/2026-10-17-round2-reporting/test_report_final.py
```

The one temporary self-comparison uses the existing control measurements twice to check completeness and zero deltas; it is deleted automatically and never published as candidate evidence.

## Standalone gates without point runs

The no-point helper derives coverage from each complete gate and requires the same explicit baseline pin. It does not assume a permanent case count or claim a Map rerun. It validates raw catalogs, medians, frozen candidate inputs and cleanup receipts through the existing gate-report validator, then lists both instruction counters, every regression and every changed population-memory metric.

```sh
python3 research/experiments/2026-10-17-round2-reporting/report-gate.py \
  --baseline-metadata research/artifacts/2026-10-17-round2/baseline.json \
  --gate bench/results/2026-10-17-round2-sequence-windows \
  --output research/artifacts/2026-10-17-round2/sequence-windows/report.md
PYTHONDONTWRITEBYTECODE=1 python3 research/experiments/2026-10-17-round2-reporting/test_report_gate.py
```

One-trial reports explicitly leave candidate repeatability unestablished. The tests inspect already completed RTree and Sequence gates and render only in memory; they publish no measurements or reports. The final full-suite adapter is unchanged by this helper.
