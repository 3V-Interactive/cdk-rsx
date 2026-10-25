# Accepted bounded-affinity mutation gates

Fresh accepted production fixture Wasms completed **180 verified calls**: 10 identical logical cases × 6 variants × 3 restored trials. All three trials have identical body and inner counters. The expanded runner is byte-identical to the immutable experimental runner, and application/protocol source hashes match across baseline, pre-affinity and accepted builds.

Every body/inner pair reproduced the earlier isolated universal-affinity cohort after phase mapping, but accepted measurements were rerun against newly compiled bounded production Wasms. Build input manifests contain 252 unchanged source inputs.

| Case | Placement | Baseline body | Pre-affinity body | Accepted body | Accepted/pre-affinity | Accepted/baseline |
|---|---|---:|---:|---:|---:|---:|
| map-insert-offset-0 | retained | 1,214,082 | 1,216,036 | 1,216,036 | +0.00% | +0.16% |
| map-insert-offset-0 | stable | 1,374,175 | 1,376,079 | 1,376,079 | +0.00% | +0.14% |
| map-insert-offset-1 | retained | 790,640 | 791,571 | 791,571 | +0.00% | +0.12% |
| map-insert-offset-1 | stable | 876,006 | 876,917 | 876,917 | +0.00% | +0.10% |
| sequence-drained-reuse | retained | 198,228 | 361,259 | 357,941 | -0.92% | +80.57% |
| sequence-drained-reuse | stable | 359,643 | 522,407 | 519,278 | -0.60% | +44.39% |
| sequence-pop-offset-0 | retained | 190,554 | 270,815 | 270,815 | +0.00% | +42.12% |
| sequence-pop-offset-0 | stable | 352,524 | 352,780 | 352,780 | +0.00% | +0.07% |
| sequence-pop-offset-15 | retained | 367,344 | 361,783 | 361,773 | -0.00% | -1.52% |
| sequence-pop-offset-15 | stable | 367,895 | 522,873 | 522,863 | -0.00% | +42.12% |
| sequence-push-offset-0 | retained | 350,530 | 350,856 | 350,856 | +0.00% | +0.09% |
| sequence-push-offset-0 | stable | 512,422 | 512,738 | 512,738 | +0.00% | +0.06% |
| sequence-push-offset-144 | retained | 360,862 | 364,394 | 369,770 | +1.48% | +2.47% |
| sequence-push-offset-144 | stable | 523,718 | 525,043 | 531,754 | +1.28% | +1.53% |
| sequence-push-offset-16 | retained | 360,862 | 364,217 | 360,899 | -0.91% | +0.01% |
| sequence-push-offset-16 | stable | 523,718 | 524,949 | 521,820 | -0.60% | -0.36% |
| sequence-push-offset-176 | retained | 363,092 | 699,786 | 360,899 | -48.43% | -0.60% |
| sequence-push-offset-176 | stable | 521,665 | 532,846 | 521,820 | -2.07% | +0.03% |
| sequence-rotate32 | retained | 663,852 | 655,822 | 652,494 | -0.51% | -1.71% |
| sequence-rotate32 | stable | 812,868 | 804,823 | 801,684 | -0.39% | -1.38% |

Positive measured backing-growth calls:

| Variant | Starting sequence length | Case | Live-byte increase | Wasm/stable capacity delta |
|---|---:|---|---:|---|
| baseline-retained | 400 | sequence-push-offset-144 | +512 | 0 / 0 |
| baseline-retained | 272 | sequence-push-offset-16 | +512 | 0 / 0 |
| baseline-retained | 432 | sequence-push-offset-176 | +512 | 0 / 0 |
| baseline-stable | 400 | sequence-push-offset-144 | +512 | 0 / 0 |
| baseline-stable | 272 | sequence-push-offset-16 | +512 | 0 / 0 |
| baseline-stable | 432 | sequence-push-offset-176 | +512 | 0 / 0 |
| pre-affinity-retained | 432 | sequence-push-offset-176 | +4,096 | 0 / 0 |
| pre-affinity-stable | 432 | sequence-push-offset-176 | +4,096 | 0 / 0 |
| accepted-retained | 400 | sequence-push-offset-144 | +4,096 | 0 / 0 |
| accepted-stable | 400 | sequence-push-offset-144 | +4,096 | 0 / 0 |

Accepted uses new pooled backing at length 400→401; pre-affinity does so at 432→433. The union includes both cases and replays each on all binaries. Do not ratio independently chosen allocation boundaries as though they were identical input. Every selected call leaves IC committed Wasm/stable capacities unchanged: these measurements qualify positive backing allocation, not an IC memory-growth call or universal worst case.

Drained-reuse and cold-pop regressions against baseline remain. Accepted drained reuse is 357,941 versus baseline 198,228 instructions retained (+80.57%), and 519,278 versus 359,643 stable (+44.39%). The accepted placement reduces these costs by less than 1% against pre-affinity; it does not eliminate them.

Statistics are outside timing. Body includes normal root-scope acquisition/finalization; inner includes ordinary scoped service work. Candid and setup are excluded. The complete baseline Map and sequence are verified; each Map insertion then checks count/new key/eight sentinels, while sequence calls check every value. Live-byte totals are net committed allocation, not allocation-call traffic.

The runner rehashed exact input Wasms, config and executable after execution; the outer script rehashes every archived build artifact. Earlier reports and sources remain immutable.
