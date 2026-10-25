# Round 2 measurement workflow

The control is commit `d8635bfe951e98561d0b25703155a030d6e7054d`, the complete [005041 API run](../../../bench/results/2026-10-17-005041/merged/api.json), and its [100k Map points](../2026-10-17-optimized-store/points-comparison.json). [baseline.json](baseline.json) pins the exact source, installed Wasms, runner and raw results. No measurement in this round uses the older `234007` control implicitly.

The measurement owner controls live source edits, both existing Cargo targets and PocketIC runs. Authors prepare independently reviewed patches against this commit in isolated source directories; they do not build or edit live production files. A candidate records its exact base, forward patches, native test results, source closure, actual Wasms, compiler inputs and runtime. Reverse its own patch before the next standalone candidate. Do not reset unrelated research or documentation changes. A cumulative candidate explicitly names its predecessors.

## Focused screens

Each profile contains complete operation catalogs for explicit collection/placement/size cohorts. One-trial screens are exploratory and do not establish repetition. The control has three exact trials. All case counters, inner counters and population-memory differences remain visible, including regressions.

| Profile | Cohorts | Cases | Wasms | Purpose |
|---|---:|---:|---:|---|
| rtree | 6 | 132 | 2 | Every RTree size, sparse requests, full paged scans, population and mutation. |
| ordinary-read | 12 | 470 | 8 | RTree and NodeStore 10k/100k plus Map and Deque 100k controls. |
| allocator | 14 | 564 | 12 | Map/Set/NodeStore allocation/deletion, sequences, dynamic Cell/Blob changes. |
| shared-cache | 22 | 892 | 14 | Broad access paths, including all Set sizes and small metadata-heavy objects. |
| sequence | 18 | 588 | 6 | All sizes and both backings across Deque, HistoryRing and AppendLog. |

For a narrow RTree/read-codegen candidate, start with the two-Wasm RTree screen, then broaden promising candidates before combination. Other profiles may be reduced only by explicitly preserving the affected complete cohorts and recording that narrower scope. Existing 52-case, three-trial Map points cover eight insertion/hit positions, misses, a historical split candidate, neighboring/scattered/append batches and searches. Run them for shared admission/metadata changes and the final combination; no new benchmark endpoints are needed.

The existing gate archives selected artifacts and source inputs; it never copies Cargo targets or canister snapshots. Its API output directories must be under `bench/results/`. Reuse `bench/target` and `ver1/target`, short private `bench/tmp` paths, and the launcher's verified owned-process cleanup. Candidate builds and live-tree measurements are serialized. Independent final native/IC work may overlap benchmark execution once the combined production source is frozen.

```sh
# After frozen candidate builds and native checks:
python3 research/experiments/performance-candidates/gate.py plan \
  bench/results/2026-10-17-round2-NAME \
  --cohorts research/artifacts/2026-10-17-round2/profiles/rtree.json \
  --runner bench/target/x86_64-unknown-linux-gnu/release/api \
  --label round2-NAME --screen --candidate CANDIDATE_JSON
python3 research/experiments/performance-candidates/gate.py run \
  bench/results/2026-10-17-round2-NAME --jobs 24
python3 research/experiments/performance-candidates/gate.py compare \
  bench/results/2026-10-17-round2-NAME \
  --baseline bench/results/2026-10-17-005041/merged/api.json
python3 research/experiments/performance-candidates/compare-points.py \
  --baseline research/artifacts/2026-10-17-optimized-store/points \
  --candidate CANDIDATE_POINTS --output NEW_COMPARISON_DIRECTORY
```

The same-fixture body interval includes scope admission/finalization; inner excludes them. Both exclude Candid and host verification. Immutable read cases execute inside update calls, not ordinary nonreplicated queries. Page counts or changes in counters alone do not prove attribution to individual IC mapping events.

## Selection and final qualification

Prioritize ordinary checked-read/codegen and RTree access because the preceding accepted iteration left its largest material regressions in full RTree scans. Inspect sparse accesses as well as full scans; a smaller root-admission cost can hide inner regressions. Shared allocator/cache changes need unaffected-family controls, not only their best case. Measure memory alongside instruction improvements and preserve every rejected candidate's evidence.

The selected combination requires the full nine-family, three-size, two-placement, three-trial API matrix (6,012 samples), the 312 Map point samples, complete native/static checks and actual newly built application/IC Wasms including cached Store growth, upgrades and rollback. Final reports compare the combination directly with 005041; standalone improvements are not added together. The independent reviewer verifies source/patch identity, workload parity, raw arithmetic and cleanup before acceptance. Only the root agent commits the accepted result.
