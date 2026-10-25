# Host v2 adjustment — 2026-10-21

The v1 failed packet remains untouched at `results/ic-v1`. It contains 146 completed timed rows and 13 accepted profiles. The failed `profile-frozen-sorted-scan-4096` capture has a reconciled complete instruction ledger (1,204,055 total, 880,000 heap-page instructions, zero stable-page instructions) and complete page details, but `stack_details_truncated=true`. This is a diagnostic observation-cap failure, not evidence of an engine behavior failure; no claim of a complete v1 lifecycle run is made.

V2 keeps every completeness assertion. All 17 diagnostic profiles are now bounded to at most 32 items: scan diagnostics use 32 records, HLL P16 batch diagnostics use 32 duplicate observations, and Bloom diagnostics use 32 probes. Ordinary timed scan counts 32/1024/4096, HLL counts 1/1000 and Bloom counts 1/100 remain unchanged.

FrozenHashSet is measured as kind 10 with exact membership checksum 1, even keys and odd misses. Grouping is unsupported. Layout adds its block count at index 12, keeping existing total-arena index 11. The matrix contains 150 modeled rows plus three HLL estimate, five mutation and one no-op row: 159 timed rows total, each 32 fresh calls. There are 17 separate bounded profile/companion pairs.

`node --check` and `git diff --check` passed. Host oracle self-test passed and is preserved as `host-self-test-v2.json`. Only `bench/minima/run.mjs` and its README were changed; root owns all compiled-source changes and the fresh paired canonical rebuild. No server or build was started by this task.

Both host files were frozen before the parent v2 canonical capture.

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `bench/minima/run.mjs` | 43259 | `5533862f819084b3e5ed2272be7538012eb6e72db10289e3fee570223db2a1b4` |
| `bench/minima/README.md` | 4366 | `ff2c3f22ee72cda9b90de606d92e3d07b178a0ed2698a5d36970c3fbf52ca160` |
