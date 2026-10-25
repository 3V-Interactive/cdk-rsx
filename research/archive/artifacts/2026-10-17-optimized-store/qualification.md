# Combined Store qualification — selected 005041

The selected implementation combines allocator handoff, cached SDK Store, Actor admission proof, packed branches/prefix clear, derived sequence endpoints and stable-only fused reads. Its exact source and artifacts passed native and PocketIC qualification. The later no-Actor screen did not replace it: the [restoration receipt](../2026-10-17-performance-candidates/no-actor/restoration.json) verifies all 304 qualification inputs, 336 benchmark inputs and 18 benchmark Wasms against the preserved qualified build. See the [composition](composition.json) for the exact patches; pooled leaves and the original all-backing fused-read variant are excluded.

Qualification applies to this frozen composition, not arbitrary later edits. Performance remains a tradeoff: the [full matrix](../../../bench-2026-10-17-005041.md) has 1,948 improved / 56 regressed body rows and 1,683 improved / 321 regressed inner rows against accepted `234007`, including 265 inner-only regressions. All 972 population-memory comparisons are unchanged. Read workloads in that matrix execute inside update methods; these counts do not measure actual query costs or whole IC calls.

## Native and build checks

| Configuration | Passing executions | Ignored |
|---|---:|---:|
| Native workspace, all features | 627 | 3 |
| Shop V1 | 4 | 0 |
| Store without derive | 137 | 0 |
| Collections without derive | 204 | 0 |
| Total across overlapping configurations | 972 | 3 |
| Separate targeted tree-access run | 7 | 0 |

These are passing executions across overlapping configurations, not 979 distinct tests. The [native summary](qualification/native-summary.json), [targeted log](qualification/native-tree-access.log), [source policy](qualification/source-policy.log), [native static contracts](qualification/static-contracts.log) and [wasm64 contracts](qualification/wasm-contracts.log) preserve the results. The corrected bounded-prefetch test and its unchanged production artifacts are documented in the [test-only refreeze proof](test-only-refreeze.json); the earlier interrupted benchmark is not merged into the completed run.

## Actual IC qualification

PocketIC **16.0.0** executed 13 distinct app/qualification Wasms with wasm64. The [application report](qualification/apps-report.json) covers Quickstart, Shop, Workflow and World installation and keep-memory upgrades, plus the separate SDK async probe. Those four apps completed 79 successful query calls, 74 successful update calls and 53 expected rejections; async-probe assertions are additional.

| Area | Verified behavior | Receipt |
|---|---|---|
| Rooted application memory | Same-schema upgrades and Shop root/child V1→V2 conversion preserve values and placements; conversion and cleanup finish before installation returns. | [Apps](qualification/apps-report.json) |
| Cached SDK Store | Both arenas grow by 1,280,000 bytes per successful growth step; all rooted payload bytes are verified. Checked-out Store and live-frame traps preserve stable bytes and physical page counts; two discarded query-growth runs and successful retry are checked. | [SDK growth](qualification/apps-report.json) |
| Async lifecycle | Store access between awaits, held-lease rejection, callback rollback, stop/drain and upgrade restoration, timer restoration and post-upgrade calls pass. | [SDK probe](qualification/apps-report.json) |
| Shared memory and rollback | Cross-placement handles, one reclamation queue, changed-binary keep upgrade, immediate mutation-error traps and whole-call rollback across both memory backings pass. | [Hybrid qualification](qualification/ic-report.json) |
| Typed fields and sequences | Narrow field writes preserve dynamic tails and sentinels; child replacement/moves and sequence churn survive upgrade. A late trap restores both complete backing images. | [Typed-field qualification](qualification/ic-report.json) |
| Atomic actor installation | The install fixture uses 4,103,764,415 instructions across three observed rounds. Queued updates wait for V2; queries during the paused install see the old snapshot; a late failure restores both memory backings and the old binary. | [Actor install](qualification/ic-report.json) |
| Nested conversion | 32 mixed-placement child modules, 161 copied items and a shared child alias survive resumed conversion; 128 old handles reject and 32 omitted Blob descendants are reclaimed. | [Dynamic upgrade](qualification/ic-report.json) |
| Scale and addressing | 1,024 nested modules and up to 8,192 pending retirements preserve bounded lookup/reclaim behavior. Separate sparse retained and stable probes cross 4 GiB, survive upgrades and roll back traps. | [Scale/high-address qualification](qualification/ic-report.json) |

The >4 GiB tests establish sparse-address access, not a fully populated 6 GiB Store. The install fixture establishes deterministic time slicing during installation, not during ordinary update methods. The small instruction samples embedded in the IC correctness report are separate fixtures; the full operation matrix is the performance evidence.

## Exact execution and scope correction

The [execution receipt](qualification/execution.json) records both workers exiting successfully, reaped drivers, stopped owned servers, zero remaining owned servers and removal of their temporary directories. Frozen runner/server hashes, 51 artifacts including 13 Wasms, source archives and report hashes are recorded in [execution provenance](qualification/execution-provenance.json). The qualification source manifest is `3c2958079c5c31af2cd9348313a856bdf7eea2349098817c994bab708f8ae4ad`; the PocketIC binary is `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.

After exact restoration, the original provenance helper and receipt were preserved as [the original script](provenance-before-scope-correction.py) and [the original receipt](provenance-before-scope-correction.json). Only the helper's outdated scope description was corrected; its strict source/archive, before/after build, actual Wasm, harness, runner and server checks were rerun successfully. No runtime source, measured result or log was changed. The refreshed receipt also records the already-completed 70-byte `provenance-check.log`; the original receipt had captured that redirected log before its final output was written.

| Item | Before SHA-256 | After SHA-256 |
|---|---|---|
| Provenance helper | `68b440d35ac98fb585979eca294d6419f9ff62d44def9ae688a5c33527a15502` | `85e5f71d07986a8a11e440e943d1ef6616d7e84a4116141417c86ea21c8891b4` |
| Execution provenance | `ebac61277619de243416bc6f2bc1692e5584d998a895b50e788500c141a2bde9` | `914d9882362f8514a8f295601160f785444721b6c7cbd1514d1dd0c1e1219f69` |

The original receipt hash remains the identity recorded by restoration. Its successor changes only the scope string and the provenance-helper/completed-log evidence entries; measured source, artifact, executable and result identities are unchanged.
