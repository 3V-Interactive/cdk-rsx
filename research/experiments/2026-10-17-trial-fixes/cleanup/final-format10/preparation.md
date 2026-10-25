This file records preparation before the qualification GO. Actual execution and
the explicit native-wrapper retry are recorded in [report.md](report.md).

The canonical/async/standalone/recursive harnesses and application fixtures do not
hardcode `ICRMEM09` or Store format 9. They construct fresh stores and compare
physical snapshots relationally; the numeric 9 values found are application
data or 9-byte codec fixtures. No harness or fixture change is needed for format 10.

After the root integrator's final freeze and explicit GO, pin its source inventory
as `qualified-source-frozen.json`. Run `run-native.py` for the unchanged combined
`tools/check.sh` and the independent recursive-folder all-features native tests.
It records the complete log, execution receipt and Rust counts, using the pinned
toolchain, explicit host target, at most three jobs and the common build lock.
The combined checker covers workspace tests, selected no-default-feature tests,
codec compile failures, authoring/feature checks, builder tests and static/Wasm
contracts. No earlier focused native subsets need to be repeated separately.

Run `qualify.sh` only after the native/static result and the integrator's build
priority GO. It captures ten canonical and four standalone/recursive V1/V2 Wasms
through the existing builders under the common lock, archives the canonical
bundles locally, builds the existing native runners, then releases the lock for
the existing PocketIC qualifiers. The parent-lane process wrapper stops and reaps
only each runner's own descendants. Logs, artifacts, reports and process receipts
all route here; the prior passed source `93e8e124…` remains in the parent directory.

Acceptance keeps the existing workload intact: budget-zero status, bounded
maintenance, aliases, moves, recursive detachment, fresh installation, same-format
KEEP/conversion and async whole-message trap rollback. The combined native run
includes the allocator's new singleton transition, authority, group separation,
reopen, initialized-reuse and explicit host-rollback tests on both placements.
The performance peer owns the targeted cold-page control and fresh full matrix.
The IC peer remains read-only; its earlier 21 probe checks remain first-source
evidence and will not be recounted as format-10 execution. The final report will
pin the final source ID and all fourteen fresh Wasm hashes, distinguish native
proof coverage from actual IC integration, and verify both reaping receipts.
