# Combined application candidate — Small fixture

**Selection remains pending the real 300,000-user workload.** This is app candidate `de18913a`: bounded AND membership windows, scoped conversation readers and borrowed second-hop suggestions. It excludes the unbuilt `c9ef2201` write-preflight scratch and cache follow-ups, and every SDK graph-layout candidate.

Both fresh runs passed 134 rows. The exact comparator passed all **107 primary rows, 1,667 logical samples, 2,147 physical calls and 21 lifecycle records per arm**: **16 cheaper, 87 tied, 4 costlier**. Business/raw replies, counters, request/call denominators, PIN/settings, Wire contract, canonical compiler/path/flags and row/lifecycle coverage match. Ordinary rows warm once and use 16 samples; designated transitions and multi-call scenarios retain their actual denominators.

Initial fixture: **100 users, 16 categories, 200 topics, 2,000 posts and 6,000 likes**, plus the graph/community fixtures. Population costs remain separate. The Large series uses separate fresh runs; these Small results alone establish no Large gain.

Baseline `f0c3ba4f03c65065179cb4e5323d78d16e899c9380ee9680eb67fcd5030d5824`; candidate `898efeae920a561d7fe8da13a3d4cb24352a06d9e0e7796ed316f33f9350fc9c`; PocketIC `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. SDK inputs are unchanged. The [complete 107-row comparison](comparison.json) and [input hashes and qualification scope](inputs.json) retain exact identities and denominators. SDK policy evidence is an explicit transfer from prior compiled proof using exact archived source equality, not a fresh metadata probe or current-live source-checker PASS.

The table shows every changed row. Instructions are whole-call costs, including all fees; means are rounded here. A sample can contain several physical calls. The heap-fee delta is already included in the instruction delta. Separate stable fees are unavailable in ordinary rows, not zero.

| Operation/scenario | Samples / calls | Before instructions / sample | After instructions / sample | Change | Heap-fee Δ / sample |
| --- | ---: | ---: | ---: | ---: | ---: |
| people-suggestions-20 | 16 / 16 | 1,069,294 | 1,059,525 | -0.9135% | 0 |
| people-suggestions-bounded-window | 16 / 16 | 823,372 | 821,744 | -0.1977% | 0 |
| social-follow-feed-suggestions | 16 / 48 | 3,428,146 | 3,417,096 | -0.3223% | 0 |
| **tagged-topics-50** | 16 / 16 | 1,737,320 | 1,737,947 | **+0.0360%** | **0** |
| tagged-topics-and-50 | 16 / 16 | 1,113,257 | 1,073,592 | -3.5629% | 0 |
| knowledge-assign-browse-related | 16 / 48 | 4,224,828 | 4,185,450 | -0.9320% | 0 |
| post-citations-page | 16 / 16 | 672,980 | 670,787 | -0.3259% | 0 |
| post-backlinks-hub-50 | 16 / 16 | 715,809 | 712,844 | -0.4141% | 0 |
| post-backlinks-varied-50 | 16 / 16 | 667,601 | 665,568 | -0.3045% | 0 |
| direct-replies-page-50 | 16 / 16 | 673,832 | 671,122 | -0.4021% | 0 |
| reply-ancestors-16 | 16 / 16 | 865,006 | 850,242 | -1.7067% | 0 |
| conversation-context-8-64-256 | 16 / 16 | 1,027,277 | 961,503 | -6.4027% | 0 |
| citations-replacement-4 | 16 / 16 | 1,262,697 | 1,261,887 | -0.0641% | 0 |
| citations-idempotent | 16 / 16 | 663,345 | 662,468 | -0.1322% | 0 |
| **reply-to-parent** | 16 / 16 | 5,886,159 | 5,888,384 | **+0.0378%** | **0** |
| conversation-reply-context-citations | 16 / 64 | 8,534,031 | 8,474,087 | -0.7024% | 0 |
| private-message-send-4096 | 16 / 16 | 3,032,267 | 3,027,267 | -0.1648% | -5,000 |
| **private-thread-20-max-bodies** | 16 / 16 | 6,542,512 | 6,622,512 | **+1.2227%** | **+80,000** |
| **private-inbox-reading-session** | 16 / 64 | 4,808,412 | 4,818,412 | **+0.2079%** | **+10,000** |
| notification-discussion-message-session | 16 / 128 | 17,965,603 | 17,962,828 | -0.0154% | -5,000 |

All four regressions remain visible: one-tag browsing adds **627 instructions/sample**; reply-to adds **2,225**; private thread reads add **80,000 per call**; and the four-call private inbox scenario adds **10,000 per scenario on average**. The latter two increases equal their measured additional heap fees. The private-message and notification-session fee reductions are likewise retained. These private changes are observed compiled-artifact costs; they are not assigned to a graph algorithm without further evidence. The other 87 primary rows tie exactly. No sum of unrelated means is presented as throughput.

Separate matched diagnostics cover ten saved query calls, with exact before/after requests and replies and zero saved whole-instruction observer deltas. For the two context calls, the dynamic component falls from **46,422 → 1,878** and **71,733 → 2,613**, while measured heap and stable fee components stay unchanged. This supports the scratch/copy-work hypothesis without claiming source-line allocations. Physical attribution remains partial on some calls; exact flags and local hashes are indexed in `inputs.json`. These diagnostics do not replace the primary comparison or predict Large behavior.

Each fresh arm passed its actual same-artifact KEEP, full Small stable-byte comparison and rollback checks. Compatible cross-artifact A→B KEEP was **not attempted**: the current owners pin modified implementation sources in their semantic contracts. Platform layout metadata does not prove semantic compatibility, and admission was not weakened. See the existing [screening limitation](../upgrade-screening.md).

Raw fixture replies, traces and SDK source archives remain local; their hashes are recorded in the input receipts.
