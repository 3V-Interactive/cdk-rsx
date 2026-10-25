# RRT/HRRT heavy16 page-profile qualification

The canonical report is [page-profile-2026-10-19.md](../../rrt/page-profile-2026-10-19.md). This packet contains existing raw evidence only; no executable Wasm/native artifacts and no per-page address output.

`on/` holds the two final diagnostic pairs, complete compressed raw reports, independent audits and source/build/manifest pins. `final-off/` qualifies the corrected disabled implementation. `default-off/` preserves the superseded closure-based candidate. `failures/` retains preflight failures, and `provenance/baselines.json` pins unchanged selected controls without duplicating them.

Each raw ON report contains primary, maintenance-tail and combined aggregates plus physical-entry counters. `snapshot-index.json.gz` maps all 192 query snapshots to content-deduplicated `snapshots/*.bin.gz`. Decompress a snapshot to raw little-endian u64 words; the schema is [PAGE_PROFILE.md](../../../../ver1/crates/cdk-rsx-wasm/PAGE_PROFILE.md). These files contain fixed aggregate counters, not executable code or page addresses. All 14 columns and exclusive/ancestor ownership rows can be decoded independently. The seven parser tests and actual calibration cross-check are pinned in provenance.

`producer-index.json` records original paths/hashes and exported file hashes. `SHA256SUMS` covers every packet payload except itself. Original absolute paths identify producers and are not required to read the committed exports. Source commits and unchanged controls remain explicit. All final runtime builds use source da571347; no subsequent cleanup is relabeled as the measured artifact.

RRT's 8.64× and HRRT's 4.35× instruction expansion is profiling distortion. Counts describe the source-marker-enabled input program in its instrumented execution. Models are not exact fee telemetry or production percentages; Store API scopes may enclose application callbacks. No throughput, allocator-avoidability or pure-Store-cost claim follows from a first-owner label.
