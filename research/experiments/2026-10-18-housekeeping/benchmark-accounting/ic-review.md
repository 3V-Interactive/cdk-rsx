# Independent IC/accounting review

The read-only IC reviewer cleared frozen `c805377`'s observer boundaries,
population and bounded-case replay, and selected-target admission. Its independent
result audit passed all three broad packets:

- 100-record wasm64 catalog: 1,024 cases / 1,026 measured updates.
- 100,000-record wasm64 Map: 184 cases / 1,350 measured updates.
- 100-record wasm32 Map: 184 cases / 184 measured updates.

The audit rehashed all 542 frozen inputs for each packet and the actual original
and observed Wasms; verified original function-body preservation and shard/sample
identity; checked every observer sum/count/no-op interval and memory chain; and
recomputed all 1,392 instruction summary rows and 27,984 memory summary rows.
All 1,180 replayed steps had matching measured body/inner counters. The intentional
target mismatch produced zero samples/artifacts and confirmed process cleanup.

The observer measures the original synchronous generated endpoint through return,
including a small observer/precharged-block cost. It excludes scheduler-only
round accounting. It does not combine later asynchronous callbacks, expose CPU
instructions, or convert cycle debits into instructions. Only recorded one-trial
encoded-family configurations are qualified here.

Original/observed equality at size100 is established by the frozen runner's
assertions and committed identity flags; duplicate original values are not kept
in the raw archive. The 100k cases have `original_observed_identity=false` and use
separate diagnostic replay equality, not a second original-artifact campaign.

Two presentation limitations in these frozen packets were identified: their
`samples.csv` exports only body/inner components even though raw JSON and
`summary.csv` contain complete endpoint/no-op/cycle totals; actual target is
recorded/proven in artifact metadata but is not prominent in the rendered table.
The follow-up host-only reporter correction applies to future output. These
historical receipts are unchanged.

The focused retained32 four-way audit also passed: all 313 frozen inputs, two
fresh Wasms and server hashes were rechecked; 17 isolated points, 128 consecutive
updates and 96 raw diagnostic outcomes, keys, timestamps and cycle debits were
independently recomputed. Three KEEP transitions preserve the latest sentinel,
finish with the expected 101 entries, and allow fresh writes. The business V2
Wasm has a different hash. This is one retained32 control at size100 with
`instruction_observer=false`: it qualifies the changed raw32 ABI and lifecycle,
without claiming new complete-wrapper instruction measurements.

The reviewer also approved the host-only `8ca2637` projection fix: per-trial
whole/no-op/cycle columns use exact raw values, normalization uses validated
positive work/message counts, and target labels use actual artifact metadata.
No measurement path or archived receipt changed. The 21 reporter and 27 merger
tests passed after that correction.
