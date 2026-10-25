# Large Cache matched profile comparison

**PASS** for focused10 + taxonomy10 saved evidence. Exact guests: baseline `f0c3ba4f…`, Cache `34f8b344…`; PIN `6a9a75ad…`. These are bounded diagnostic samples on the populated 300k fixture, not new primary means. No build/test/server/PIC call, SDK/app edit or new experiment.

All 20 requests and replies match across artifacts and ordinary/profiled captures. The JSON includes group/per-call hashes of decoded receipt values with explicit canonical encoding; original Wire request/reply bytes are unavailable here. All eight gzip/raw trace hashes/lengths, installed module SHA bindings, wrapper/receipt/profile rows and captured harness source hashes verify. All 80 physical executions complete as one-slice queries. Ordinary/profiled whole instructions, included heap fees and heap/stable page sets are identical: observer deltas are zero.

All 40 profiled ledgers reconcile with zero unexplained instructions and zero adjustment. Every native access event is 80,000; memory/kind event counts and sums match charging rules and ledger. Complete, unsaturated read/write ranges reproduce observed byte-frequency totals and exactly prove `stable API instructions = transferred bytes + 20 × operations`. Stable writes and native dirty charges are zero.

All origin dictionaries are complete: 794,652 baseline / 795,021 Cache ranges. Physical stacks remain partial for 7/10 focused and 5/10 taxonomy calls per artifact. Seven partial calls per artifact reach 2,048 unique stacks; five are partial below that count, so the flag alone does not prove a unique-stack-cap cause. Maximum captured depths are 14/13 respectively, with no individual frame truncations. Container/profile/page flags are complete; budget-event arrays are empty. Dictionary completeness does not establish complete physical/Rust/inline attribution.

Across these calls: **39,936,066 → 26,711,526** (-13,224,540, 33.11%). Twelve calls are cheaper, eight tie, none is costlier. Exact decomposition: heap fees -9,600,000 (120 fewer accesses), stable fees -2,160,000 (27 fewer), static -1,360,816, dynamic bulk-length -110,592, stable API +6,868; other ordinary API charges tie.

Per-call deltas are Cache minus baseline. Read columns are baseline→Cache; D/N means actual direct/native read calls, separate from first native page events. Bulk is actual variable-length metering debit; the raw category does not resolve copy versus fill opcodes.

**Focused10:** 24,812,834 → 17,432,668; -7,380,166.

| Call [sample] | Whole Δ | Heap fee Δ | Stable fee Δ | Read ops | D/N reads | Stable API Δ | Bulk Δ |
|---|---:|---:|---:|---|---|---:|---:|
| following-feed-50 [0] | 0 | 0 | 0 | 0→0 | 0/0→0/0 | 0 | 0 |
| following-feed-50 [1] | 0 | 0 | 0 | 0→0 | 0/0→0/0 | 0 | 0 |
| people-suggestions-20 [0] | -11,733 | 0 | 0 | 0→0 | 0/0→0/0 | 0 | 0 |
| people-suggestions-20 [1] | -11,751 | 0 | 0 | 0→0 | 0/0→0/0 | 0 | 0 |
| tagged-topics-and-50 [0] | -5,414,595 | -3,760,000 | -960,000 | 2117→94 | 145/1972→11/83 | -44,284 | +1,024 |
| tagged-topics-and-50 [1] | -1,747,844 | 0 | -1,200,000 | 2116→136 | 146/1970→14/122 | +51,152 | +1,024 |
| conversation-context-8-64-256 [0] | -83,066 | 0 | 0 | 74→74 | 16/58→16/58 | 0 | -44,544 |
| conversation-context-8-64-256 [1] | -111,177 | 0 | 0 | 110→110 | 14/96→14/96 | 0 | -69,120 |
| public-profile [0] | 0 | 0 | 0 | 1→1 | 1/0→1/0 | 0 | 0 |
| public-profile [1] | 0 | 0 | 0 | 5→5 | 5/0→5/0 | 0 | 0 |

**Taxonomy10:** 15,123,232 → 9,278,858; -5,844,374.

| Call [sample] | Whole Δ | Heap fee Δ | Stable fee Δ | Read ops | D/N reads | Stable API Δ | Bulk Δ |
|---|---:|---:|---:|---|---|---:|---:|
| taxonomy-status [0] | 0 | 0 | 0 | 0→0 | 0/0→0/0 | 0 | 0 |
| taxonomy-status [1] | 0 | 0 | 0 | 0→0 | 0/0→0/0 | 0 | 0 |
| tag-list-50 [0] | 0 | 0 | 0 | 0→0 | 0/0→0/0 | 0 | 0 |
| tag-list-50 [1] | 0 | 0 | 0 | 0→0 | 0/0→0/0 | 0 | 0 |
| topic-tags-4 [0] | -160,041 | -160,000 | 0 | 4→4 | 4/0→4/0 | 0 | 0 |
| topic-tags-4 [1] | -160,041 | -160,000 | 0 | 4→4 | 4/0→4/0 | 0 | 0 |
| tagged-topics-50 [0] | -1,921,135 | -1,920,000 | 0 | 8→8 | 4/4→4/4 | 0 | +512 |
| tagged-topics-50 [1] | -1,681,135 | -1,680,000 | 0 | 8→8 | 4/4→4/4 | 0 | +512 |
| related-topics-10 [0] | -1,201,011 | -1,200,000 | 0 | 12→12 | 10/2→10/2 | 0 | 0 |
| related-topics-10 [1] | -721,011 | -720,000 | 0 | 16→16 | 12/4→12/4 | 0 | 0 |

Taxonomy saves **5,840,000 heap-fee instructions across 73 accesses**, with identical stable transfer bytes, direct/native read calls, stable API fees and native stable page charges. Topic-tags loses two heap accesses per sample; tagged pages 24/21; related topics 15/9. This channel review does not infer source-line causes.

Context keeps stable calls/bytes and page fees unchanged. Bulk-length events fall **120→99 / 170→137** and debits **46,428→1,884 / 72,091→2,971**; static falls 38,522/42,057. AND adds two bulk events/1,024 debit units per sample; ordinary tagged pages add one/512.

AND [0] stable API proof: baseline **209,504 + 20×2117 = 251,844**; Cache **205,680 + 20×94 = 207,560**. Native stable accesses 20→8; heap accesses 67→20. Heap read/write byte-frequency totals 429,824/420,948→152,224/271,533.

AND [1] stable API proof: baseline **205,440 + 20×2116 = 247,760**; Cache **296,192 + 20×136 = 298,912**. Native stable accesses 20→5; heap accesses 5→5. Heap read/write byte-frequency totals 387,656/390,446→124,656/344,875.

AND sample1 eliminates almost two thousand API calls while transferring more stable bytes and paying 51,152 more API instructions; 15 fewer native stable access charges still save 1.2M. API-call counts, copy bytes and charged page events therefore remain distinct.

Root separately completed exact-artifact DWARF. Existing `root-attribution/page-and-function-sites.json` map hashes are referenced in the JSON; this review does not repeat symbolization. They describe first-opening accesses, not every later user of a page or exclusive ownership of all savings by one source line. Full per-call ledger/channel values, hashes, mask coverage and stack flags are in `cache-large-profile-comparison.json`.

For the first matched AND query, [exact archived source origins](cache-large-visibility-origin.json)
place 47 baseline heap-opening events at `Board::visible_topic` lines 181/182
(3,760,000 instructions), versus five at the cached predicate on line 180
(400,000). The other page users and computation remain in their own ledgers;
these opening sites do not attribute every saved instruction to those lines.
