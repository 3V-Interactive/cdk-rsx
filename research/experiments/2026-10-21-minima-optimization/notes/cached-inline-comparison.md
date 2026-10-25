# Scratch cache and inline codec interaction

Both `cached-nyxus-inline` and `cached-global-inline` pass the complete offline
audit. Their Wasm SHA-256 hashes are respectively
`ac687ff157b6a30d01565b8846c4c66a649e5c44a36091bc363b196f0c6a045d` and
`fffb74ed2c7950a2620f0a56f7f7df965cd6c8425df88f94baa2c055246e61c6`.
All 1,024 varied and 32 first replies pass independent models and exactly match
the main-inline-v1 control excluding body counters. All 69 traces, 1,092 complete
committed updates, archive/artifact/installed hashes, statistics, four reconciled
profile ledgers and server cleanup pass. No build or canister call was made by
this audit.

| Matched matrix, 1,024 calls | Complete instructions | Heap fees | Remaining metered work |
| --- | ---: | ---: | ---: |
| combined-v3 | 1,564,859,596 | 737,440,000 | 827,419,596 |
| cached-global, old codec | 1,560,444,076 | 737,440,000 | 823,004,076 |
| cached-nyxus, old codec | 1,560,444,076 | 737,440,000 | 823,004,076 |
| main-inline-v1 | 1,562,392,780 | 737,440,000 | 824,952,780 |
| cached-nyxus-inline | 1,557,977,260 | 737,440,000 | 820,537,260 |
| cached-global-inline | 1,557,977,260 | 737,440,000 | 820,537,260 |

The cached Nyxus variant saves exactly the same 4,415,520 instructions before
and after the inline codec change. With the inline codec it improves the fixed
matrix by **0.28261%**, improves every workload mean, and leaves no-op unchanged.
No additional heap charge appears in these populated captures. Every bounded
profile saves 87 static plus 4,096 dynamic instructions, while its API, stable
read and heap ledger entries remain unchanged. The separately captured first
call and first varied call remain identical for the same input.

The installed binary metric is 605,843 bytes for Nyxus and 605,808 for Global,
respectively 1,301 and 1,266 above main-inline-v1. Wasm
heap/stable capacities remain 16,842,752 / 1,835,008 bytes. Archived differences
from main-inline-v1 are confined to the lab/root fixture and engine README;
product engine and SDK source bytes are exact.

Global and Nyxus with inline codec exactly match all 32 workload statistics,
same-input first calls, saved semantic reply hashes, no-op statistics and all
four bounded profile ledgers and stable rules. Their only differing local
project sources are the scratch allocator type and constructor in the lab/root
fixture. Global is the better candidate for qualification: same measured cost,
ordinary allocator, and 35-byte smaller binary. This is a choice among these
scratch variants; the parent owns final qualification and selection.

Populated setup has already created and exercised both scratch slots. These
captures do not measure first allocation or
reconstruction after KEEP. No-op's separate 80,000 heap-instruction regression
from the inline codec remains visible in `main-inline-comparison.md`; no no-op
subtraction is used. The remaining metered work is not pure CPU.

Evidence: `trial-cached-nyxus-inline-audit.json`,
`trial-cached-global-inline-audit.json`, both
`trial-cached-*-inline-vs-main-inline-v1.json` comparisons,
`scratch-inline-selection.json` and `trial-audit-summary.json`.
