# Market token participant

Port of `takt/examples/fourcans/fungible_token`. This is the financial example,
separate from the throughput benchmark's synthetic work reducer.

The token has no fees. Its private balances reducer owns balances, allowances and
expiry indexes. Selectors expose read-only values. Every value-changing operation
passes through the shared Rechain dispatch boundary with mandatory transaction
metadata; a duplicate returns the original successful block before changed
balances or approvals are examined. Cleanup uses an unrecorded maintenance chain
and the shared Reactor scheduler. There is no second receipt cache.

`root/memory/v1.rs` attaches Reactor, Rechain, replay, balances and workflow memory.
Root wiring binds services once. Each distribution or sweep graph owns its frozen
snapshots in `workflows/<name>/memory/v1.rs`; its unchanged original JSON generates
the executable graph during the Rust build. Rules are pure. Operations receive
only selectors and dispatch and commit each local effect with its saved workflow
result in one Store scope.

All public amounts remain arbitrary Wire `Nat`. Stored account balances and allowances
are bounded to 256 bits, matching the original participant. Distribution inputs
may contain a larger amount within the workflow's payload limit: admission saves
it and the participant later returns `AmountTooLarge`, matching the source's
distinction between admission and execution. Sweeps read a balance and dispatch
its excess in the same synchronous node.

Progress: nine native Store tests pass, covering the reducer, replay and generated
distribution/sweep behavior. The source inspection API and shared workflow runtime
compile with them. Actual Wasm/PocketIC and the source's 17 financial test cases remain
required; see [coverage](../../research/financial-example-coverage.md). A native
test result must not be read as qualification of IC endpoints or upgrade timers.
