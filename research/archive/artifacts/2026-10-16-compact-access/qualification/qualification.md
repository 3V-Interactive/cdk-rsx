# Initial compact-access candidate qualification

This **experimental candidate passed correctness qualification** on 16 October
2026. It is not the final optimized layout: matched ordinary Map measurements
found an additional approximately 158,000 instructions outside the operation
interval, motivating a subsequent authority-band placement correction. Keep its
performance and source evidence separate from later candidates.

| Check | Result |
| --- | --- |
| Workspace, all features | 605 passed; three ignored documentation examples |
| Shop V1 | Four passed |
| Store without derive | 132 passed |
| Collections without derive | 189 passed |
| Native static contracts | 86 invalid programs rejected; five valid controls built |
| Wasm64 static contracts | Three invalid programs rejected; one valid control built |
| Formatting and dependency/source policy | Passed |
| App and async qualification | Ten newly built Wasms installed, called and upgraded |
| Low-level IC qualification | Three newly built Wasms passed upgrades, rollback, DTS, mixed graphs, sparse addresses and bounded cleanup |

The **930 native executions overlap** across feature configurations. Counts are
derived from [native-summary.json](native-summary.json). The source archive and
all **294 frozen inputs**, build guards, **51 artifact/metadata hashes**, exact
executed runners and PocketIC binary were checked after execution; see
[execution-provenance.json](execution-provenance.json). The 13-Wasm result is
supported by [apps-report.json](apps-report.json), [ic-report.json](ic-report.json)
and [execution.json](execution.json), not by a source-only check.

The new native regressions cover the authority-band boundary at arenas 63/64 in
both placements, reopening, reuse and rejection of metadata addresses. Map tests
exercise fixed-value slots with different key/value widths, insertion, removal,
splits, merges, iteration, reopening and the generic variable/reference-bearing
paths. Existing stale/forged allocation, pool, reference ownership, module,
upgrade and independent collection tests remain active.

Actual IC execution retains root-bound app access, schema conversion and omitted
descendant cleanup, shared references, mixed stable/retained rollback, pooled
sequences, async transport recovery and sparse addresses above 4 GiB. These are
tested scenarios rather than a proof for arbitrary handwritten collection code
or a claim that every operation is faster.

An initial host-launcher mistake supplied an absolute IC report path, which the
host runner rejects after its behavior checks. Its failed status and logs remain
in [execution-initial.json](execution-initial.json) and
[ic-initial.log](ic-initial.log). The launcher now uses a permitted path inside
`ver1/` and copies the completed report into this evidence directory. A fresh run
completed both harnesses and publication; no production change was required.
Both attempts verified and stopped their own servers and removed their temporary
state directories.

The archived commands used pinned `nightly-2026-10-15`, edition 2024, wasm64,
SIMD128, the Rust Wasm transformer, PocketIC 16.0.0 and the existing `ver1/target`
directory. [qualify.sh](qualify.sh) records the build/check sequence. Performance
qualification has its own frozen sources and ordinary benchmark artifacts.
