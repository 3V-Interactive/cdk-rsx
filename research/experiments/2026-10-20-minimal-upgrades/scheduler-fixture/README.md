# Scoped scheduler source fixture

This standalone fixture includes the actual Reactor scheduler, settings, Wire
and profiling sources. It does not mirror their algorithms. The source links
preserve Rust's nested-module resolution without changing the production files.

Seven native tests pass: three scheduler priority/coalescing tests, scheduler
shutdown, two Wire framing tests and a retained-counter driver completing 97
steps inside one existing actor frame. A subsequent frame can then mutate that
same module. Driver readiness receives ReadScope; step receives Scope. The
scheduler retains no scope and changes no fairness/budget/permit algorithm.

Run with the pinned environment and an exclusively leased target:

```sh
cargo test --manifest-path research/experiments/2026-10-20-minimal-upgrades/scheduler-fixture/Cargo.toml --offline --locked
```

The source slice also wires controller entry/callback boundaries in ic.rs.
The standalone fixture does not compile the controller against transport: that
requires the concurrent Reactor state port. Actual callbacks, cancellation,
failed calls, IC upgrades and Heavy16 remain integration gates. Source fixtures
use symbolic module ABI tags only to isolate lifetime behavior.
