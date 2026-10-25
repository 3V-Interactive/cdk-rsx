# Native and static qualification

All required phases of `ver1/tools/check.sh` passed across the recorded runs,
using the pinned `nightly-2026-10-15` compiler and four Cargo jobs. This directory
contains native/static evidence only; actual canister and performance evidence
is recorded separately.

| Phase | Result |
| --- | ---: |
| Workspace, all features | 799 passed; 3 ignored |
| Store, no default features | 168 passed |
| Collections, no default features | 314 passed |
| Shop V1 | 4 passed |
| Codec contract probes | 94 rejected during compilation; 7 valid probes passed |
| Standalone builder unit tests | 23 passed |
| Wasm authoring contracts | 3 rejected during compilation; 1 valid probe passed |
| Formatting, SDK dependency/platform policy, diff whitespace | Passed |

The Rust total is **1,285 successful test executions**, including feature variants
and doctests. Three existing documentation examples are intentionally ignored.
The successful Shop V1 and Collections no-default phases are in
`cargo-collection.log.gz`; all remaining final phases are in `final.log.gz`.
`summary.json` and the exit records give the exact commands and counts.
`log-archives.json` records checksums of the compressed logs retained in Git;
uncompressed working logs remain local.

Initial attempts exposed obsolete test expectations after the intentional
structural identity change. Repairs preserve compact-identity collision rejection
with a test-only forwarding wrapper, independently recalculate the frozen wire
header, inspect the actual descriptor graph in derive tests, and gate a new
derive-specific integration test when the derive feature is absent. The synthetic
inline recursion probe uses the compiler's observed E0275 diagnostic. The depth
probe raises only its fixture's Rust recursion limit so it can reach the explicit
256-edge guard; the 16,384-visit guard is also verified. Both limits fail during
compilation. Earlier logs remain available rather than being replaced by a claim
that the first attempt passed.

The final 343-input inventory was unchanged through the final checks. Builder
changes made before its unit phase are separately fingerprinted. Shared native
test files omitted from the first inventory were recorded from their verified
clean HEAD contents before editing. `source-adjustments.json` records all deltas.
`post-apps-test-adjustments.patch` compares against the actual apps qualification
archive and confirms the derive's production prefix is byte-identical; the
separate wire fixture patch and independent SHA receipt cover its shared test
file. These qualification repairs introduce no runtime behavior changes.
