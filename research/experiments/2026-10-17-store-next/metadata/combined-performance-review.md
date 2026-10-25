# Combined SDK performance: independent review

The full ordinary-operation benchmark passes its comparison gate. All 14 final
canonical/standalone Candid interfaces match their frozen controls byte for byte.

Baseline: `bench/results/2026-10-17-215155`, SDK `28a1d8d`. Candidate:
`bench/results/2026-10-17-225442`, final integrated source freeze
`19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`.
The [strict comparison](../full-comparison/summary.json) and
[independent audit](evidence/combined-independent-audit.json) agree.

Both artifacts cover all 13 reviewed families, retained and stable placement,
sizes 100/10,000/100,000, and three trials: **78 cohorts, 2,940 cases and 8,820
samples per run**. Population construction is measured; each subsequent case
restores that trial's populated snapshot.
These are the fixed catalog's workloads and data distributions, not all possible
keys, values or application calls. Cell/Blob sizes denote payload bytes; Bloom
sizes denote configured capacity and do not establish exact cardinality.

| Measured positions | Improved | Unchanged | Increased |
| --- | ---: | ---: | ---: |
| Aggregate cases, body instructions | 90 | 2,850 | 0 |
| Aggregate cases, inner instructions | 90 | 2,850 | 0 |
| Message-step positions, body instructions | 90 | 10,544 | 0 |
| Message-step positions, inner instructions | 90 | 10,544 | 0 |

All 90 improvements are exactly 22 instructions in both intervals. They occur
in constructors and copy/transform operations across Map, Set, HashMap, HashSet,
RadixMap and BloomFilter. The largest body reduction is 0.009074%; this is broad
nonregression evidence, not a large ordinary-operation speedup. Every positive
aggregate and per-message residual was checked: there are none, including none
hidden by an improved aggregate. All three trials repeat exactly, including
31,902 measured message executions per run.

The strict memory comparison reports **177,696 unchanged available comparisons**
at before/after/maximum-observed committed boundaries and 324 unavailable entries.
Per-message before/after comparisons add 429,648 unchanged and 1,072 unavailable
positions. There are no changed, added or removed metrics. The independent CSV
audit also checks all 59,232 available case/metric rows and their 177,696 trial
rows, including exact repetition. The maximum observed boundary is not an
intra-call peak; unknown cardinality, allocation traffic, transient heap and dirty
pages are not zero-filled. Named allocation, pool and group reservations can
overlap and must not be added.

Both source archives were checked file by file: 434 baseline inputs and 440
candidate inputs. All 195 benchmark fixture, protocol, runner, catalog and tool
inputs match exactly. The compiler/runtime controls match: identical native
runner SHA256 `ce03990df38bb87586fa003e54721f078957ac32d97a2917ade2cd578191182a`,
PocketIC 16 binary SHA256
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`, pinned
compiler, and canonical Wasm flags. All 26 archived Wasm hashes and lengths in
each run were independently checked. Every candidate Wasm differs from its
baseline counterpart. The strict reader checks compiler-emitted dependency
closure, archived binding declarations, workload/request contracts, complete
catalog/trial coverage and the exact union of complete worker shards. Its own
baseline self-comparison is a tool check, not candidate performance evidence.

The comparator summary counts aggregate residuals; its `steps.csv` preserves
individual messages. The independent audit recomputed both instead of relying
on the aggregate count. All six comparison CSV hashes and row counts match the
summary. Operation intervals are the frozen `performance_counter(0)` body/inner
boundaries. Reads execute as updates using immutable scopes. These figures are
not complete billed-message instructions, latency, cycles or deterministic
time-slicing counts.

Each run has 78 complete worker receipts, zero failed/discarded cohorts, verified
before/after controls and 78 verified archived shard hashes. All drivers were
reaped; every owned server was verified stopped. Candidate server cleanup records
22 gone and 56 dead/zombie states; baseline records 10 gone and 68 dead/zombie
states. These are stopped processes, not a claim that every server was reaped by
the launcher. All private temporary directories and successful-run recovery
journals are absent. The earlier `214602` attempt remains explicitly failed and
is excluded from both compared shard unions; no server was recorded for it.

This ordinary-operation gate does not measure the selected upgrade algorithm or
Principal authorization fields. Targeted descriptor-page, Principal and migration
experiments keep their own fixtures, intervals and receipts. In particular,
migration startup-prefix reductions must not be described as complete installation
costs or as these 13-family results. Rejected geometry and bulk/reservation
variants remain rejected even when some of their separate measurements improved.

All ten final canonical plus four standalone Candid files match the corresponding
frozen `final-format10` interfaces byte for byte. Both sets' DID/Wasm manifest
hashes and the new canonical inventory were verified. The table's SHA256 applies
to both compared files; [interface evidence](evidence/combined-candid-review.json)
records their separate paths, hashes, lengths and the actual IC reports.

| Artifact | Equal | DID SHA256, baseline and candidate |
| --- | --- | --- |
| async-probe-v1 | yes | `e55ce4c70061a3e6c3b087ba294793e12dca5b2ddfe05f1758262fdf79a652f0` |
| async-probe-v2 | yes | `e55ce4c70061a3e6c3b087ba294793e12dca5b2ddfe05f1758262fdf79a652f0` |
| quickstart-v1 | yes | `a32a06c551cd0db5bb249477188e8c54e78670630c2cde91fc2d55c1cc11ca80` |
| quickstart-v2 | yes | `a32a06c551cd0db5bb249477188e8c54e78670630c2cde91fc2d55c1cc11ca80` |
| shop-v1 | yes | `d85cabfc1fb75158caff95b39491898612b9e4241c25b7d9c3e1ea38cb1721a8` |
| shop-v2 | yes | `d85cabfc1fb75158caff95b39491898612b9e4241c25b7d9c3e1ea38cb1721a8` |
| workflow-v1 | yes | `396cea305a7038bc036715474b5720342b9b1c764e8b9ed3c8dd91689fbe7a65` |
| workflow-v2 | yes | `396cea305a7038bc036715474b5720342b9b1c764e8b9ed3c8dd91689fbe7a65` |
| world-v1 | yes | `e0ca65898bc96b147f793727345c50f228e6ec85fa98c0f918789c0057d5de5b` |
| world-v2 | yes | `e0ca65898bc96b147f793727345c50f228e6ec85fa98c0f918789c0057d5de5b` |
| recursive-v1 | yes | `3c11cf1537cf1871261396b6360621722d07b53071cbf35b3e0c85393b6977c0` |
| recursive-v2 | yes | `3c11cf1537cf1871261396b6360621722d07b53071cbf35b3e0c85393b6977c0` |
| standalone-v1 | yes | `1d2bc209fabd15957a1d8a18fde5866323bb20b0bb83ab4552eb5538290f02fe` |
| standalone-v2 | yes | `2819f0c140d24540ffc448cc2d1ebecf2a25ded9c5ca89f63b9cb76bdbc044ae` |

The production `check_candid` validates Wasm, exact public Candid metadata and
exact public method names/modes through `wasmparser`; it is separate from this
same-app interface equality check. No build or SDK edit was performed. This
research-only record does not change the measured source.

[Audit receipt hashes](evidence/combined-performance-qualification.json) pin the
review, comparator inputs, run archives and unchanged live SDK source inventory.
