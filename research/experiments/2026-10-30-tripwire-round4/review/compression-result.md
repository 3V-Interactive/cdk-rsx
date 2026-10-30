# Safe compression independent result

The standalone safe LZ4 envelope fails the lower-instruction selection gate,
while saving cycles. Its [full raw audit](compression-raw-audit.json) passes all
1,648 indexed shards, 44,252 rows, 1,000 archived source files and 24 artifact
outputs with no failure or cycle residual. The
[matched comparison](compression-matched-comparison.json) has no work,
configuration or unknown-callback difference.

Complete instructions increase by 294,762,799 (+0.36061%) to 82,035,187,731.
Included page instructions increase by 394,880,000 to 42,595,040,000; the other
instruction remainder decreases by 100,117,201. Cycles decrease by
14,035,994,402 (-4.08894%) to 329,231,014,462. Charged peer bytes decrease by
14,625,520 to 8,741,623, with the same 2,428 calls. The cycle change reconciles
exactly as twice the instruction change plus 1,000 times the byte change.

Receive adds 352,000,000 page I and timer execution adds 42,880,000; a -160,000
ingress change and +160,000 transport-reply change cancel. The
[address review](compression-page-layout-review.json) finds no new stack,
hot-control or static-region charge. Receive adds 85,600,000 I on the fixed
Store-root/shared-provider region 32 and 266,400,000 I on dynamic shared pool
addresses. Runtime transient and Nyxus retained allocations share that pool;
the trace does not identify their objects or dynamic owners.

The [paired review](compression-page-paired-review.json) matches all 2,428
receives and 856 timers by their recorded receiver and logical request identity,
with equal times/outcomes. Receive accessed/dirty-count deltas are 0/0 in 1,026
entries, +1/+1 in 692, +2/+2 in 609, +3/+3 in 79, +4/+4 in 15 and -1/-1 in 7.
Thus a fixed extra page for every receive is not supported. Region 32 is newly
touched in 535 receives and never removed. No added region below 32 occurs in
either paired role. A receive-allocation experiment is reasonable; producer
zeroing or a stack table is not established as the dominant cause.

Exact work, all latency samples and percentiles, 29,400 ms simulated completion,
269,484,032-byte grown heap, zero stable memory, self calls/bytes and reply bytes
match the fresh control. Installed Wasm is 3,674,373 bytes (+0.39498%), hash
`4d1362adfc123e7fafe8cca29b387e5a947ab76efa23e2c2a80ba6f20f552e82`.
[Source/native review](compression-source-review.json) passes at `82128a67` /
SDK `d0e53afc`. The [capture availability check](compression-captured-api-availability.json)
has no per-name API totals. Native corpus ratios and timings are not substituted
for this actual IC result.
