# Clock candidate independent result

Clock passes the matched performance gate against the fresh Round 4 control.
The [raw audit](clock-raw-audit.json) independently verifies all 1,648 indexed
shards, 44,252 execution rows, 999 archived source files and 24 artifact outputs,
with no failures, truncation or cycle residual. The
[compiled callback-role comparison](clock-matched-comparison.json) has no
unknown callbacks and no work or captured-configuration differences.

| Complete replicated measure | Fresh control | Clock | Delta |
| --- | ---: | ---: | ---: |
| Instructions | 81,740,424,932 | 81,001,697,612 | -738,727,320 (-0.90375%) |
| Included page instructions | 42,200,160,000 | 42,200,160,000 | 0 |
| Other instructions by subtraction | 39,540,264,932 | 38,801,537,612 | -738,727,320 |
| Cycles | 343,267,008,864 | 341,789,554,224 | -1,477,454,640 (-0.43041%) |
| Installed Wasm bytes | 3,659,917 | 3,659,811 | -106 |

The whole instruction reduction is in the timer executor's non-page remainder;
all other entry roles match exactly. Execution counts, calls, request/reply
bytes and other cycle components match, so the cycle reduction reconciles
exactly as twice the instruction reduction. The
[complete capture](clock-captured-api-availability.json) has no per-name System
API counters or instruction profiles. No removed `time` invocation count or
API-only saving is inferred from the total delta.

Exact work remains 19,200 workflows, 594,000 steps, 180,000 endpoint deliveries,
360,000 frames and 1,024 verified canonical blocks, with zero traps. Peer
bytes/calls remain 23,367,143/2,428; self bytes/calls remain 42,704/856.
Complete simulated time remains 29,400 ms. Root p50/p95/max remains
4,800/12,600/19,800 ms, workflow 4,800/11,400/18,600 ms and queue
600/600/1,200 ms. Grown heap remains 269,484,032 bytes; stable memory is zero.

The candidate source is `5802b666` / SDK `d0e53afc`. Installed Wasm is
`6bca071d32d73718a086d937b6e455e1dfb1071dd896989b37e7cd1c43025e85`.
[Source and recorded native gates](clock-source-review.json) pass; its
[canonical static review](clock-canonical-static-review.json) records unchanged
policies and an 80-byte smaller static/reset extent without inferring a page
gain. Actual IC lifecycle/callback qualification remains separate, and any
combined implementation requires a fresh complete measurement.
