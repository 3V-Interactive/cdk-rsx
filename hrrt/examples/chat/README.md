# Heap Chat experiment

This is the original sharded Chat workload on ordinary Rust heap state and the
shared HRRT Rechain/Reactor/Takt machinery. Upgrades are unsupported and discard
state; reinstall initializes fresh peers, delivery cursors, messages, receipts
and workflows. Restart recovery is not qualified. Public application actor APIs
use bounded Wire; internal shard traffic and canonical payloads use Wire with no
old Candid reader. The current Wire heavy qualification covers Fourcans8 only,
not this Chat workload.

The source `send.takt.json` is copied byte-for-byte and generates the executable
graph. Inputs, routing, membership checks, body limits, sender copies, nonce
conflicts, workflow admission, metrics and wire DTOs keep the original behavior.
Channel histories retain exactly 3,000 messages; each user's received/sent history
retains exactly 300. Eviction removes that message's receipt, so the source's
bounded nonce replay window remains unchanged. Message sequence numbers start at
1. Rechain's benchmark chain remains `record:false`, as in the original Rust Chat
root; canonical Wire action bytes/block hashing are tested independently with recording
on against that Rust action representation.

The source Rust action representation already differs from Motoko's recorded
actions: Rust uses `u64` for `now`/`timestamp` and tuple population entries, while
Motoko uses `Int` and named population records. This port preserves the Rust
representation. The matched unrecorded workload does not exercise that difference;
the recording test establishes Rust parity only. Correcting recorded Chat parity
belongs to the main RRT implementation before qualifying a recorded Motoko match.

The reducer owns ordinary HashMaps and bounded VecDeque histories. Read-only
selectors bind once to that reducer. Only dispatch-authorized commit methods
mutate business state. Message bodies share immutable Rc allocations through
workflow transitions, local dispatch and retained messages. Saved Reactor
requests retain their exact argument bytes and response addresses. A logical
60-second task timeout leaves unresolved work blocked until its original response
arrives or explicit reconciliation supplies evidence.

Workflow payload sizes preserve the original Rust admission framing without
encoding: Request is 255 bytes plus body/error contents; Progress adds the
16-byte enum header; bounded errors count their UTF-8 contents. Native boundary
tests reject one byte below the complete size. The pure original `cdk-rsx-dcid`
crate is reused unchanged; it has no Store dependency.
The public failed-workflow text retains the source Rust `BoundedString(...)`
debug spelling, while its value is stored as an ordinary String.

Native tests cover original authorization/nonce/retention/population behavior,
local generated workflows, two-shard delivery through real Reactor batches,
repeated batch delivery, late success after task timeout, source Rust canonical
action bytes/block hash, complete byte limits, UTF-8 error truncation and result-query
authority/expiry. Native clocks/participants are controlled; a new Wire IC build, 64-canister workload and performance qualification have
not been run. Earlier Candid-phase Chat results are historical controls. Normal Rust allocation and drop remain part of complete-call measurement.

Root construction takes the same six installation arguments as the source:
owner, batch items, instruction budget, workflow concurrency, batch bytes and
callback units. `Root::new` additionally takes the host canister principal for
native tests. `wire-interface` emits the endpoint-derived interface. Public application types use bounded positional Wire contracts; internal Reactor
methods are raw Wire exports and are omitted from that public service.
