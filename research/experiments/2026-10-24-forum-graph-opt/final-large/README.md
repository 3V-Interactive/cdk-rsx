# Selected Main — final Large qualification

Selected Main combines the app fixes and Topic visibility cache with dense degree-adaptive NativeGraph. Exact prepared Wasm **`5b292e689b9cddcf2ba6e0ac06a7178259576f7e2d421a126b54504ff7b486f6`**, canonical source `625308c1`, matches **403 current Main Rust/Cargo inputs** (109 application, 294 SDK). Later Main changes are docs/research only. The optional allocator-inline SDK guest `616f3686…` stays **REJECTED by default** because of broader RRT/Hylix tradeoffs.

The actual initial fixture is **300,000 users, 64 categories, 100,000 topics, 1,000,000 complete posts and 3,000,000 exact likes**, plus graph/community fixtures. Against original baseline `f0c3ba4f…`, selected Main's main whole-call gains are:

| Operation | Baseline instructions / sample | Selected Main / sample | Change |
| --- | ---: | ---: | ---: |
| network-followers-hub-50 | 2,365,952 | 1,327,436 | -43.89% |
| celebrity-follow-removal | 10,916,840 | 1,939,899 | -82.23% |
| celebrity-follow-insertion | 10,921,912 | 1,945,013 | -82.19% |
| tagged-topics-50 | 3,588,050 | 1,836,915 | -48.80% |
| tagged-topics-and-50 | 8,433,066 | 3,122,641 | -62.97% |
| related-topics-10 | 2,439,951 | 1,303,940 | -46.56% |

All three direct **exact** comparisons pass **107 primary rows, 1,667 logical samples, 2,147 physical calls and 21 lifecycle records per arm**; both final hosts finish all 134 rows and exit 0. Baseline→Main: **37 cheaper, 42 tied, 28 costlier**. Cache/app `34f8b344…`→Main: **27 cheaper, 55 tied, 25 costlier**. Main→rejected SDK: **87 cheaper, 19 tied, one costlier**. Raw/business replies, all counters, ordering/cursors, public Wire, exact physical function/call denominators, replica/PIN settings and canonical build class match; no counter-policy exception is used.

The [complete 107-row three-arm CSV](comparison.csv) covers baseline/Main/rejected SDK; the [complete cache→Main CSV](cache-to-selected.csv) preserves the incremental NativeGraph comparison. [Structured inputs and hashes](inputs.json), including the [403-file source match](main-source-match.json), bind all exact artifacts and original reports. These are complete per-sample endpoint costs including fees, not body-only timers. Ordinary rows warm once and use 16 samples; first transitions and multi-call scenarios preserve their actual denominators. Heap fees are already included; ordinary stable fees are unavailable separately, not zero. No unrelated means are summed into throughput, and no host-CPU throughput or source-attribution claim is made.

Every selected-Main regression versus baseline is retained below. Displayed means are rounded; deltas use exact totals.

| Operation/scenario | Samples / calls | Selected Main instructions / sample | Δ vs baseline |
| --- | ---: | ---: | ---: |
| transition-first-follow-growth | 1 / 1 | 73,375,470 | +17,910,330 |
| watched-dashboard | 16 / 16 | 1,977,466 | +60,000 |
| reply | 16 / 16 | 7,362,273 | +100,037.375 |
| reader-advance | 16 / 16 | 1,988,161 | +80,000 |
| discussion-interaction | 16 / 64 | 14,618,044 | +80,005 |
| content-audit | 16 / 16 | 168,635,180 | +70,087 |
| duplicate-preflight-existing | 16 / 16 | 2,264,719 | +80,000 |
| moderator-duplicate-advisory | 16 / 16 | 2,362,136 | +80,000 |
| duplicate-preview-reply-moderation | 16 / 64 | 14,228,625 | +330,009 |
| transition-first-view-new-day | 1 / 1 | 3,178,685 | +346 |
| report-submission | 16 / 16 | 1,881,622 | +25,012.5625 |
| moderator-pending-page-50 | 16 / 16 | 1,705,499 | +40,000 |
| moderator-resolution | 16 / 16 | 1,760,467 | +70,000 |
| network-following-page-50 | 16 / 16 | 1,163,919 | +281 |
| network-followers-varied-50 | 16 / 16 | 1,107,959 | +236 |
| following-feed-50 | 16 / 16 | 2,555,303 | +281 |
| people-suggestions-20 | 16 / 16 | 2,342,639 | +752 |
| follow-addition | 16 / 16 | 2,295,644 | +254.375 |
| follow-idempotent | 16 / 16 | 1,127,771 | +75 |
| follow-removal | 16 / 16 | 1,613,909 | +164.25 |
| social-follow-feed-suggestions | 16 / 48 | 6,347,420 | +626 |
| private-thread-20-max-bodies | 16 / 16 | 7,318,258 | +87 |
| stable-post-body-edit-4096 | 16 / 16 | 7,461,869 | +10,032.5 |
| stable-post-body-read-4096 | 16 / 16 | 1,846,080 | +29 |
| metadata-after-large-text | 16 / 32 | 2,896,703 | +70 |
| public-profile-broad | 16 / 16 | 1,490,605 | +70 |
| profile-visible-stats-after-hidden-prefix | 16 / 16 | 1,251,213 | +70 |
| transition-first-post-after-idle-expiry | 1 / 1 | 8,507,248 | +5 |

First-follow growth rises **55,465,140→73,375,470 (+32.29%)**, including 11,760,000 additional heap-fee instructions. Against cache/app it rises 17,990,330 (+32.48%). Common following/feed reads also retain their small increases; the first-growth loss is not warmed away. The cache→Main comparison has two additional relative losses while still beating baseline: `people-suggestions-bounded-window` **+164** and `topic-tags-4` **+15,000**; every incremental loss is in its 107-row CSV. Whole-call/fee differences do not identify the responsible source paths.

Before lifecycle, selected allocated heap is **1,212,416,000 bytes**, **+5,046,272** versus baseline; stable memory ties at **1,693,777,920**. Total IC accounting is **2,906,818,567 bytes**. This is allocated/accounting capacity, not live graph bytes or RSS. The default 3 GiB limit applies to Wasm heap alone. Larger dense directory rows and spare leaves remain source tradeoffs; these measurements do not claim universally optimal space.

Population and setup have distinct cost scopes:

| Measured phase | Calls | Baseline instructions | Selected Main | Rejected SDK |
| --- | ---: | ---: | ---: | ---: |
| Core seed | 8,801 | 523,959,809,040 | 523,516,929,040 | 523,440,793,060 |
| Graph seed | 5,398 | 87,970,329,506 | 75,001,847,812 | 74,996,532,883 |
| DM seed | 938 | 20,860,662,901 | 20,842,104,827 | 20,838,531,103 |
| Engagement/report growth setup (separate) | 2,560 | 4,569,198,487 | 4,575,917,949 | 4,575,917,564 |

The first three rows comprise **15,137 measured core/graph/DM seed calls**, not all initialization. The separate growth setup contains 2,048 reading sessions and 512 reports in 80 windows. A further **776 watch/read/view setup writes**, plus validation queries, executed without a dedicated instruction total. Full initialization cost is therefore unavailable; no setup business work was skipped. Verification/clock host requests and the explicit first-growth fixture are also outside the three seed totals. The setup-scope audit is hashed in inputs.

All 21 lifecycle records pass: actual same-artifact KEEP, trap rollback, exact bounded owner/text/private snapshots and fresh work after recovery. **Full Large stable-byte export is explicitly NOT_RUN.** Small's full-byte checks do not become a Large export. Compatible cross-artifact KEEP was not attempted; private graph/owner contracts changed, and admission was not weakened. PocketIC pin is `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The rejected SDK variant changes four allocator-function `inline(always)` hints, not forum text storage; all app Rust source is byte-identical to selected Main. Forum-only results improve 87 rows, tie 19 and add 2 instructions to `moderator-pending-page-50`. However the separately exact Heavy16 RRT comparison improves Nyxus complete replicated instructions 0.0502% while Hylix complete replicated instructions rise 0.0030%, discarded-query instructions rise 1.2421% and stable capacity rises **2,621,440 bytes across 16 canisters**. Hylix simulated p50/p95 latency improves 8.33%/2.08%, a retained benefit that does not erase those instruction/capacity losses. The optional SDK remains rejected; these allocator inline hints are unrelated to post/DM/bio body inlining. Exact broad-work metrics and hashes remain in inputs.

Raw result JSON, replies, traces and SDK source archives remain local. This publication was assembled from existing runs with static comparators and read-only source/hash checks; it added no new builds or server calls.

[Owned shutdown receipts](owned-closure.json) confirm both hosts exited cleanly
and removed their temporary state. [Final copy cleanup](cleanup.json) preserves
the audit for deleting their redundant server executables while retaining the
canonical pin, evidence and user's viewer.
