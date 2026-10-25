# Historical collection benchmark evidence

The previous Store object/codec engine and its benchmark executables have been
removed. This directory preserves measurements of their exact frozen source and
artifacts; it is not a buildable collection benchmark workspace for the current SDK.
The retained/stable encoded suites, native handle campaigns, app scenarios and
old heap controls are historical. Their run/build launchers and RSX canister/runner
packages are retired, with no compatibility implementation.

Current runtime qualification uses the [RRT Heavy16 campaign](../rrt/README.md)
and its [compute-reset experiment record](../research/experiments/2026-10-20-compute-reset/).
The promoted SDK provides native retained containers. StableMemory remains a byte
provider; stable collection integration and a fresh public collection campaign
are pending. Historical collection numbers do not measure that new implementation.

## Preserved evidence

- `results/`, `artifacts/` and per-campaign artifact/input directories retain raw
  measurements, Wasms, interfaces, compiler/source manifests and qualification receipts.
- `reference/` retains the read-only imported Motoko source/harness and measured
  samples. Missing cohorts remain missing; no results are interpolated.
- Dated `.md`, `.json` and `.csv` reports remain evidence for their recorded
  versions. Existing subdirectory guides describe the historical harnesses;
  their removed executable commands are not current SDK instructions.
- Offline reporting, comparison and archive-audit scripts remain available for
  those saved records. They do not rebuild or qualify the promoted engine.
- `four-way/upstream/` and `app-scenarios/upstream/` retain independent upstream
  stable controls and source/evidence. The latter uses its frozen shared scalar
  protocol source at `app-scenarios/protocol/src/lib.rs`. These are historical
  reference controls, outside the production SDK and target policy.
- Independent Wasm observer tooling and `memory-scale/` remain: the latter builds
  a raw memory probe and uses no removed Store or collection APIs. Neither is a
  current collection-performance claim.

Read [measurement.md](measurement.md) before comparing archived results. Complete
entry instructions, component intervals, page charges, cycle debits and memory
capacities describe different measurements. Keep each artifact's original
workload, topology, boundaries and qualification limits.

For the removed executable source, use repository history at `13a4feb9` or the
source snapshots named by each result's manifest. Do not relabel historical
receipts as qualification of current source.
