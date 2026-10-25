# Collection crate split: mutation gates

84 verified IC calls; three identical restored trials for every binary/case. The exact accepted runner discovers gates across both before/after binaries and both placements, then replays the union of logical prefixes on all four.

Body intervals include scoped root/service access and finalization. Inner intervals include the service method. Candid decoding, response encoding, statistics, and verification are outside the measured intervals. These are instruction counters, not billed message totals or wall-clock latency.

| Placement | Same logical gate | Before body | After body | Change | Inner delta |
|---|---|---:|---:|---:|---:|
| retained | map-insert-offset-0 | 1,216,036 | 1,215,575 | -0.038% | -461 |
| retained | map-insert-offset-1 | 791,571 | 791,257 | -0.040% | -314 |
| retained | sequence-drained-reuse | 357,941 | 357,941 | +0.000% | +0 |
| retained | sequence-pop-offset-0 | 270,815 | 270,815 | +0.000% | +0 |
| retained | sequence-push-offset-0 | 350,856 | 350,856 | +0.000% | +0 |
| retained | sequence-push-offset-144 | 369,770 | 369,770 | +0.000% | +0 |
| retained | sequence-rotate32 | 652,494 | 652,494 | +0.000% | +0 |
| stable | map-insert-offset-0 | 1,376,079 | 1,375,618 | -0.034% | -461 |
| stable | map-insert-offset-1 | 876,917 | 876,603 | -0.036% | -314 |
| stable | sequence-drained-reuse | 519,278 | 519,278 | +0.000% | +0 |
| stable | sequence-pop-offset-0 | 352,780 | 352,780 | +0.000% | +0 |
| stable | sequence-push-offset-0 | 512,738 | 512,738 | +0.000% | +0 |
| stable | sequence-push-offset-144 | 531,754 | 531,754 | +0.000% | +0 |
| stable | sequence-rotate32 | 801,684 | 801,684 | +0.000% | +0 |

| Placement | Same logical gate | Before live-byte delta | After live-byte delta | Before capacity delta | After capacity delta |
|---|---|---:|---:|---:|---:|
| retained | map-insert-offset-0 | +1,280 | +1,280 | +0 | +0 |
| retained | map-insert-offset-1 | +0 | +0 | +0 | +0 |
| retained | sequence-drained-reuse | +0 | +0 | +0 | +0 |
| retained | sequence-pop-offset-0 | +0 | +0 | +0 | +0 |
| retained | sequence-push-offset-0 | +0 | +0 | +0 | +0 |
| retained | sequence-push-offset-144 | +4,096 | +4,096 | +0 | +0 |
| retained | sequence-rotate32 | +0 | +0 | +0 | +0 |
| stable | map-insert-offset-0 | +1,280 | +1,280 | +0 | +0 |
| stable | map-insert-offset-1 | +0 | +0 | +0 | +0 |
| stable | sequence-drained-reuse | +0 | +0 | +0 | +0 |
| stable | sequence-pop-offset-0 | +0 | +0 | +0 | +0 |
| stable | sequence-push-offset-0 | +0 | +0 | +0 | +0 |
| stable | sequence-push-offset-144 | +4,096 | +4,096 | +0 | +0 |
| stable | sequence-rotate32 | +0 | +0 | +0 | +0 |

Live bytes are net allocator state, not allocation traffic. An unchanged live-byte total does not establish that no allocation occurred. Positive pooled backing allocation is separate from IC memory capacity growth; the JSON retains the complete counters and both capacities. A Map live-growth gate does not prove a particular B-tree split. The full sequence is verified after every operation; Map mutation checks cardinality, the new entry, and eight spread existing keys after a full initial verification.

See `matched-app-source.json` for the import/dependency-only fixture parity proof, `runner-origin.json` for the immutable runner, and the enclosing baseline provenance for its source match to commit `dac7bd2`.
