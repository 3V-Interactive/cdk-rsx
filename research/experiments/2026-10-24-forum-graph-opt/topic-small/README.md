# Topic visibility and application candidate — Small fixture

**Selection remains pending the real Large workload.** Candidate `d87db1e0` combines the prior three application changes (bounded AND membership windows, scoped conversation readers and borrowed second-hop suggestions), the `c9ef2201` 80-byte write-preflight scratch, and cached Topic starter visibility. SDK and graph-package source inputs are unchanged. This is not a cache-only or graph-layout experiment.

The direct exact comparison passed **107 primary rows, 1,667 logical samples, 2,147 physical calls and 21 lifecycle records per fresh arm**: **21 cheaper, 78 tied, 8 costlier**. Each run passed all 134 rows. Business/raw replies and every counter, request/call denominator, PIN/settings, public Wire contract, canonical build class and row/lifecycle coverage match. Ordinary rows warm once and use 16 samples; first transitions and multi-call scenarios retain their actual denominators.

Initial fixture: **100 users, 16 categories, 200 topics, 2,000 posts and 6,000 likes**, plus graph/community fixtures. Population is separate from the measured API rows. Small establishes no Large gain.

Baseline Wasm `f0c3ba4f03c65065179cb4e5323d78d16e899c9380ee9680eb67fcd5030d5824`; candidate `34f8b3442b290d8dc217484f470f45efaac9ec85872a2421064755aadc5451f3`; PocketIC `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. The [full three-arm comparison](comparison.csv) includes all 107 operation names, exact totals/means, fees, deltas and ties. [Input hashes and scope](inputs.json) bind the run results, both direct comparisons, manifests, native log and separate diagnostics. Raw fixture replies, traces and SDK archives remain local.

The principal gains versus baseline are **one-tag −37.72%, AND −18.84% and related topics −26.03%**. The table includes these three and **every costlier primary row**. Means are rounded here; deltas use exact totals. Whole-call instructions include all fees, so heap fees must not be added again. Separate ordinary stable fees are unavailable, not zero.

| Operation/scenario | Samples / physical calls | Before instructions / sample | Candidate / sample | Change | Δ instructions / sample |
| --- | ---: | ---: | ---: | ---: | ---: |
| tagged-topics-50 | 16 / 16 | 1,737,320 | 1,082,049 | -37.7173% | -655,270.5625 |
| tagged-topics-and-50 | 16 / 16 | 1,113,257 | 903,534 | -18.8386% | -209,722.5 |
| related-topics-10 | 16 / 16 | 1,425,261 | 1,054,250 | -26.0311% | -371,011 |
| reply | 16 / 16 | 5,089,444 | 5,089,449 | +0.000098% | +5 |
| discussion-interaction | 16 / 64 | 10,665,503 | 10,665,508 | +0.000047% | +5 |
| duplicate-preview-reply-moderation | 16 / 64 | 10,473,016 | 10,473,027 | +0.000105% | +11 |
| reply-to-parent | 16 / 16 | 5,886,159 | 5,886,421 | +0.0045% | +262 |
| private-thread-20-max-bodies | 16 / 16 | 6,542,512 | 6,622,512 | +1.2228% | +80,000 |
| private-inbox-reading-session | 16 / 64 | 4,808,412 | 4,818,412 | +0.2080% | +10,000 |
| create-topic-stable-body-1024 | 16 / 16 | 5,167,603 | 5,167,610 | +0.000135% | +7 |
| transition-first-post-after-idle-expiry | 1 / 1 | 6,090,922 | 6,090,927 | +0.000082% | +5 |

The **+80,000** private-thread and **+10,000** private-inbox increases equal their additional measured heap fees and are unchanged from the prior combined candidate. They remain compiled-artifact regressions rather than an attributed cache effect. Reply-to remains **+262** instructions/sample versus baseline. Ordinary reply and topic creation add **5** and **7** respectively; the affected multi-call scenarios and first transition above preserve their small increases rather than rounding them into ties. The other 78 rows tie exactly; all remaining cheaper rows are retained in the CSV. No sum of unrelated means is presented as throughput, and no host-latency gain is claimed.

The second **direct exact comparison**, prior combined Wasm `898efeae…` → `34f8b344…`, also passed 107 rows/21 lifecycle records: **12 cheaper, 90 tied, 5 costlier**. It isolates **c9 scratch plus the visibility cache together**. One-tag falls 37.7398%, AND 15.8401% and related topics 26.0311%; reply-to falls 1,963 instructions/sample while remaining above the original baseline. Its five losses are `reply` +5, `discussion-interaction` +5, `duplicate-preview-reply-moderation` +11, `create-topic-stable-body-1024` +7 and `transition-first-post-after-idle-expiry` +5. The two private-read regressions tie against that prior candidate.

Separately measured population also stays visible: versus the prior candidate, base population adds **10,400** instructions across 19 calls, graph population saves **887,222** across 12, and community population ties across one. Exact baseline/prior/candidate totals are in the input summary. Allocated heap and stable capacities tie at the recorded checkpoints; IC total accounting also includes the differing binary size. These are allocated/accounting measures, not live payload bytes or host RSS.

Separate matched diagnostics cover ten saved query calls per arm, with exact ordinary/profiled and cross-arm requests/replies, reconciled ledgers and zero whole-instruction observer deltas. For the two AND queries, prior→candidate whole costs fall **860,191→620,105** and **1,022,519→782,433**. Each loses **240,000 heap-fee instructions**; dynamic components remain 2,778/2,716 and stable fees remain 80,000 per call. This supports the reduced visibility-read hypothesis without assigning every combined gain to the bool. All ten candidate source dictionaries are complete; physical stacks are complete for six and partial for four. Diagnostic calls do not replace the primary means or predict Large costs.

The existing native gate passed **136 tests**, including the independent first-post-index/hidden-state oracle after partial seeding, starter/reply hide/unhide/no-ops, locks, edits, likes, delayed starter creation and service rebinding. The private bool is initialized false before a starter exists, follows that starter's visibility, and fits the asserted **80-byte Topic stride**; it adds no public Wire field. Starter hide/unhide adds a Topic write whose isolated cost is not established by this primary table.

Each fresh arm passed actual same-artifact KEEP, full Small stable-byte verification, rollback and fresh work after recovery. **Compatible cross-artifact KEEP was not attempted.** Equal stride does not authorize interpreting old padding as a bool; the private record/interpretation and pinned owner-source inputs change. Admission was not weakened. SDK policy evidence remains unchanged-source transfer from prior compiled proof, not a new SDK metadata probe or current-live checker PASS.
