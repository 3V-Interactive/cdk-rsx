# Selected forum comparison

Completed 2026-10-24. Both fresh fixtures contain 300,000 users, 100,000 topics,
1,000,000 posts, 3,000,000 likes, the same graph relationships and 120,000 DMs.
Baseline `d2ce4f22…` and selected `f0c3ba4f…` use the same canonical build class,
public Wire interface and PINd34. Selected Rust sources match Main's merged
scoped-text, streamed-tag and SetSketch changes.

All **107 primary scenarios / 1,667 samples / 2,147 physical calls / 21 lifecycle
checks** pass per arm: **7 cheaper, 98 exact instruction ties, 2 costlier**.
The table shows every changed scenario; unrelated means are not added together.

| Scenario | Before instructions/sample | After | Change |
| --- | ---: | ---: | ---: |
| Topic page | 2,281,578 | 2,277,474 | −0.18% |
| Four-call discussion interaction | 14,542,143 | 14,538,039 | −0.03% |
| Related categories | 15,121,793 | 15,052,055 | −0.46% |
| Reading/engagement session | 19,450,734 | 19,388,972 | −0.32% |
| One-tag browse | 4,177,705 | 3,588,050 | **−14.11%** |
| Two-tag browse | 8,414,231 | 8,433,066 | +0.22% |
| Three-call knowledge session | 13,362,378 | 13,381,208 | +0.14% |
| Read 20 × 4,096-byte DMs | 7,329,305 | 7,318,171 | −0.15% |
| Four-call private reading session | 7,622,669 | 7,620,165 | −0.03% |

One-tag pages stop after 50 logical candidates instead of preparing 512; included
heap fees fall from 2.79M to 2.63M per call. Two-tag pages find only 21–22 matches
within 512 candidates, so they retain every membership check and pay a small
streaming overhead. We accept that explicit tradeoff. Business items, order and
cursors match; only the four declared tag-work fields may differ.

The [full current table](primary.csv), [all deltas](primary-deltas.csv),
[physical function counts](exact-function-calls.csv) and
[qualification](qualification-summary.json) retain exact totals and denominators.
The [acceptance audit](final-large-acceptance-audit.json) and
[Large-only host receipt](host-adapter-qualification-large.json) bind the exact
run, sources, calls and intentionally omitted post-primary profiles. Earlier
Small receipts remain unchanged.

Population costs tie exactly: 15,137 calls and 632,790,801,447 instructions per
arm. Heap/stable high-water marks also tie: after recovery, 1,207,369,728 heap
bytes and 1,693,777,920 stable bytes. The heap limit is 3 GiB, leaving
2,013,855,744 heap bytes of headroom; it does not cap combined storage. These are
allocated/accounting sizes, not live payloads. See [capacity](capacity.csv).

[Actual recovery](lifecycle.csv) includes traps, bounded owner/private/text
observations, KEEP and fresh work. Full Large stable-byte export is **not run**;
Small separately verifies the entire stable image. Final source profiles are
also **not run**, while complete instruction/heap-fee/access ledgers remain.
Seventy query-containing rows retain unavailable dirty counts, rather than zero.
Instructions already include fees; separate ordinary-trace fees cover heap only.

[Cleanup](final-runtime-cleanup.json) confirms the owned server, host, port and
temporary state are closed. Warm build caches and the user's viewer remain
untouched. Raw SDK snapshots, Wasm and large traces stay local.
