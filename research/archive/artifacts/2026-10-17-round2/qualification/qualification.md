# Round 2 optimization qualification

Executed successfully against the selected four-change composition: checked-read
helper and scalar inlining, compact immutable admission entries, and RTree private
descendant access. Store format 9 and its allocation geometry are unchanged.
Rejected cache expansion, implicit Sequence windows and allocator stripes are
absent. New collections are a separate, later qualification.

The [composition](../combined/composition.json), [source freeze](source.json) and
[execution provenance](execution-provenance.json) identify the exact inputs.
All 305 archived/live qualification inputs matched. Both Wasm build guards matched
294 compiler/tool inputs; all 51 artifact/metadata hashes matched the archives and
actual runner reports, including 13 installed Wasms. PocketIC was version 16.0.0.

## Executed checks

| Configuration | Passing executions | Ignored |
| --- | ---: | ---: |
| Workspace, all features | 632 | 3 |
| Shop V1 | 4 | 0 |
| Store without derive defaults | 138 | 0 |
| Collections without derive defaults | 208 | 0 |
| Total across overlapping configurations | 982 | 3 |

These are overlapping executions, not 982 distinct tests. The three ignored
documentation cases are unchanged. [Native counts and log hashes](native-summary.json)
are recorded separately from [static contracts](static-contracts.log),
[wasm64 contracts](wasm-contracts.log), formatting and source-policy checks.

Both actual IC runners exited zero and their owned servers and temporary
directories were cleaned: [execution receipt](execution.json),
[application results](apps-report.json), [memory/upgrade results](ic-report.json).
The checks exercised:

- Installation, typed Candid calls and changed-binary V1-to-V2 upgrades in the
  four application canisters; SDK async/callback cleanup and upgrade quiescence.
- SDK-owned retained/stable growth across messages, two discarded temporary
  growth queries, traps with a live frame and with Store checked out, exact stable
  image/page-count rollback, retries, and growth after rejected/successful upgrades.
- Mixed-placement rooted graphs, typed fields and external-value growth,
  ownership/reclamation, resumable and atomic conversions, and rollback after
  an ignored mutation failure.
- Actor conversion under actual IC deterministic time slicing: 4,103,734,841
  measured install instructions across three observed rounds. Queued updates
  waited for conversion; a query during a paused upgrade saw the old snapshot.
  Late failure restored the old binary and exact 1,327,616 retained bytes plus
  1,376,256 stable bytes.
- A 1,024-child graph with 8,192 pending retirements. Explicit Store reopening
  sampled 241,463–241,568 instructions. The same nested lookup cost 1,038,418
  instructions with and without that backlog at matching descriptor geometry.
- Retained wasm64 and sparse stable64 markers above 4 GiB, changed-binary KEEP,
  zeroed fresh pages and trap rollback. These sparse probes do not establish
  populated-collection throughput or the maximum supported memory size.

The scale counters cover their documented endpoint intervals, not full replicated
execution or latency. The DTS result applies to installation/upgrade; ordinary
updates do not acquire deterministic time slicing from Store.

## Separate performance evidence

The [full operation report](../../../../bench-2026-10-17-014045.md) measures the
unchanged nine-family catalog: 6,012 samples across 2,004 cases, three trials each.
The [matched comparison](../combined/comparison/api-comparison.json) is against
the accepted 005041 control, and [Map points](../combined/points-comparison.json)
add 312 candidate samples with restored populations. These are separate from
correctness qualification; all residuals and measurement boundaries belong in
the [concise comparison](../../../../bench-2026-10-17-014045-comparison.md).
