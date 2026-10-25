# Topic visibility and application candidate — Large fixture

**Selected application optimization.** Candidate `d87db1e0` / Wasm `34f8b3442b290d8dc217484f470f45efaac9ec85872a2421064755aadc5451f3` combines the prior three app fixes, c9 write scratch and cached Topic starter visibility. SDK/graph-package sources are unchanged; dense NativeGraph, Lazy, H1 and H3 are excluded. The narrower comparison covers **c9 plus cache together**, rather than a cache-only artifact.

Both direct **exact** comparisons pass **107 primary rows, 1,667 logical samples, 2,147 physical calls and 21 lifecycle records per arm**. All fresh runs pass 134 rows. Original baseline `f0c3ba4f…` → candidate: **19 cheaper, 73 tied, 15 costlier**. Prior app `898efeae…` → candidate: **12 cheaper, 90 tied, 5 costlier**. Raw/business replies, all counters, ordering/cursors, physical functions/call denominators, PIN/settings, public Wire and canonical build class match. No work-counter exception or sum of unrelated row means is used.

This is the actual initial **300,000-user, 64-category, 100,000-topic, 1,000,000-post, 3,000,000-like** fixture, plus graph/community fixtures. Ordinary rows warm once and use 16 samples; explicit first transitions and multi-call scenarios retain their actual denominators. PocketIC pin: `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The [full 107-row three-arm CSV](comparison.csv) retains exact totals/means, fees, deltas and ties. [Input hashes and qualification scope](inputs.json) bind both direct comparisons and immutable artifacts. Raw replies, traces and SDK archives remain local. All instructions are complete per-sample costs including fees; ordinary stable fees are unavailable separately, not zero. Displayed means are rounded; calculations use exact integer totals.

| Query/scenario | Baseline instructions / sample | Candidate / sample | Δ vs baseline | Δ vs prior app |
| --- | ---: | ---: | ---: | ---: |
| tagged-topics-50 | 3,588,050 | 1,916,915 | -46.5750% | -47.7492% |
| tagged-topics-and-50 | 8,433,066 | 3,122,641 | -62.9715% | -53.4865% |
| related-topics-10 | 2,439,951 | 1,303,940 | -46.5588% | -46.5588% |
| knowledge-assign-browse-related | 13,381,208 | 6,732,034 | -49.6904% | -42.3076% |

These are measured whole-call changes. They do not establish which source path or individual app change caused the delta; root owns separate attribution profiles.

Every primary regression against either control is listed below. A sample may contain several physical calls, and tiny nonzero deltas remain regressions.

| Operation/scenario | Samples / calls | Candidate instructions / sample | Δ vs baseline | Δ vs prior app |
| --- | ---: | ---: | ---: | ---: |
| topic-page | 16 / 16 | 2,357,474 | +80,000 | 0 |
| reply | 16 / 16 | 7,262,240 | +5 | +5 |
| discussion-interaction | 16 / 64 | 14,618,044 | +80,005 | +5 |
| content-audit | 16 / 16 | 168,635,093 | +70,000 | 0 |
| duplicate-preview-reply-moderation | 16 / 64 | 13,898,627 | +11 | +11 |
| people-suggestions-20 | 16 / 16 | 2,412,121 | +70,234 | 0 |
| reply-to-parent | 16 / 16 | 8,359,147 | +262 | -1,963 |
| private-message-exact-retry | 16 / 16 | 2,604,285 | +80,000 | 0 |
| private-thread-20-max-bodies | 16 / 16 | 7,398,171 | +80,000 | 0 |
| private-inbox-reading-session | 16 / 64 | 7,700,165 | +80,000 | 0 |
| stable-post-body-read-4096 | 16 / 16 | 1,926,051 | +80,000 | 0 |
| create-topic-stable-body-1024 | 16 / 16 | 7,252,796 | +7 | +7 |
| notification-discussion-message-session | 16 / 128 | 24,567,345 | +80,262 | -1,963 |
| category-directory-50 | 16 / 16 | 1,255,120 | +40,000 | 0 |
| transition-first-post-after-idle-expiry | 1 / 1 | 8,507,248 | +5 | +5 |

The larger unchanged prior-app regressions remain visible: topic page, private exact retry/thread/inbox, stable post-body read and the mixed notification scenario each retain an **80,000** additional measured heap-fee component versus baseline; content audit adds **70,000** and category directory **40,000**. `people-suggestions-20` rises 70,234 whole instructions while heap fees rise 80,000. These ledger relationships are arithmetic evidence, not source attribution. Against prior app, the only five costlier rows are reply **+5**, discussion interaction **+5**, duplicate-preview interaction **+11**, topic creation **+7** and the idle-expiry first post **+5**. Reply-to improves 1,963 versus prior while remaining 262 above baseline. Full CSV data preserve all 19 cheaper rows and 73 ties versus baseline.

Population remains separate: base population (8,801 calls) **adds 53,200,000** instructions versus baseline and **5,200,000** versus prior app. Graph population (5,398 calls) saves **843,348,602** versus baseline and **582,488,602** versus prior; community population (938 calls) ties. Complete totals are in the input summary.

Allocated heap/stable capacities tie across the three artifacts at the recorded checkpoints. Before lifecycle, candidate heap is **1,207,369,728 bytes** and stable memory **1,693,777,920 bytes**; total IC accounting is 2,901,769,041 bytes. Total accounting differs by binary size (**+372 bytes** versus baseline, **−168** versus prior). These are allocated/accounting values, not live payload bytes or host RSS; the default 3 GiB limit applies to Wasm heap alone.

All 21 lifecycle records pass: actual same-artifact KEEP, rollback, exact bounded owner/text/private snapshots and fresh work after recovery. **Full Large stable-byte export was explicitly NOT_RUN.** The same 34f8 artifact separately passed full Small stable-byte checks; that does not become a full-export Large result. The existing native gate passed 136 tests, including partial-seed/no-starter and mixed starter/reply visibility oracle checks. The private bool fits the asserted 80-byte Topic stride and adds no public Wire field.

Compatible cross-artifact KEEP was **not attempted**. Private interpretation and pinned owner-source inputs change even with equal stride, and admission was not weakened. Policy receipts remain source evidence/unchanged-input transfer, not a new SDK metadata probe or current-live checker PASS. No server calls, builds, native tests, SDK edits or tracked documentation changes were made by this reviewer; only the existing static exact comparators and ignored report files were used.
