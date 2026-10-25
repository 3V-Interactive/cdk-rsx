# Main inline codec versus selected combined-v3

Full offline audit passes for `main-inline-v1`, Wasm SHA-256
`c0846bad7d8a8d62ffb78b6e63a4ac2a60758dbd9712e377b296cc1680f7d66b`.
All 1,024 varied and 32 first replies pass the independent models and exactly
match combined-v3 excluding only their body instruction counter. All 69 raw
traces contain 1,092 complete committed updates. Source archives, manifest and
output hashes, installed module hash, saved statistics, four complete profile
ledgers and owned server cleanup pass. Comparisons use the same frozen driver,
populated state and exact inputs; no historical full-paper total is used.

| Matched matrix, 1,024 calls | Complete instructions | Heap fees | Remaining metered work |
| --- | ---: | ---: | ---: |
| combined-v3 | 1,564,859,596 | 737,440,000 | 827,419,596 |
| main-inline-v1 | 1,562,392,780 | 737,440,000 | 824,952,780 |

Every one of the 32 workload means improves by exactly 2,409 instructions per
call, for a total reduction of 2,466,816 (**0.15764%**). Heap fees are unchanged
for every primary workload. The independently captured first call and first
varied call remain identical at the same input. The four bounded profiles keep
the same stable-read rules and stable API charges. Each profile's complete
ledger changes by -2,430 static, +521 dynamic and -500 API instructions, with
zero heap, stable-page or unexplained change.

The separate no-op regresses from 322,447 to 401,660 complete instructions.
Its heap charge rises from 320,000 to 400,000 while remaining metered work falls
by 787. This is an observed page-placement loss and is not subtracted from any
workload. Wasm heap/stable capacities stay 16,842,752 / 1,835,008 bytes; installed
binary metric falls 1,056 bytes, from 605,598 to 604,542.

Archived source differences from combined-v3 are the seven SDK/codec/macro/test
files expected for the inline path plus the engine README. Engine storage and
workspace bytes, collection algorithms and benchmark lab bytes remain exact.
The source archive is authoritative: the manifest commit label alone does not
describe an uncommitted selected build.

The local endpoint buffers earn a measured primary-workload gain and have a
passing source proof (`inline-codec-review.md`). Keep the no-op regression
visible in qualification. No cached scratch variant is selected here: it must
earn its complete cost with the inline codec present. The remainder above
includes stable API/copy/page and ordinary Wasm/API work, and is not pure CPU.

Evidence: `trial-main-inline-v1-audit.json`,
`trial-main-inline-v1-vs-combined-v3.json`, `trial-audit-summary.json` and
`trial-audit.log`.
