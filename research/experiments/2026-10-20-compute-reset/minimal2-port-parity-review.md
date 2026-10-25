# Scoped runtime port parity review

**No blocker found in the reviewed source/native checkpoint.** Takt is frozen at
`a23580ed`; Rechain production source is `d422a090` plus `41fb33cb`, with evidence
at `ae308ab0`. Comparison uses the exact `f627e1f5` control source `23b38be1`.
The [review receipt](minimal2-port-parity-review.json) pins the inspected source,
logs and limits. No reviewer build or additional execution was performed.

Every Takt engine function was compared across the port. Admission, preparation
before effect publication, original retry identities, deadlines, uncertainty,
logical/physical accounting, event authentication and completion ordering remain
the same. The reviewed changes replace storage carriers and introduce scoped
access/error propagation. Extending the ready queue from a drained transient
queue preserves its FIFO order.

State, Execution, Node and Task retain all baseline fields. The shared Runtime
keeps pending/logical/physical counts, all seven cumulative metrics and tracing
defaults in retained memory. Permits, leases, coordinated bindings, Coordinator
bindings and readiness indexes remain transient as in the baseline. Reactor
retains original addressed event/completion data.

Initial request capture copies Global bytes into retained storage once, before
publication. PreparedRequest and retry tickets share the saved retained Rc;
transport consumes its original route, arguments and expiry. Execution/node,
result and history clones preserve Rc sharing. The sized `Rc<Vec<T>>` carrier
adds an explicit Vec header without introducing a deep copy on each transition.
Bind-once services borrow the existing frame, including definition service views.
Native/handler callback paths open a fresh frame after polling/awaiting. The
existing handler contract requires invoking its reply sink from the future,
after construction. Private inner Cells retain their counted frame loans.

The [Takt packet](../2026-10-20-minimal-runtime/prototype/crates/srrt-takt/src/memory/binding-evidence/receipt.json)
independently verifies all 512 source pins against the frozen commit and
recomputes guard digest `90d3e1dd`. Logs confirm 52 native tests, six focused state
checks and two intended compiler rejections. No baseline test names were removed
from the inspected suites. A new native service-rebind test preserves terminal
results, metrics and tracing; it is not an IC upgrade test.

Rechain keeps history/block/hash/byte accounting and the replay expiry index.
Replacing the replay HashMap with an ordered retained map changes no inspected
lookup or expiry ordering. Dispatch still prepares and rejects before mutation,
then publishes history, commits reducers through private authority, updates the
tip and notifies listeners synchronously. Post-mutation failures trap for IC
rollback. The separated identity function preserves fingerprint framing and the
24-hour creation-time window. Binding verifies saved immutable configuration;
cleanup retains demand scheduling and retry/backoff behavior.

The [Rechain/schema packet](../2026-10-20-minimal-upgrades/reactor-schema/checks.json)
verifies all 60 selected pins at its evidence commit, resolving three fixture
symlinks to tracked Reactor source. Logs confirm 20 behavior tests, three negative
docs, six exact frame byte pairs, three priority golden bytes and optional Rc
identity. The pinned compiler hash matches, and the wasm64 release source check
passes. These selected pins do not claim an exhaustive build inventory.

The later application composition source `afe67614` also has no inspected blocker.
Its cold catalog lists the directory, four allocator roots and all 17 composed
module cells, with all 17 semantic contracts and allocator/module/graph policies.
Admission precedes reopening; publication follows service installation. Root and
Flows service views reuse one scope. Full drain checks admissions, all Takt counts
and Reactor queues/completions/publications/recipients/subscriptions. Old-code
shutdown detaches controllers and cleanup, clears runtime bindings/leases and
scheduler entries, then drops APP. This explicitly breaks the transient
Flows-to-driver-factory cycle. These are source findings, without a reviewer
build or application IC execution.

The later [Fourcans native packet](../2026-10-20-minimal-upgrades/fourcans-native/receipt.json)
at `0cda48a4` also verifies: all 579 source pins match `661ef1ec`, its sorted pin
digest recomputes, and the decompressed log contains 12 passing app tests.
The inspected root/Flows production files remain unchanged. The packet records
post-build pins and a content-fresh build; it explicitly does not claim a paired
whole-workspace before/after guard. Native graph, admission and rebind tests do
not execute the Wasm-only host startup or real callback cleanup paths.

This checkpoint does not qualify actual integrated application startup, ABI
admission, runtime callbacks/KEEP or Heavy16. The earlier
[nested-fixture IC result](newminimal2-upgrade-ic-review.md) applies to its own
frozen bundle. Full drain, old-code inventories, full-port lifecycle behavior and
matched complete-workload measurements remain integration gates.
