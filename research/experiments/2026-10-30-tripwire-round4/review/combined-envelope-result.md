# Clock plus safe envelope independent result

The combination passes the performance gate against the fresh Round 4 control.
The [full raw audit](combined-envelope-raw-audit.json) verifies all 1,648 indexed
shards, 44,252 execution rows, 1,000 archived source files and 24 artifact
outputs, without failure or cycle residual. The
[matched callback-role comparison](combined-envelope-matched-comparison.json)
has no unknown callback, work or captured-configuration difference.

Complete instructions are 81,296,460,411, a reduction of 443,964,521
(-0.54314%). Included page I is 42,595,040,000 (+394,880,000), while the other
instruction remainder decreases by 838,844,521. Cycles are 327,753,559,822,
down 15,513,449,042 (-4.51935%). Peer bytes are 8,741,623, down 14,625,520;
calls remain 2,428. The cycle delta reconciles exactly with both instruction
and transmission changes.

The [direct comparison with safe compression](combined-envelope-vs-compression-comparison.json)
measures exactly the clock candidate's -738,727,320 non-page instructions and
-1,477,454,640 cycles, with equal pages, bytes and calls. This additivity is
observed for these complete runs, not assumed from source or extrapolated to
the workspace follow-up. Clock alone still has fewer instructions than this
combination; the combination has much lower cycles. The final tradeoff remains
visible in the [result table](result-table.md).

Exact work, all latency populations and metrics, 29,400 ms complete simulated
time, 269,484,032-byte grown heap, zero stable memory, self calls/bytes and reply
bytes match the fresh control. Installed Wasm is 3,674,148 bytes (+0.38883%),
hash `0e50d7a7b469c645ec07843823a33a8439bd320aa1dffe808ff0260f47942a2e`.

The [source composition](combined-envelope-source-review.json) passes at
`485c80a0` / SDK `d0e53afc`; [recorded native checks](combined-envelope-native-review.json)
pass 74 Reactor unit tests plus 5 docs, 44 Fourcans tests including the frozen
corpus, and callback compilation. One ignored test only prints the corpus.
[The complete capture](combined-envelope-captured-api-availability.json) has no
per-name API totals. Actual IC lifecycle/callback qualification remains separate,
and the receive-workspace candidate still needs its own full qualification.
