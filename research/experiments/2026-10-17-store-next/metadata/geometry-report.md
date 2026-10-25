# Map leaf geometry: rejected 3968-byte candidate

The selected production code keeps its original Map geometry. A measured candidate
reduced `TARGET_NODE_BYTES` from 4096 to 3968, leaving the existing branch budget
unchanged. It also advanced the prototype `MAP_SCHEMA` from 4 to 5 so a changed
compiled layout would not accept the old contract. All populations were built
fresh; no compatibility adapter or migration was added. The source change has
been rolled back. [Exact candidate patch](evidence/geometry3968.patch).

The hypothesis was that some leaf maxima unnecessarily block the cold stable
root's bounded fused read. Original fixed widths 111/112/200 require two backing
reads in the native probe, whereas 64/110/128 permit one. That is an access-path
observation, not a speed measurement. Map nodes use ordinary allocations; the
3968-byte private-pool bound is not itself a required Map leaf limit.

## Geometry and copy costs

The [complete calculations](evidence/geometry.json) include the original policy,
the measured 3968 candidate and an unmeasured 4032 allocation-budget idea.
Values below are per index node; slabs containing values are separate.

| Fixed key bytes | Leaf capacity, original → candidate | Leaf bytes, original → candidate | Allocation class, original → candidate | Branch capacity/bytes |
| ---: | ---: | ---: | ---: | ---: |
| 64 | 32 → 32 | 2480 → 2480 | 4096 → 4096 | 47 / 3918 |
| 110 | 32 → 32 | 3952 → 3952 | 4096 → 4096 | 30 / 3904 |
| 111 | 32 → 31 | 3984 → 3861 | 4096 → 4096 | 30 / 3934 |
| 112 | 32 → 31 | 4016 → 3892 | 4096 → 4096 | 30 / 3964 |
| 128 | 28 → 28 | 3968 → 3968 | 4096 → 4096 | 26 / 3860 |
| 200 | 19 → 18 | 4076 → 3864 | 8192 → 4096 | 17 / 3770 |

Reducing a capacity changes split points, occupancy, branch creation, traversal,
clear/rebalancing work and allocation placement. At 32 entries, the 111/112-byte
candidate needs a branch where the original fits one leaf. At larger populations,
changed geometry can alter height and the amount of index work.

The root's fused read uses the maximum of its compiled leaf and branch extents,
even for a compact sparse root. For width 111, the one-entry compact extent is
1032 bytes: the original two reads copy 64 + 1032 = 1096 bytes; the candidate
fused read copies 64 + max(3861,3934) = 3998 bytes. Width 112 similarly changes
1104 → 4028 copied bytes, and width 200 changes 1808 → 3928. These calculations
explain why a lower read count is insufficient evidence for promotion.

## Actual IC results

The baseline is the independently selected E2 cache-only artifact. Both sides
use the same typed SDK kernel probe, pinned nightly compiler, canonical build
pipeline, wasm64 profile and PocketIC 16 application subnet as the
[cache qualification](cache-report.md). Candidate [build receipts](evidence/artifacts-geometry3968/metadata.SHA256SUMS)
and [source inventory](evidence/source-geometry3968.json) pin the measured bytes.

| Artifact | Bytes | SHA256 |
| --- | ---: | --- |
| Cache-only baseline | 2,753,462 | `b7e7a61d8a9e8702fd0ecb4e1b6d0aea00ac997e2cb4c9484f7a4ab40dbf42f1` |
| 3968 geometry | 2,760,555 | `37d2f5e396b9813c87e2ee24f5af492ad685757847c52df64eef44792358ff81` |

There are 150 cases and 13 named operations × three repetitions per case:
5,850 matched calls per artifact. Repetitions share each freshly populated
canister, and mutation pairs restore the entries. The matrix covers both
placements, populations 1/9/32/256/4096, ten key profiles and two value sizes;
all return-value assertions passed. The native behavior probe also passes both
tests, including its 40 Map combinations and descriptor controls.

Of 5,850 matched operation samples, **363 increase, 2,761 decrease and 2,726 stay
equal**. The mixed outcome fails the requirement to preserve ordinary speed.

| Case | Baseline instructions | Candidate | Change |
| --- | ---: | ---: | ---: |
| 112-byte/u64 retained, 32 entries, clear32, repetition 2 | 469,220 | 1,556,411 | +231.702% |
| 111-byte/u64 retained, 32 entries, clear32, repetition 2 | 468,012 | 1,551,196 | +231.444% |
| 111-byte/u64 stable, 1 entry, get query | 193,115 | 198,313 | +2.692% |
| 112-byte/u64 stable, 1 entry, get query | 193,167 | 198,409 | +2.714% |
| 200-byte/u64 stable, 1 entry, get query | 201,513 | 205,544 | +2.000% |

For 111/112-byte u64 Maps at 4096 entries, clear32 is **31.4–37.4% slower** across
placements/repetitions. Stable get queries at that population improve about
29.7%, and some individual append calls avoid an original split and improve
about 68%; those individual calls are not an amortized insertion-speed claim.
For 200-byte keys at 4096 entries, stable get improves 23.9% but retained get
regresses 1.616%. Bounded clears for that key width improve in the sampled cases.

The memory wins are real and remain separate from the failed instruction gate:

| Case, before measured operations | Allocated bytes, baseline → candidate | Stable capacity, baseline → candidate |
| --- | ---: | ---: |
| 111/112-byte/u64 retained, 32 entries | 24,320 → 33,024 | unchanged |
| 111/112-byte/u64 retained, 4096 entries | 1,260,288 → 1,268,992 | unchanged |
| 200-byte/u64 stable, 32 entries | 49,152 → 36,864 | 1,376,256 → 1,376,256 |
| 200-byte/u64 stable, 4096 entries | 3,663,360 → 2,204,672 | 4,521,984 → 3,473,408 |

These are saved committed snapshots, not a measurement of transient peak
allocation inside a message. Retained-region tracking, stable copy costs and
changed topology/placement can all affect metered instructions. The experiment
does not isolate one mechanism as the cause of every increase.

## Evidence and decision

The original [candidate receipt](evidence/ic-geometry3968/results.json.gz) is
losslessly compressed. Exact [operation comparisons](evidence/comparison-geometry3968/operations.csv),
[memory differences](evidence/comparison-geometry3968/memory-deltas.json),
[summary](evidence/comparison-geometry3968/summary.json),
[build log](evidence/build-geometry3968.txt) and
[native probe](evidence/native-geometry3968.txt) are retained.

```sh
python3 compare.py evidence/ic-cache-actor/results.json.gz \
  evidence/ic-geometry3968/results.json.gz evidence/comparison-geometry3968 \
  --maps-only
```

Reject the candidate and preserve the original leaf/branch maxima. Do not
promote it to the conditional 100k-population gate after its ordinary-operation
screen has already failed. No 100k geometry result is claimed. A 4032 leaf budget
would avoid the 111/112 capacity changes but keep the 200-byte capacity change;
it was calculated, not built or measured, and is not an accepted alternative.

The IC peer reviewed the rejection and the distinction between copied bytes,
backing reads, committed capacity and metered instructions. A separate requested
Principal branch-policy gate uses this fixture but has its own source inventory,
artifacts and results; it does not change this geometry experiment's outcome.
