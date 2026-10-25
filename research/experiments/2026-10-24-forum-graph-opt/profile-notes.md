# Small-fixture source attribution

This is a bounded diagnostic, **not the 300,000-user comparison or an optimization gain**. Five read endpoints ran twice after warmup on the previously populated Small fixture. Identical ordinary and profiled requests returned equal results and equal complete instruction counts. Population happened in earlier calls.

PocketIC: `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`; installed baseline: `f0c3ba4f03c65065179cb4e5323d78d16e899c9380ee9680eb67fcd5030d5824`. The [machine-readable summary](small-profile-summary.json) retains all ten ledgers, completeness flags, first-fault source sites and input hashes. Full raw dictionaries, exact DWARF/source archives and capture scripts remain in the recorded local experiment paths.

| Query | Mean complete instructions | Heap access fees | Stable access fees |
| --- | ---: | ---: | ---: |
| following-feed-50 | 957,184 | 800,000 | 0 |
| people-suggestions-20 | 955,734 | 680,000 | 0 |
| tagged-topics-and-50 | 1,010,945 | 800,000 | 120,000 |
| conversation-context-8-64-256 | 933,634 | 480,000 | 240,000 |
| public-profile | 1,036,876 | 960,000 | 0 |

These query executions use access-only dirty tracking; their fees do not establish update write costs. Stable coverage is not multiplied by a page price: the stable-fee column comes from each reconciled ledger. No body timer, no-op or page-fee subtraction is used.

## What the source shows

- Common opening faults appear in panic/setup control, query entry, application `control.ready`, and the page pool used by transient allocation cleanup. A first-fault site identifies the opening access; it does not prove that the page has no later users. Removing that site therefore does not automatically save its fee.
- Feed faults also reach native adjacency and Board data. The large flat function named `Store::read` includes inlined application work, including feed searches; its total must not be labelled Store overhead.
- Repeated conversation neighbor calls prepare a 2 KiB edge array. Across these ten diagnostic calls the corresponding function has 114,688 dynamic bulk-length instructions: 56 executions of a 2,048-byte `memory.fill`, confirmed in the exact raw Wasm. Its DWARF boundary points near workspace construction, illustrating why a source line alone is insufficient. The application candidate reuses a smaller edge window under one synchronous reader; its measured effect is still pending.
- Physical-stack capture is partial for several calls, even though their ledgers and retained origin dictionaries reconcile. Exact canonical DWARF resolves 117 of the 120 sampled prepaid-block boundary points. That is sampled boundary coverage, not instruction-by-instruction source attribution.

The next comparison must use the actual large fixture, matching business replies, work/call denominators, server settings, build class, and lifecycle checks. See the [round plan](README.md) and [profiling guide](../../../docs/profiling.md).
