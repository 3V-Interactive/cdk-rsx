# SetSketch arithmetic reuse

Selected in `7b8132a1`: matching register prefixes reuse their exact accumulated
arithmetic; likelihood evaluation avoids redundant endpoint work and stops at an
unchanging finite bound. Storage, hashing and estimator meaning stay unchanged.
The change adds no table, allocation or provider read.

| Complete-call scenario | Before | After | Change |
| --- | ---: | ---: | ---: |
| Minima papers, scalar joint | 1,268,381 | 1,263,169 | −0.41% |
| Small forum, related categories | 4,845,850 | 4,700,181 | −3.01% |
| Small forum, reading/engagement session | 8,285,325 | 8,148,292 | −1.65% |

The 596-row family table preserves all `(suite,label)` pairs:
**1 cheaper, 595 exact instruction ties, 0 regressions** across 19,072 measured
guest calls per arm. There are 580 distinct labels and 16 intentional aliases
between lanes. Recorded heap fees/access/dirty fields and all 32 provider-IO
series match. The 26 recovery checks and
qualification retain their own denominators.

This is `PRIMARY_RECOVERY_D34`: 48 origin captures are explicitly not run, while
their guest calls, resets and work before later primary rows remain. Policy
proof transfers through 65 exact shared source inputs and compiler/feature
closure; it is not a fresh direct metadata probe for every family. Raw source
archives remain local, and the original live-source checker is not rerun.

The Small forum deltas show 2 cheaper and 105 tied scenarios,
with exact responses, physical calls and all 21 recovery checks. Its
qualification binds the approved host adapter and
the actual application compiler-policy proof. Native coverage is 433 Minima
tests passing, with one ignored test. The separate actual-Wasm bit check
preserves five float bit patterns and three counts for scalar and batched equal,
overlapping, disjoint and subset audiences at M256. Multi-page M2053 coverage is
native-only. Same-artifact KEEP does not qualify baseline-to-C upgrades; the
source policy changes even though the collection payload layout does not.

RRT reuse binds the unchanged Heavy16 guests to the current
dependency closure; Minima and graph crates are unreachable there. These are
control results, not an RRT speedup. Receipt hashes and the
independent packet review retain data provenance
without copying SDK snapshots or large traces.

Instructions already include fees. Separate ordinary-trace fees cover heap;
unavailable stable/dirty fields remain unavailable. These overlapping scenarios
are not summed into application throughput. The combined Large forum comparison
is reported separately by the [parent study](../../README.md).
