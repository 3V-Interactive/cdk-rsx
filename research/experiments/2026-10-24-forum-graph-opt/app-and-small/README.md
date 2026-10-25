# AND-tag application candidate — Small fixture

**Selection pending the real 300,000-user workload.** This isolates the ordered secondary-tag membership window; it does not include the conversation-reader, borrowed-suggestions or graph-layout candidates.

Both fresh runs passed 134 rows. The existing exact comparator passed all 107 primary rows, 1,667 logical samples, 2,147 physical calls and 21 lifecycle records. It checks every business reply/counter, request/call denominators, PIN/settings, Wire contract, canonical compiler/path/flags and complete row/lifecycle coverage. Ordinary rows warm once and use 16 samples; designated transitions and multi-call scenarios retain their different denominators.

Initial fixture: 100 users, 16 categories, 200 topics, 2,000 posts and 6,000 likes, plus the graph/community fixtures. Population is separate from measured calls. This is neither a scale-down labelled as 300k nor a body-only timer.

Baseline `f0c3ba4f03c65065179cb4e5323d78d16e899c9380ee9680eb67fcd5030d5824`; candidate `8b9c7185cf3b7414bcc5b2fcb448143cf06454002a67e1cc46192a92f373506a`; PocketIC `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. SDK inputs are unchanged. The [complete comparison](comparison.json) and [input hashes](inputs.json) retain the exact identities and denominators.

| Operation/scenario | Before instructions | After instructions | Change |
| --- | ---: | ---: | ---: |
| tagged-topics-50 | 1,737,320 | 1,737,947 | +0.0360% |
| tagged-topics-and-50 | 1,113,257 | 1,073,592 | -3.5629% |
| knowledge-assign-browse-related | 4,224,828 | 4,185,450 | -0.9320% |
| private-thread-20-max-bodies | 6,542,512 | 6,622,512 | +1.2227% |
| private-inbox-reading-session | 4,808,412 | 4,818,412 | +0.2079% |

The other 102 primary rows tie exactly. Means are rounded above. The private-thread regression is exactly 80,000 additional heap-page instructions per call; the private mixed scenario adds 10,000 on average. Those costs remain in the comparison and are not attributed to the AND algorithm without further evidence. Stable fees are unavailable in ordinary rows, not zero.

Actual compatible A→B KEEP was not attempted: these app declarations include modified implementation sources in their semantic contracts. Each run instead passed its own actual same-artifact KEEP and rollback checks. See [the screening limitation](../upgrade-screening.md). No admission policy was weakened.
