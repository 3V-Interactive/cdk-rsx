# Current phase-four Store attribution

Fresh coarse attribution confirms substantial metadata and ownership machinery
in the adopted phase-four pipeline. It supports screening the descriptor cache
and private head ownership experiments. It does not project their gains or
replace matched candidate measurements.

The isolated diagnostic starts from exact production `e44b8efd`, reuses the
qualified synchronous profiler byte-for-byte, and adds 28 selected callsite
hooks. All 551 captured inputs remain unchanged through the full canonical
build; the current native DID is freshly generated. The short workload finishes
all 1,920 workflows, 59,400 visits, 18,000 logical deliveries, 2,760 blocks and
36,000 frames, with zero tails, failures, rejections, traps or cleanup. Every
callback pair closes and all before/after probe stacks have depth/overflow zero.

| Disjoint category | Invocations | Exclusive share of instrumented total |
| --- | ---: | ---: |
| Metadata and descriptor reads | 9,033,873 | 14.98% |
| Cell get | 948,316 | 7.89% |
| Ownership release | 99,240 | 6.72% |
| Map read session | 899,966 | 5.75% |
| Ownership retain | 128,160 | 5.27% |
| Reclamation | 153,485 | 5.11% |
| Allocation | 367,381 | 4.68% |
| Cell set | 291,416 | 4.30% |
| Resource creation | 127,080 | 4.06% |
| Map write session | 264,536 | 3.58% |
| Module projection | 1,615,986 | 3.28% |
| Disposal finalization | 153,485 | 2.93% |
| Queue read / write sessions | 392,207 / 230,570 | 2.53% / 2.22% |

MetadataRead includes both `descriptor_field` and public `meta`, so its count is
not a cache-miss or backend-read count. ReferenceCollect includes replace/add/
remove; its 0.52% exclusive share and ReferenceApply's 0.29% exclude nested
ownership/allocation work. ReferenceApply's 18.61-billion inclusive cost overlaps
those rows and must not be added. Cell rows include unprobed Native lift/lower.
Zero rows for unselected categories mean uninstrumented, not free. No physical
slot-byte units are collected in this pass.

The diagnostic totals **122,413,184,274 complete-entry instructions**, versus
109,746,636,650 for the saved whole-only phase-four control: **11.5416% overhead**.
It takes 21 versus 20 feed-plus-drain rounds and 568 versus 525 batches, while
p50/p95/maximum admission-to-completion latency remains 9.6/10.8/10.8 seconds.
The 94.84-billion disjoint exclusive sum leaves 22.52% unprobed, including gaps,
outer work and bookkeeping outside spans. Neither subtracting a fixed probe
cost nor assigning that remainder wholly to business work is justified.

This replaces use of the historical 1.657-trillion prepared-priority profile as
current attribution. That older source predates inline/ranked changes, uses the
full workload and has different hook boundaries. In particular its MetadataRead
row did not cover `descriptor_field`. A difference in category share between
those packets is not evidence of an optimization gain or regression.

The concrete hypotheses remain separate: descriptor reuse may avoid repeated
decode/cache work without changing hit-time authority checks; IndirectMap may
remove per-head resources, ownership edges and reclamation while preserving all
V aliases. They need actual matched IC screens. The [Cell cache-bypass screen](native-cell-root-ic-screen-2026-10-19.md)
already demonstrates why fewer instructions alone need not improve drain time.
The [adopted full-heavy comparison](phase4-ic-results-2026-10-19/README.md) remains
the performance result: the twofold Motoko target is not achieved.

The build takes 623.637 host seconds separately from 12.837 seconds of measured
IC execution and 17.677 seconds of process time. Source, artifacts, exact work,
timing, probe reuse, preflight history, endpoints and raw traces are preserved in
the [qualification packet](qualification/phase4-coarse-short-ic-2026-10-19/receipt.json).
No full-heavy diagnostic run was needed.
