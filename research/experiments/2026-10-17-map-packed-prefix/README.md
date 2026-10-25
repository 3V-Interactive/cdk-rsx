# Packed branches with bounded prefix clearing

This isolated candidate combines the measured packed-branch and prefix-clear
changes against `acbb2d7b46bbf7d06575b63801cc26e57fffd836`. It contains no pool
changes. The existing Map schema, node tags, ordinary allocation policy and
Store interface remain unchanged.

The two frozen patches applied sequentially without conflicts:

- [Packed branches](../2026-10-17-map-rebalance/README.md), SHA-256
  `b42e6119defe0d9af6eefaf91f5741027a64ef2037c39f441a469c5c0f93574c`.
- [Prefix clear](../2026-10-17-prefix-clear/README.md), SHA-256
  `d92642928298a5b55745dc9b169101eeb813a1f8552f1e7e74f8239d948d1aae`.

All focused tests from both inputs remain. The eight affected files and exact
input/output hashes are recorded in `manifest.json`; `candidate.patch` is the
complete repository-relative patch. Its SHA-256 is
`b78948f97631e124b6c06192e129c3be493a3af5c8cd67d9f6c1d383b62f4276`.

The earlier three-way composition in `../2026-10-17-map-combined/` remains
historical experiment evidence and is not selected: the standalone pool screen
showed significant workload regressions. Do not substitute that patch for this
candidate.

This composition was checked against the isolated baseline. Independent source
review reconstructed all eight files from the baseline, matched both input
patches and the manifest, and confirmed that no pool or Store changes remain.
Combined execution qualification is pending. Production is untouched by this
preparation; the measurement owner controls integration and all builds.
