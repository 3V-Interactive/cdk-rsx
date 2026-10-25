# Expanded gate comparison

180 verified calls: 10 identical logical cases × 6 variants × 3 restored trials.
Baseline, current-final and affinity use byte-identical application/protocol sources.
All cases use the union of discovered offsets; a label does not imply the same physical allocation event in every variant.

| Case | Placement | Baseline body | Current-final body | Affinity body | Affinity/current change |
|---|---|---:|---:|---:|---:|
| map-insert-offset-0 | retained | 1,214,082 | 1,216,036 | 1,216,036 | +0.00% |
| map-insert-offset-0 | stable | 1,374,175 | 1,376,079 | 1,376,079 | +0.00% |
| map-insert-offset-1 | retained | 790,640 | 791,571 | 791,571 | +0.00% |
| map-insert-offset-1 | stable | 876,006 | 876,917 | 876,917 | +0.00% |
| sequence-drained-reuse | retained | 198,228 | 361,259 | 357,941 | -0.92% |
| sequence-drained-reuse | stable | 359,643 | 522,407 | 519,278 | -0.60% |
| sequence-pop-offset-0 | retained | 190,554 | 270,815 | 270,815 | +0.00% |
| sequence-pop-offset-0 | stable | 352,524 | 352,780 | 352,780 | +0.00% |
| sequence-pop-offset-15 | retained | 367,344 | 361,783 | 361,773 | -0.00% |
| sequence-pop-offset-15 | stable | 367,895 | 522,873 | 522,863 | -0.00% |
| sequence-push-offset-0 | retained | 350,530 | 350,856 | 350,856 | +0.00% |
| sequence-push-offset-0 | stable | 512,422 | 512,738 | 512,738 | +0.00% |
| sequence-push-offset-144 | retained | 360,862 | 364,394 | 369,770 | +1.48% |
| sequence-push-offset-144 | stable | 523,718 | 525,043 | 531,754 | +1.28% |
| sequence-push-offset-16 | retained | 360,862 | 364,217 | 360,899 | -0.91% |
| sequence-push-offset-16 | stable | 523,718 | 524,949 | 521,820 | -0.60% |
| sequence-push-offset-176 | retained | 363,092 | 699,786 | 360,899 | -48.43% |
| sequence-push-offset-176 | stable | 521,665 | 532,846 | 521,820 | -2.07% |
| sequence-rotate32 | retained | 663,852 | 655,822 | 652,494 | -0.51% |
| sequence-rotate32 | stable | 812,868 | 804,823 | 801,684 | -0.39% |

Positive measured sequence backing growth:

| Variant | Starting length | Operation | Live-byte delta | Wasm/stable capacity delta |
|---|---:|---|---:|---|
| baseline-retained | 400 | sequence-push-offset-144 | +512 | 0 / 0 |
| baseline-retained | 272 | sequence-push-offset-16 | +512 | 0 / 0 |
| baseline-retained | 432 | sequence-push-offset-176 | +512 | 0 / 0 |
| baseline-stable | 400 | sequence-push-offset-144 | +512 | 0 / 0 |
| baseline-stable | 272 | sequence-push-offset-16 | +512 | 0 / 0 |
| baseline-stable | 432 | sequence-push-offset-176 | +512 | 0 / 0 |
| current-final-retained | 432 | sequence-push-offset-176 | +4,096 | 0 / 0 |
| current-final-stable | 432 | sequence-push-offset-176 | +4,096 | 0 / 0 |
| affinity-retained | 400 | sequence-push-offset-144 | +4,096 | 0 / 0 |
| affinity-stable | 400 | sequence-push-offset-144 | +4,096 | 0 / 0 |

Current-final gains a new pooled backing block at sequence length 432; affinity does so at 400. These are different structural boundaries. Compare each exact logical case across all implementations; do not ratio their independently chosen growth calls as matched input.

All selected calls leave committed IC Wasm/stable memory capacities unchanged. The positive block-byte cases close the previously unmeasured pooled backing-growth path, but do not qualify an IC memory-growth call or a universal worst-case allocation.

The cold drained-reuse regression against baseline remains: affinity costs 357,941 versus baseline 198,228 instructions retained, and 519,278 versus 359,643 stable. The placement experiment improves current-final slightly there; it does not eliminate the gap.

Raw input Wasms, config and runner were rehashed by the runner after measurement. The outer script separately rehashes every archived build artifact. Source-build manifests and exact application parity are archived alongside this report.
