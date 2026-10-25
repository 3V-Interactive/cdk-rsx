# Existing applications retested against the implemented SDK fixes

All five existing application authors passed their focused native and actual
PocketIC retests. No SDK correctness blocker was found; each verdict is **happy
with caveats**. Matched Tracker and knowledge-base 100k runs also passed. Large
capacity comparisons are separate from the small-graph qualification and retain
their measured instruction tradeoffs.

The tested SDK is the 404-file source inventory
`b2adedc802cc78ca6602f2f2705ecbc373388e0d9a6b7b6a8c9fc62fb6d2be05`.
Each application built both revisions fresh, installed fresh V1 with Store format
10 and upgraded to fresh V2 with KEEP. No earlier-format saved image was reused.
The authors checked SDK hashes before and after their builds and execution,
preserved original/provisional evidence, and kept frozen application memory
contracts unchanged. Application changes stayed inside the ignored `playground/`.

These are additional application checks, separate from the SDK's
[1,329 native executions and fourteen lifecycle Wasms](../2026-10-17-trial-fixes/cleanup/final-format10/report.md)
and the [complete collection performance gate](2026-10-17-trial-fixes-performance.md).
The application-native counts below total **70 executions** across V1/V2
configurations; they are not seventy distinct test cases.
The [curated qualification](../../archive/artifacts/2026-10-17-trial-fixes/apps/small/qualification.json)
retains the five exact author-result receipts and their hashes.

| Application | Native V1 / V2 | Prepared V1 bytes | Prepared V2 bytes | Actual PocketIC coverage |
| --- | ---: | ---: | ---: | --- |
| Forum | 5 / 6 | 1,453,458 | 1,725,797 | Nested topics/posts, 32-KiB Blob edits, authorization, populated conversion, continued writes and bounded cleanup completion |
| DAO | 8 / 8 | 1,410,968 | 1,692,879 | Saved ballot snapshots despite changed current membership, dependency injection, grants and exact-once behavior; seven check groups |
| Tracker | 5 / 6 | 1,557,187 | 1,934,301 | Two sibling-perturbed fixtures, issue/history preservation and default priority, V1→V2, repeated V2 KEEP and fresh V2 |
| Knowledge base | 5 / 7 | 1,683,581 | 2,049,558 | Recursive folders, shared Documents and exact Blob identities, two partial uploads through conversion, finish/cancel and bounded subtree cleanup |
| Reservations | 9 / 11 | 1,589,456 | 1,899,894 | Baseline and independently perturbed sibling state, records/slots/audit/RTree continuations, authorization, idempotency and V1→V2 KEEP |

## What the fixes enable

Module-owned frozen state is sufficient for the converters. DAO preserves the
ballot module's saved membership snapshot while the current Membership module
changes independently. Tracker and Reservations exercise independently changed
sibling state without cross-module reads during conversion. Service dependencies
bind after the upgrade; they are separate from persistent attachment ownership.

Knowledge base preserves both published Blob handles and pending BlobBuilders.
After conversion, one upload finishes with its exact 256-KiB content; another
accepts a further chunk and cancels while the old published content/version
remain intact. Shared Documents survive removal of an unshared subtree. This
tests the saved attachments and public operations rather than inferring
persistence from type checking alone.

The explicit cleanup result works across finalization. Forum's nested deletion
finishes after eighteen budget-one calls, with the final call returning one work
unit and `pending=false`. Knowledge base's tested subtree takes twenty-six units.
Budget-zero checks preserve counters. These are engine turns, not equal-cost
instruction slices. Ordinary updates can also advance their existing automatic
cleanup budget; a rejected business operation need not preserve every allocator
byte when unrelated retirement progresses.

The default Principal codec works through ordinary SDK dependencies. Existing
standalone app lockfiles may need the newly enabled dependency edge; `--locked`
correctly rejects an outdated lockfile. The Reservations author updated only that
app edge, preserving package versions and sources. A knowledge-base host-runner
`vec![10]` inference error was corrected to `u64`; its failed attempt and server
cleanup were preserved. Neither required an SDK workaround.

All owned small-test servers were reaped. Instruction samples retain their own
boundaries: Forum's maintenance interval excludes transport/guard/DTO work, DAO
has eighteen checked query samples, and the other small checks do not establish
new matched instruction improvements. The full collection gate supplies the
separate performance evidence.

## Capacity comparison boundary

The large runs keep the original populated workloads and compare the complete
pre-fix SDK with the final SDK. They do not isolate Object sizing from all other
fixes. Tracker's original workload has no explicit reclaim call; ordinary update
maintenance and its original scheduler ticks remain.

Knowledge base has nine measured cleanup calls: three samples at each of three
population checkpoints. Previously each ran inside an ordinary update scope,
allowing automatic eight plus explicit sixty-four turns. The new dedicated
operation permits at most sixty-four turns and reports finalized completion.
The large runner still makes one call per sample, so termination is unchanged,
but up to seventy-two fewer implicit turns can affect checkpoint retirement.
Any capacity result must retain that difference instead of attributing every
byte solely to Object sizing.

Allocated block bytes overlap backing capacities. Retained/stable high water,
reusable free space and descriptor-page high water are distinct from live payload
size or an upgrade's transient peak. The generic durable Engine/Job still stages
source and target graphs and alias/ledger bookkeeping; this work does not replace
that machinery or establish a recurring leak.

## Matched Tracker 100k result

The populated workload passed 1,125 successful updates, 145 queries and nine
expected rejections, including populated conversion and repeated KEEP. The
normalized workload, 1,050 seed batches, checkpoint counts and 81 sampled operation
requests/results match the original. The primary dataset contains 100,009 issues;
seven separate behavior issues give 100,016 total at conversion. These are two
fresh deployments of their respective SDK formats, not a kernel-format migration.

| Counter | Original SDK V1 → V2 | Final SDK V1 → V2 |
| --- | ---: | ---: |
| Retained exposed bytes | 250,741,248 → 656,736,768 | 184,123,904 → 522,453,504 |
| Stable capacity bytes | 92,078,080 → 92,078,080 | 92,078,080 → 92,078,080 |
| Allocated block bytes | 333,636,864 → 359,365,888 | 267,076,864 → 292,805,888 |
| Descriptor pages | 1,580 → 3,150 | 1,580 → 3,150 |
| Live resources | 101,101 → 101,101 | 101,101 → 101,101 |
| Retired resources | 0 → 0 | 0 → 0 |
| Wasm linear bytes | 267,583,488 → 673,579,008 | 200,933,376 → 539,295,744 |

Final allocated bytes are **66,560,000 lower in both phases**. Retained exposure
is 26.57% lower before conversion and 20.45% lower afterward. The conversion
still grows retained exposure by 338,329,600 bytes and allocated bytes by
25,729,024; unchanged descriptor-page growth and temporary graph staging remain.
This result does not imply that conversion is free or backing capacity shrinks.

Three-sample 100k medians for issue hits/misses and activity pages are unchanged.
Cross-project move uses 4.28% fewer sampled instructions and open-issue pages
3.10% fewer; permission-failure adds five instructions. These are metered root
scope intervals, excluding transport and guards, on this full-SDK/app workload.
They do not isolate individual implementation changes or measure conversion
instructions. Full checkpoints, counters, request proofs and measured operations
are retained in the [results](../../archive/artifacts/2026-10-17-trial-fixes/apps/large/issue_tracker-results.json)
and [comparison](../../archive/artifacts/2026-10-17-trial-fixes/apps/large/issue_tracker-comparison.json).
The owned server was reaped and temporary state removed before KB's large run.

One positive result outside that 100k timing summary matters: **10k create median
increases 5.4439%**, from 2,891,068 to 3,048,454 instructions. Its three paired
samples are `[2,891,068, 3,155,480, 2,837,184]` →
`[3,048,454, 3,153,633, 2,831,579]`: one increases, two decrease. These are
different stateful mutations, not exact repetitions of one restored call. The
increase belongs to this trace; an allocation/address charge shift remains a
hypothesis without a causal trace. The complete 100k issue-seed total decreases
0.9152%. Capacity benefits and aggregate instruction benefits do not erase the
positive operation sample.

## Matched knowledge-base 100k result

The original business dataset and 100,009 exact Blob identity/content/metadata
oracle passed after conversion; editor grants and logical counts also matched.
The same installation ingress completed after 120 driven scheduler ticks with
unchanged IC budgets. That is successful public polling of one operation, not
120 separate upgrades or proof of an unlimited installation budget.

| Counter | Original SDK V1 → V2 | Final SDK V1 → V2 |
| --- | ---: | ---: |
| Retained exposed bytes | 150,290,944 → 422,003,200 | 150,290,944 → 422,003,200 |
| Stable capacity bytes | 653,656,064 → 972,816,384 | 653,656,064 → 869,203,968 |
| Allocated block bytes | 793,687,296 → 921,365,504 | 793,699,584 → 818,956,288 |
| Descriptor pages | 3,184 → 4,789 | 3,184 → 4,789 |
| Live resources | 203,588 → 203,322 | 203,609 → 203,322 |
| Retired resources | 176 → 0 | 155 → 0 |
| Wasm linear bytes | 167,116,800 → 438,829,056 | 167,116,800 → 438,829,056 |

After conversion, allocated bytes are **102,409,216 lower** and stable capacity
is **103,612,416 lower**; retained exposure is unchanged. Before conversion,
allocated bytes are 12,288 higher, with twenty-one more live and twenty-one fewer
retired resources. The nine changed cleanup scopes above prevent assigning all
these checkpoint differences solely to Object sizing. Final live resources,
retired resources and descriptor counts match the original.

The 10,100 seed batches use 1.0494% fewer sampled instructions overall. At 100k,
insert, grow and share medians improve by 5.97%, 4.85% and 7.35%, respectively.
The largest positive median is rejected path collision: **1,988,969 → 2,071,746
(+4.1618%)**. Its paired samples are `[869,792, 1,988,969, 2,081,969]` →
`[869,250, 2,071,746, 2,154,490]`. Prefix-page median increases 0.4185%; other
positive medians across checkpoints are small. These domain-scope samples include
ordinary automatic maintenance and can inherit different queues from the nine
cleanup calls. Dedicated cleanup timing is incomparable with the former hidden
prepass. No cold-region cause or exclusive kernel cost is established here.

The [large results](../../archive/artifacts/2026-10-17-trial-fixes/apps/large/knowledge_base-results.json)
retain source/artifact proofs, operation sample arrays, limits and server cleanup;
the [counter comparison](../../archive/artifacts/2026-10-17-trial-fixes/apps/large/knowledge_base-counter-comparison.json)
retains both capacity phases and the cleanup boundary. The owned server was
reaped and temporary state removed. Full app sources, native runners and build
outputs remain intentionally gitignored; these curated receipts preserve the
recorded results rather than packaging complete application reproductions.

The [independent IC review](../2026-10-17-trial-fixes/ic-runtime/app-followup-review.md)
records its inspected evidence and qualification boundary. The app traces and
the thirteen-family collection gate have different payloads, histories and
counter boundaries. The collection gate's small residual bound must not be
generalized to every application call.
