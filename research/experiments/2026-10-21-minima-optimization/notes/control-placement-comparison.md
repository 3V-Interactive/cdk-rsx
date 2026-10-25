# Final control and scratch placement comparison

Both placement artifacts pass the full offline audit: 1,024 varied replies,
32 first replies, 69 raw traces and 1,092 complete committed executions each.
All saved semantic replies exactly match cached-global-inline excluding body
counters. Source archives, manifests, outputs, installed module hashes, saved
statistics, four reconciled profile ledgers and owned server cleanup pass.
The complete report now covers 14 artifacts / 15,288 committed executions.

| Matched populated matrix, 1,024 calls | Complete instructions | Heap fees | Remaining metered work |
| --- | ---: | ---: | ---: |
| cached-global-inline | 1,557,977,260 | 737,440,000 | 820,537,260 |
| placed controls, Global scratch | 1,558,178,849 | 737,440,000 | 820,738,849 |
| placed controls, Nyxus scratch | 1,425,953,113 | 604,320,000 | 821,633,113 |

Recommend **Nyxus scratch with the placed controls** for final qualification.
Against cached-global-inline it saves 132,024,147 complete instructions
(**8.47407%**), with 133,120,000 lower heap fees and 1,095,853 more remaining
metered work. Against the otherwise identical placed-Global variant it saves
132,225,736 (**8.48592%**). The fixed matrix weights every workload equally;
this is not a deployment frequency model. The remaining work includes stable
and other API/copy/page charges and is not pure CPU.

Twenty-nine workload means drop by exactly 160,000 instructions per call,
entirely from heap fees. Three graph rows regress versus cached-global-inline:

| Graph workload | Complete delta/call | Heap delta/call | Remaining delta/call |
| --- | ---: | ---: | ---: |
| graph-cutset-cut | +160,808.8125 | +160,000 | +808.8125 |
| graph-cutset-cut-8 | +166,661.40625 | +160,000 | +6,661.40625 |
| graph-cutset-cut-32 | +186,775.1875 | +160,000 | +26,775.1875 |

These graph losses remain material qualification results. The four bounded
profiles do not include graph, so their first-source-fault attribution must not
be invented from these total charges. For PHOBIC, Ribbon, Aeris point and
QSketch, every ledger drops exactly 160,000 heap instructions, from 720,000 to
560,000, while static/dynamic/API/stable rules remain exact. Thus this final
round measures a placement gain; it does not establish a new stable-read helper
selection or fewer copies.

The IC reviewer recomputed exact region evidence. All 32 PHOBIC calls remove
region34 from both accessed and dirty sets. In its bounded Global profile,
region34 first appears while fixed.rs encodes a u64 into workspace; the relocated
Store empty-Hylix RefCell access is already on33. Across all 96 graph calls,
region34 remains and Nyxus additionally accesses and dirties region32, the
platform provider control at 2 MiB. Per-cut temporary vertices Vec allocation
is consistent with a page-claim/release interaction after removing the pinned
Global scratch allocation; that caller explanation is an inference, since no
graph caller stack was captured. The actual region and complete cost changes
are measured. See `../ic-review/control-placement-region-comparison.json` and
the reviewer's exact placed profile origin reports.

The separate no-op is 321,610 instructions for both placed variants, versus
401,660 for cached-global-inline. Its heap fees fall 400,000 to 320,000 and its
remaining work falls by 50. The bundle also contains d47b0ed6. The IC reviewer
independently attributes the old no-op surcharge to the limits.bytes load in
region16, which that annotation targets; the no-op gain cannot be assigned to
Rc relocation. No no-op subtraction is used.

Wasm heap/stable capacities remain 16,842,752 / 1,835,008 bytes. Installed binary
metrics are 605,808 for the prior control, 606,695 for placed-Global and 606,724
for placed-Nyxus. The separately captured first call and first varied call have
identical costs at the same input. Populated setup has already exercised scratch;
these are not first-creation or KEEP reconstruction measurements.

The paired placed artifacts have identical compiler data and local project
source bytes except two fixture files. Those differences are exactly the
scratch allocator type/constructor, Global versus Nyxus. Engine, Store, codec,
algorithm, input and loop-count bytes are exact. The frozen storage diff from
the prior control contains only the reviewed Shared Rc allocator change and its
focused test, preserving selected A+B authority checks and packing.

| Placed artifact | Wasm SHA-256 |
| --- | --- |
| Global scratch | `2e7cf1342934bb946f8eff00d24276238b22d6380574b90a5d84200c87996571` |
| Nyxus scratch | `2c6c89cc8c752ea69990370f114ad03c992cf4ccb892bde0a245d32e9f8e40b5` |

The source reviews pass in `control-placement-review.md`. Explicit transient
alias teardown, actual KEEP/rollback and final shared Heavy qualification remain
separate gates owned by the parent. No product sources, builds or IC calls were
changed or performed by this audit.

Evidence: both `trial-control-placement-*-audit.json` files,
`trial-control-placement-nyxus-vs-cached-global-inline.json`,
`control-placement-pair-audit.json`, `placement-pair-audit.mjs`,
`trial-audit-summary.json` and `trial-audit.log`. The no-op source attribution is
retained by the IC reviewer in `../ic-review/main-inline-v1-noop-page-origins.json`.
