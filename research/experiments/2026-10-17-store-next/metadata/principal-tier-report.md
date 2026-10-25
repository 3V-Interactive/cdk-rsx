# Generic 17–32-byte branch tier: rejected

The broad branch 32 policy failed the ordinary Map screen, so the Principal lane
proposed a narrower generic tier: fixed widths 17 through 32 use branch limit 32;
widths at most 16 and above 32 retain limit 128. The byte budget still bounds actual
fanout. Principal advertises fixed width 30, Map schema advances 4→5, and leaves
keep their original geometry. This is a generic width policy, not a Principal
type special case.

The runtime files exactly match that lane's supplied hashes:

| Runtime file | SHA256 |
| --- | --- |
| Principal codec | `a231094869defb55a0a4d2cbcf3f8e32a3c3d99fcf6c45b77bc4f29d73eef24c` |
| Map | `b9aa7c7b27ce259233d18ef053b303bce0d5e284a180bf13b5d7b149a8ca25b7` |

[Exact patch](evidence/principal-tier.patch),
[candidate SDK inventory](evidence/source-principal-tier.json),
[baseline SDK inventory](evidence/source-tier-baseline.json), and
[shared extended fixture inventory](evidence/tier-fixture-source.json) preserve
the tested inputs. The selected E2 source stayed unchanged. All SDK tier edits
were restored after testing; this change commits research and probes only.

The previous fixed-key matrix lacked widths within this tier. Both artifacts
were therefore rebuilt from the same extended fixture through the canonical
builder, using the pinned compiler and checked wasm64 profile. Existing unrelated
wide-key cases were not blindly repeated.

| Artifact | Bytes | SHA256 |
| --- | ---: | --- |
| E2-only baseline, extended fixture | 3,632,762 | `81f31e9507c09c18025d3f7ba2ad06c8e80fe4e829a52c053693e8f6375eea0d` |
| Narrow tier, extended fixture | 3,632,788 | `5d0b10107470ee73b4a7123d1edb604dff9969b19e355169b457944c087d8785` |

[Baseline artifact manifest](evidence/artifacts-tier-baseline/metadata.SHA256SUMS)
and [candidate manifest](evidence/artifacts-principal-tier/metadata.SHA256SUMS).

## Boundary gate

PocketIC 16, application subnet. Six fixed key widths 16/17/30/32/33/64 exercise
both tier boundaries, an already-fixed 30-byte generic control, a 32-byte hash-sized
key and the restored wider policy. u64 values cover every width; 1024-byte values
add a second storage-size control for width 32. Both placements and populations
1/9/32/256/600/1024/4096 yield **98 cases per artifact**. The 600-entry population
was chosen to expose a changed tree-height boundary.

Each case uses one fresh populated canister and 13 operations × three repetitions,
for **3,822 matched operation samples** per artifact. Insert/remove and
clear/refill pairs restore entries. Every seed-count and result assertion passes.
The expanded native probe also passes its two tests, with 60 Map combinations,
descriptor cache controls, reopen, clear/refill, reclamation and stale handles.
No additional shared-target builds are needed from this lane.

**564 samples increase, 876 decrease and 2,382 are exactly equal.** Widths 16/33/64
are exactly equal for all 546 samples per width and all their memory snapshots.
The regressions are within the deliberately changed tier: 131 at width 17, 149 at
width 30, and 284 across the two value profiles at width 32.

| u64 case | Baseline instructions | Candidate | Change |
| --- | ---: | ---: | ---: |
| fixed 30, stable get query, 600 entries | 129,434 | 289,507 | +123.6715% |
| fixed 32, stable get query, 600 entries | 129,688 | 289,963 | +123.5851% |
| fixed 30, stable get query, 1024 entries | 138,495 | 296,340 | +113.9716% |
| fixed 17, retained get query, 600 entries | 193,853 | 276,214 | +42.4863% |
| fixed 30, retained get query, 600 entries | 199,131 | 282,213 | +41.7223% |
| fixed 17, retained clear32, 1024 entries, repetition 0 | 783,569 | 1,122,912 | +43.3074% |
| fixed 30, retained clear32, 1024 entries, repetition 0 | 971,917 | 1,309,765 | +34.7610% |

The get-query rows repeat identically three times. This directly demonstrates
that a narrow Principal-only result cannot qualify a generic fanout change.
Smaller stable roots can improve some cases—the best recorded sample improves
44.36%—but the broader operating range fails the speed requirement. The
measurements are metered IC body instructions; no wall-time or mainnet claim is
made. Topology, placement, copying and IC tracking can all affect these costs;
the screen does not isolate every contribution.

Saved memory differences total 176 metric/phase rows, solely allocated bytes and
blocks for widths 17/30/32. All backing capacities and logical extents remain
equal. Before operations, u64 width 30/32 Maps at 600 entries grow 118,528→120,576
allocated bytes; at 1024 entries, 185,088→189,184; at 4096 entries,
701,184→705,280. Width 17 at 4096 grows 692,992→705,280. At 256 entries, tier
cases instead save 2048 bytes. Wide
values show the same index-allocation deltas. These are committed snapshots,
not transient peak-allocation measurements.

## Decision and reproduction

Reject the tier and do not promote it to a 100k screen. Original Map schema 4 and
branch policy remain in the selected source. The parent's separate follow-up
uses Principal object width without enabling the canonical fixed-key capability;
it is not this rejected tier and requires no geometry selection from this lane.

The original [baseline result bytes](evidence/ic-tier-baseline/results.json.gz)
and [candidate bytes](evidence/ic-principal-tier/results.json.gz) are losslessly
compressed. See all [operation deltas](evidence/comparison-principal-tier/operations.csv),
[memory differences](evidence/comparison-principal-tier/memory-deltas.json),
[summary](evidence/comparison-principal-tier/summary.json),
[native behavior](evidence/native-principal-tier.txt), and
[candidate build](evidence/build-principal-tier.txt).

```sh
python3 compare.py evidence/ic-tier-baseline/results.json.gz \
  evidence/ic-principal-tier/results.json.gz \
  evidence/comparison-principal-tier --maps-only
```

The preserved PocketIC example's `tier` mode reproduces the 98-case sequence.
The fixture and both artifacts are frozen; parent integration owns all further
combined compilation and performance qualification.
