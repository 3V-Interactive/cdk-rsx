# Common-route metadata independent result

Metadata passes the matched performance gate against the fresh Round 4 control.
The [raw audit](metadata-raw-audit.json) independently verifies all 1,648 indexed
shards, 44,252 execution rows, 999 archived source files and 24 artifact outputs,
with no failures, truncation or cycle residual. The
[callback-role comparison](metadata-matched-comparison.json) reports no unknown
callbacks, exact-work differences or captured-configuration differences.

| Complete replicated measure | Fresh control | Metadata | Delta |
| --- | ---: | ---: | ---: |
| Instructions | 81,740,424,932 | 81,705,476,854 | -34,948,078 (-0.04275%) |
| Included page instructions | 42,200,160,000 | 42,199,680,000 | -480,000 |
| Other instructions by subtraction | 39,540,264,932 | 39,505,796,854 | -34,468,078 |
| Cycles | 343,267,008,864 | 342,072,062,708 | -1,194,946,156 (-0.34811%) |
| Charged peer request bytes | 23,367,143 | 22,242,093 | -1,125,050 |
| Installed Wasm bytes | 3,659,917 | 3,663,917 | +4,000 (+0.10929%) |

The cycle change reconciles exactly as `2 * -34,948,078 + 1000 * -1,125,050`.
Other fixed cycle components match. Request-byte savings include the changed
batch representation; they are not inferred from route-frequency assumptions.
The [complete capture](metadata-captured-api-availability.json) contains no
instruction profiles or per-name API counters, so no API-only cost or append
invocation total is claimed.

The timer executor increases by 30,464,081 I (including +640,000 page I), while
`reactor_receive` decreases by 66,051,405 I (including -1,760,000 page I).
Transport replies increase by 639,280 I (including +640,000 page I), and timer
replies decrease by 34 I. Other roles match. These are physical-entry totals,
not isolated encoder, decoder or route-copy measurements. They explain why
standalone byte and cycle savings cannot predict a combined LZ4 result.

Exact work, 2,428 peer calls, 856 self calls, self request bytes, reply bytes,
all reported latency percentiles and maxima, 29,400 ms complete simulated time,
269,484,032-byte grown heap and zero stable memory match the fresh control.
The exact work remains 19,200 workflows, 594,000 steps, 180,000 endpoint
deliveries, 360,000 frames and 1,024 verified canonical blocks, with zero traps.

Candidate source is `3f71c504` / SDK `d0e53afc`. Installed Wasm is
`2eec675b0d172033928d63610c6c6ada36449549fb4573e1d48107e36c6dc076`.
[Frozen source and recorded native gates](metadata-final-source-review.json)
pass. This is a fresh-install peer contract, and actual IC lifecycle/callback
qualification remains separate. Any combined implementation needs its own
complete measurement; standalone deltas must not be added.
