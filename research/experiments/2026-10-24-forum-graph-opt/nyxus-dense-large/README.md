# Dense native graph — populated Large fixture

**Selected native graph representation.** The completed Dense-only `db89b10a…` run passes exact business/protocol comparison: **21 cheaper, 57 tied and 29 costlier primary rows**. It excludes the app AND/scoped-reader/borrowed-suggestions changes, Lazy, H1/H3 and cache/static-config follow-ups.

Both fresh fixtures passed **134 full rows and 21 lifecycle records**. All **107 primary rows, 1,667 logical samples and 2,147 physical calls per arm** match in replies, bounded work counters, requests, denominators, PIN/settings, Wire contract and canonical build class. Ordinary rows warm once and use 16 varied requests; transitions and mixed workflows keep their recorded denominators. Initial population is **300,000 users, 64 categories, 100,000 topics, 1,000,000 posts and 3,000,000 likes**, plus the exact graph and DM fixtures.

Baseline `f0c3ba4f03c65065179cb4e5323d78d16e899c9380ee9680eb67fcd5030d5824`; Dense `db89b10a2934805cf3f126f8c2e6af04430fe85c76ce536eaf6dd730cb19a289` from canonical source `e4f38181c3143e20ee33589ea001b95f1d8ecacf`; PocketIC `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. The [complete 107-operation CSV](functions.csv) preserves exact totals/means and all wins, ties and losses. [Input hashes and acceptance scope](inputs.json) link the saved comparison, results, native gates and actual metadata proof; this packager reran none of them.

The main hub results are complete-call gains, including fees. Means are rounded here; heap-fee deltas are already included in instruction changes, and separately reported stable fees remain unavailable.

| Operation/scenario | Samples / calls | Before instructions / sample | After instructions / sample | Change | Heap-fee Δ / sample |
| --- | ---: | ---: | ---: | ---: | ---: |
| network-followers-hub-50 | 16 / 16 | 2,365,952 | 1,327,436 | -43.8942% | -1,040,000 |
| celebrity-follow-removal | 16 / 16 | 10,916,840 | 1,939,899 | -82.2302% | -6,385,000 |
| celebrity-follow-insertion | 16 / 16 | 10,921,912 | 1,945,013 | -82.1916% | -6,385,000 |

**All 29 regressions are retained below.** Cold first-follow growth is an un-warmed, one-call transition and rises **32.2911%**; it is separate from ordinary warm request means. Common bounded network paths and unrelated public/private operations also regress. No fee difference is assigned to a source mechanism or allocation without the separate profiles, which remain ongoing.

| Operation/scenario | Samples / calls | Before instructions / sample | After instructions / sample | Change | Heap-fee Δ / sample |
| --- | ---: | ---: | ---: | ---: | ---: |
| transition-first-follow-growth | 1 / 1 | 55,465,140 | 73,375,470 | +32.2911% | +11,760,000 |
| watched-dashboard | 16 / 16 | 1,917,466 | 1,977,466 | +3.1291% | +60,000 |
| reply | 16 / 16 | 7,262,235 | 7,362,268 | +1.3774% | +100,000 |
| reader-advance | 16 / 16 | 1,908,161 | 1,988,161 | +4.1925% | +80,000 |
| discussion-interaction | 16 / 64 | 14,538,039 | 14,618,039 | +0.5502% | +80,000 |
| content-audit | 16 / 16 | 168,565,093 | 168,635,180 | +0.0415% | +70,000 |
| duplicate-preflight-existing | 16 / 16 | 2,184,719 | 2,264,719 | +3.6617% | +80,000 |
| moderator-duplicate-advisory | 16 / 16 | 2,282,136 | 2,362,136 | +3.5054% | +80,000 |
| duplicate-preview-reply-moderation | 16 / 64 | 13,898,616 | 14,228,614 | +2.3743% | +330,000 |
| transition-first-view-new-day | 1 / 1 | 3,178,339 | 3,178,685 | +0.0108% | 0 |
| report-submission | 16 / 16 | 1,856,609 | 1,881,622 | +1.3472% | +25,000 |
| moderator-pending-page-50 | 16 / 16 | 1,665,499 | 1,705,499 | +2.4016% | +40,000 |
| moderator-resolution | 16 / 16 | 1,690,467 | 1,760,467 | +4.1408% | +70,000 |
| network-following-page-50 | 16 / 16 | 1,163,638 | 1,163,919 | +0.0241% | 0 |
| network-followers-varied-50 | 16 / 16 | 1,107,723 | 1,107,959 | +0.0213% | 0 |
| following-feed-50 | 16 / 16 | 2,555,022 | 2,555,303 | +0.0109% | 0 |
| people-suggestions-20 | 16 / 16 | 2,341,887 | 2,351,813 | +0.4238% | +5,000 |
| people-suggestions-bounded-window | 16 / 16 | 1,591,654 | 1,591,886 | +0.0145% | 0 |
| follow-addition | 16 / 16 | 2,295,390 | 2,295,644 | +0.0110% | 0 |
| follow-idempotent | 16 / 16 | 1,127,696 | 1,127,771 | +0.0066% | 0 |
| follow-removal | 16 / 16 | 1,613,745 | 1,613,909 | +0.0101% | 0 |
| social-follow-feed-suggestions | 16 / 48 | 6,346,794 | 6,357,773 | +0.1729% | +5,000 |
| topic-tags-4 | 16 / 16 | 1,420,059 | 1,435,059 | +1.0562% | +15,000 |
| private-thread-20-max-bodies | 16 / 16 | 7,318,171 | 7,318,258 | +0.0011% | 0 |
| stable-post-body-edit-4096 | 16 / 16 | 7,451,836 | 7,461,869 | +0.1346% | +10,000 |
| stable-post-body-read-4096 | 16 / 16 | 1,846,051 | 1,846,080 | +0.0015% | 0 |
| metadata-after-large-text | 16 / 32 | 2,896,633 | 2,896,703 | +0.0024% | 0 |
| public-profile-broad | 16 / 16 | 1,490,535 | 1,490,605 | +0.0046% | 0 |
| profile-visible-stats-after-hidden-prefix | 16 / 16 | 1,251,143 | 1,251,213 | +0.0055% | 0 |

Population is separate from those primary rows. Graph seeding uses the same **5,398 calls**, falling from **87,970,329,506 to 76,164,236,414 instructions**: **−11,806,093,092 (−11.806 billion)**. The saved comparison also records core population (8,801 calls, −448,080,000) and DM population (938 calls, −18,558,074). These phase totals are not added to unrelated primary means or reported as throughput.

Capacity also changes. The table contains IC-reported Wasm linear capacity, including free high-water space; these are not live allocation bytes or host RSS. Stable capacity and the configured 3 GiB Wasm limit match in both arms. The cold-growth diagnostic temporarily holds a snapshot; it restores the same artifact before ordinary graph seeding.

| Stage | Before Wasm bytes | Dense Wasm bytes | Change | Stable bytes, both |
| --- | ---: | ---: | ---: | ---: |
| Core population, before graph seed | 1,072,562,176 | 1,072,562,176 | 0 | 1,269,956,608 |
| Cold first follow, grown diagnostic | 1,089,273,856 | 1,094,123,520 | +4,849,664 | 1,269,956,608 |
| Graph + DM population complete | 1,207,042,048 | 1,212,088,320 | +5,046,272 | 1,683,488,768 |
| Before lifecycle | 1,207,369,728 | 1,212,416,000 | +5,046,272 | 1,693,777,920 |
| After lifecycle | 1,207,369,728 | 1,212,416,000 | +5,046,272 | 1,693,777,920 |

After lifecycle, Dense has **5,046,272 more Wasm-capacity bytes**. IC-reported Wasm binary size is **435,964 → 439,233 bytes (+3,269)**; total IC-accounted size is **2,901,768,861 → 2,906,818,402 (+5,049,541)**. Total accounting includes its recorded categories and is not an object-memory measurement. Snapshot categories and all stage totals remain in `inputs.json`.

Existing qualification includes **9 native graph tests** and a **fresh 131-test Forum gate**, plus an actual target-Wasm Graph metadata constant assertion with a wrong-byte negative control. All immutable artifact/archive records were verified. The unchanged Minima policy uses exact 65-input source-equivalence reuse from the existing compiled proof; it is not a fresh Minima assertion. These are linked saved receipts, not tests rerun for this packet.

The changed graph source/representation contract requires fresh fixtures. Each fresh arm passed its own actual same-artifact KEEP and rollback checks; **no cross-artifact A→B KEEP** is claimed. Full Large stable-byte export is **NOT_RUN**; exact bounded owner/private/text/analytics and canary verification retains its existing scope. No admission policy was weakened.

Root is selecting code. Source profiles and any explanation of page/heap changes will be supplied separately by the measurement owner. This packet publishes measured costs and capacity tradeoffs without inferring causes, merging candidate effects or declaring a winner. Raw replies, huge traces and SDK source archives remain local.
