# Matched application workloads on wasm32 and wasm64

Build the existing typed application fixture twice from one frozen SDK and
benchmark source, using the canonical `CDK_RSX_WASM_TARGET` selector. RSX
retained, stable and ordinary-heap controls use the selected target; upstream
stable structures remain wasm32. Do not alter business rules, insertion order,
public argument types, independent state oracle or the 32 distinct inputs in
each distributed trace. The upstream original/observed hashes must match across
the two campaigns.

The shared SDK source includes runtime commit `5d673a2`, target profile commits
`2a22ca7`/`e2dfba7`, transformer `1d9e1b2` and canonical build selection
`4554f5e` (some appear as equivalent cherry-picks in this branch). Only benchmark
target selection, labels and validation change here. All original and observed
artifacts are built through the same tools and identified by content hashes.

Run size 100 for original-versus-observed behavior identity, then the requested
100,000 accounts + 100,000 inventory + 10,000 receipts. Three trials repeat each
fixed input trace; they do not add input diversity. The primary distributed
means include all 32 distinct business calls after one untimed no-op. Record
whole generated-endpoint metered instructions and independent cycle debits, with
no state-dependent no-op subtraction. The complete affected-state model and
counter checks remain active for both widths.

This compares actual application call costs on the new SDK. It does not by
itself qualify wasm32 upgrades, large-address access or cross-target upgrades;
those belong to the runtime qualification lane. Main/stable capacities are
separate from live payload and ordinary-heap allocator headroom. Incompatible
retained layouts must not be reinterpreted when changing target.
