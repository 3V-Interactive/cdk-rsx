# Port architecture and acceptance

Sources are read-only sibling checkouts. This is a new Rust implementation of
their current behavior, not a binary memory migration from Motoko. Library
contracts start at V1; no obsolete prototype formats or adapters are retained.

| Owner | Rust destination | Preserved responsibility |
| --- | --- | --- |
| Reactor | `crates/cdk-rsx-reactor` | Fair shared scheduling, bounded work, physical callback permits, exact durable transport queues, contiguous acknowledgements, reader gates, subscriptions and fanout. |
| Rechain | `crates/cdk-rsx-rechain` | Typed reducer validation and commit, permanent canonical blocks, replay identity, shared chain runtime, bounded readers/cleanup and archive/certification support. |
| Takt | `crates/cdk-rsx-takt` | Typed durable executions/visits/attempts, absolute waits, retries and uncertainty, parallel work, events, recovery, retention, inspection and definition migration. |
| Workflow generator | `crates/cdk-rsx-takt-generator` | JSON format/schema/graph validation and statically typed generated Rust wiring, diagnostics and inspection metadata. |
| Canonical block codec | `crates/cdk-rsx-candidx` | Existing Rust CandidX implementation with source provenance and conformance tests; ordinary Reactor messaging still uses Candid. |

Rust services bind opaque module memory once. The actor root attaches their
handles and wires shared services. No bound view crosses an await: outgoing work
is prepared durably in a synchronous scope, the call carries owned values, and
its callback acquires a fresh scope to apply the exact result. Transient timers
and scheduling indexes are rebuilt from durable state after upgrade. Persistent
state never moves into ordinary heap collections as a shortcut.

The runtime may use fixed-width internal IDs with checked exhaustion. Wire
contracts and benchmark inputs must explicitly account for any difference from
Motoko's arbitrary-width integers. No truncation or wrap is permitted. Codec
limits are checked at admission; saved queues cannot silently discard committed
work because a storage optimization introduces a smaller capacity.

Rechain validation remains read-only and limited to each reducer's action, own
state and immutable configuration. Only dispatch can authorize its commit
callbacks. A typed chain identifies its action type. Cleanup cannot accept a
business action. Expected rejection precedes persistent mutation; actual IC
traps provide rollback across Store placements.

JSON remains authoritative. Generated code names typed Rust symbols, never a
runtime string registry. Memory contracts own carriers and error types. The
generator must fail clearly for any recipe whose execution machinery has not
yet been ported; accepting and ignoring it is a correctness bug. Such failures
are remaining port work, not completion of that feature.

## Qualification sequence

1. Inventory source semantics, examples, native/compiler/integration tests and
   exact benchmark provenance. Record RSX friction per lane.
2. Implement persistent libraries and source-derived native positive, rejection,
   retention, replay and recovery tests. Compile generated positive examples and
   negative type/graph cases. Native tests alone do not establish IC rollback.
3. Build actual wasm64 examples with canonical RSX tooling and metadata-derived
   Candid. Run PocketIC endpoints, cross-canister transport, authorization,
   upgrades with pending durable work, quiescence and trap recovery.
4. Port the existing larger Takt/Reactor workload and fkinchat application, using
   the original load generation and outcome reconciliation. Include their tests.
5. Run matched Motoko/Rust controls on one PocketIC release/configuration.
   Report graph visits, application endpoint messages and physical batches as
   different units; report offered load, measured completions, backlog and drain.
   Include instructions, cycles, memory and Wasm bytes with explicit boundaries.

Each implementation lane maintains an honest coverage table. Source test names
and fixtures are references until an equivalent Rust/native or PocketIC case has
actually passed. Improvements are accepted only when they preserve the behavior
under test and measurements support performance claims. SDK fixes need their own
regression tests and current documentation updates.

## Benchmark corrections discovered during research

The saved 6,512.22 endpoint-message/s result is a sixteen-canister arrival window
with growing backlog; full-drain throughput is 4,225.35/s. The eight-canister
results include different workloads and units. fkinchat uses eight subnets with
eight canisters each. Saved source runs used PocketIC 10; current RSX qualification
uses PocketIC 16. Their different execution and memory-metering configurations
make an unmatched comparison invalid. See [IC and benchmark research](ic-and-benchmarks.md).
