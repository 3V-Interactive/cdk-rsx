# Combined app + dense NativeGraph preview — Small

**Draft; selection remains pending Large and root review.** Canonical `625308c1` / immutable Wasm `5b292e689b9cddcf2ba6e0ac06a7178259576f7e2d421a126b54504ff7b486f6` combines the prior application fixes, c9 write scratch and Topic visibility cache with certified dense degree-adaptive NativeGraph. H1, H3 and lazy directories are excluded.

Both direct **exact** comparisons passed **107 primary rows, 1,667 logical samples, 2,147 physical calls and 21 lifecycle records per arm**. Every fresh run passed 134 rows. Original baseline `f0c3ba4f…` → preview: **22 cheaper, 67 tied, 18 costlier**. Cache/app `34f8b344…` → preview: **4 cheaper, 87 tied, 16 costlier**. Raw/business replies, all counters, ordering/cursors, request/call denominators, PIN/settings, Wire contract and canonical build class match. No work-counter exception or synthetic throughput sum is used.

Initial fixture: **100 users, 16 categories, 200 topics, 2,000 posts, 6,000 likes**, plus graph/community fixtures. Ordinary rows warm once and use 16 samples; first transitions and multi-call scenarios preserve their actual denominators. PocketIC pin is `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The [complete 107-row three-arm CSV](comparison.csv) preserves exact totals, means, fees, deltas and ties; [input hashes and qualification scope](inputs.json) bind both direct comparisons and immutable artifacts. The table below lists **every row that regresses against either control**. Deltas are exact instructions per sample; displayed preview means are rounded. A sample may contain several calls. Whole instructions include all fees; separate ordinary stable fees remain unavailable, not zero.

| Operation/scenario | Samples / calls | Preview instructions / sample | Δ vs original baseline | Δ vs cache/app |
| --- | ---: | ---: | ---: | ---: |
| transition-first-follow-growth | 1 / 1 | 1,305,144 | +2,161 | +2,161 |
| reply | 16 / 16 | 5,089,449 | +5 | 0 |
| duplicate-preview-reply-moderation | 16 / 64 | 10,473,027 | +11 | 0 |
| network-following-page-50 | 16 / 16 | 834,904 | +281 | +281 |
| network-followers-hub-50 | 16 / 16 | 995,505 | +1,066.4375 | +1,066.4375 |
| network-followers-varied-50 | 16 / 16 | 860,017 | +233.3125 | +233.3125 |
| following-feed-50 | 16 / 16 | 1,196,751 | +281 | +281 |
| people-suggestions-20 | 16 / 16 | 1,065,009 | -4,284.1875 | +5,484.1875 |
| people-suggestions-bounded-window | 16 / 16 | 821,908 | -1,464.125 | +164 |
| follow-addition | 16 / 16 | 1,577,505 | +236 | +236 |
| follow-idempotent | 16 / 16 | 652,919 | +75 | +75 |
| follow-removal | 16 / 16 | 854,033 | +164 | +164 |
| celebrity-follow-removal | 16 / 16 | 959,730 | +164 | +164 |
| celebrity-follow-insertion | 16 / 16 | 964,895 | +232 | +232 |
| social-follow-feed-suggestions | 16 / 48 | 3,423,758 | -4,388.0625 | +6,661.5625 |
| reply-to-parent | 16 / 16 | 5,886,421 | +262 | 0 |
| metadata-after-large-text | 16 / 32 | 2,415,420 | +70 | +70 |
| create-topic-stable-body-1024 | 16 / 16 | 5,167,610 | +7 | 0 |
| public-profile-broad | 16 / 16 | 1,261,829 | +70 | +70 |
| profile-visible-stats-after-hidden-prefix | 16 / 16 | 1,086,468 | +70 | +70 |
| transition-first-post-after-idle-expiry | 1 / 1 | 6,090,927 | +5 | 0 |

The original-baseline one-tag/AND/related-topic gains remain **−37.72% / −18.84% / −26.03%**; all three tie against the cache/app artifact. Thus those gains belong to the combined app history, not newly to NativeGraph. Against cache/app, NativeGraph's notable Small increases include suggestions **+5,484.1875** and the social interaction **+6,661.5625** instructions/sample. This 100-user network remains below the 512-edge promotion threshold; Small does not qualify the promoted large-hub path.

The four cheaper cache/app→preview rows are `discussion-interaction` **−5,000**, `private-thread-20-max-bodies` **−80,000**, `private-inbox-reading-session` **−10,000**, and `notification-discussion-message-session` **−4,930** instructions/sample. The two private-read rows return to exact original-baseline costs. Measured heap fees explain −5,000/−80,000/−10,000/−5,000 respectively; these compiled-artifact page changes are not assigned to a graph algorithm without attribution.

Population is separate. Base population (19 calls) saves **789,600** versus original baseline and **320,000** versus cache/app. Graph population (12 calls) saves **2,088,183** versus original baseline but **adds 38,839** versus cache/app; community population (one call) ties. Exact totals remain in the input summary.

Allocated heap/stable capacities tie at the recorded Small checkpoints. IC total accounting is 3,626 bytes above baseline and 3,254 above cache/app because of binary size; these are not live payload bytes or RSS. Dense NativeGraph has larger vertex rows and spare leaf capacity, so equal rounded Small heap capacity establishes no live-space or Large capacity claim.

All 21 lifecycle checks pass, including actual same-artifact KEEP, full Small stable-byte verification, traps/rollback and fresh work after recovery. The existing native gate passes 136 tests. Compatible cross-artifact KEEP was **not attempted**: NativeGraph's private representation and the app's private interpretation/source contracts differ. No admission policy was weakened. Retained-ready binds the preview artifact to its complete result; this report made no server call. Root owns subsequent source-profile diagnostics, which are not part of these primary costs.

Source receipts show all 107 app Rust records unchanged cache/app→preview; only the NativeGraph crate changes among SDK records. H1/H3/Lazy source is absent. Frozen graph source and the preview's archived Cargo/README/lib/adjacency records match. The expected-policy receipt remains source evidence; it is not a fresh compiled metadata assertion or current-live checker PASS.

Conditional living-doc drafts remain adequate for this possible selection: apply the Native degree-adaptive and contract/history variants only after selection; leave the Lazy/H1/H3 variants unapplied. The ignored Native README draft's apply anchor was corrected for the README already carried by selected Native source. Its 512/256 hysteresis, 1,000-edge bounded payload shifts, exact iterators, eager directory costs and private-contract wording remain accurate, with no new run figures in living prose. No tracked documentation, source, SDK, builds or tests were changed for this review; only the existing static comparators and ignored report files were used.
