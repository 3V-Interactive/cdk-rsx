# Reactor, Rechain and Takt

Reactor, Rechain and Takt are separate crates in the
[CDK workspace](../cdk-rsx/Cargo.toml). They compose Nyxus memory through Store.
Use [conventions](../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) for memory/service authoring,
[engines](engines.md) for storage behavior and [upgrades](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md) for
admitted lifecycle boundaries.

| Library | Responsibility |
| --- | --- |
| [Reactor](../cdk-rsx/crates/cdk-rsx-reactor/README.md) | Durable ordered delivery, response addresses, fair scheduling and callback permits |
| [Store](../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#decide-and-apply-a-private-change) | Private memory, bound reducers, nested composition and local dispatch |
| [Rechain](../cdk-rsx/crates/cdk-rsx-rechain/README.md) | Recorded dispatch, history, replay identities, certification and archive primitives |
| [Takt](../cdk-rsx/crates/cdk-rsx-takt/README.md) | Workflow graphs, saved requests, coordination, uncertainty and call accounting |
| [Takt generator](../cdk-rsx/crates/cdk-rsx-takt-generator/README.md) | JSON validation, typed Rust generation and source maps |
| Takt derive | Compile-time progress payload metadata, reexported by Takt |
| [DCID](../cdk-rsx/crates/cdk-rsx-dcid/README.md) | Canonical principal/object identifier helpers |

Reactor owns the orchestration `Error` and `Result` types; Takt reexports them
for workflow APIs. Takt owns `PayloadSize`, which measures logical admission
size independently of serialization, allocation capacity and retained sharing.
Applications implement it for their workflow data and error types.

Workflow JSON owns generated code; handwritten versioned memory owns payloads.
See [Takt authoring](../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md) for generation, build registration,
compiler diagnostics and scaffolding. Crate-local native tests stay beside the
libraries. The [RRT benchmark](../benches/rrt/README.md) owns Heavy16's canister,
host workload, typed action verifier and build/run/audit tools. Its seven graphs
are under [canister/src/workflows](../benches/rrt/canister/src/workflows).
[Chat](../tests/canisters/rrt-chat/README.md),
[basic Rechain](../tests/canisters/rrt-rechain-basic/README.md) and lifecycle
probes are standalone test fixtures; generic host support belongs to
[tests/pocketic](../tests/pocketic/README.md).

## Choose a starting point

Start with `cdk-rsx new app --agent codex` for one private owner. Choose a
starter by the behavior you want to test first. You can add other components
to the same root. After changing dependencies, run `cdk-rsx lock` and
`cdk-rsx skills sync --agent codex` in the app.

| First behavior | Starter or working example |
| --- | --- |
| Local updates with indexes and relationships | `--example ashroot` and [Ashroot authoring](../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md) |
| Record a business action and verify the resulting history | `--example rechain` and [history verification](../cdk-rsx/crates/cdk-rsx-rechain/docs/verify-history.md) |
| Coordinate decisions or suspend and resume work | `--example takt` starts with inline review. Add a [driver for timed waits](../cdk-rsx/crates/cdk-rsx-takt/docs/timed-wait.md). |
| Apply one action across private modules | [Nested owners](../tests/canisters/nested-owner/README.md) combines a serial, a counter and an Ashroot directory. |
| Call application logic from a workflow with peer delivery | [Chat](../tests/canisters/rrt-chat/README.md) binds Reactor, Rechain and Takt. Its Rechain configuration disables recording. |

[Follow an action](#actions-and-private-reducers) or [start from a Takt step](#dispatch-an-action-from-takt).

## Transport and storage

Use IC Wire by default for public application endpoints and internal messages.
RRT also offers an experimental Tripwire transport (`tripwire`) and the
Fourcans workload contracts (`tripwire-workload`) for performance studies.
Reactor's optional `tripwire_codec` module provides the bounded value-message
traits, scalar frames and principal helpers used by Takt, Rechain and
applications. Its
`tripwire-workload` feature is independent of Reactor's `tripwire` transport
feature.
Build all communicating peers with the same contracts. This prototype mode is
fresh-install only: there is no old queue/history decoder, and a physical memory
signature does not infer the meaning of arbitrary saved byte buffers. Resolve
work before changing its byte contract; use a distinct contract for incompatible
live routes. See [the SDK Tripwire guide](../cdk-rsx/crates/cdk-rsx-tripwire/docs/guide.md)
for selective IC reads and explicit borrowing of existing heap bytes.

Tripwire receive stores accepted fields in bounded retained packet chunks.
Queued byte/text spans own those bytes; synchronous handlers borrow nested
fields directly through dispatch. Known children use generated `Nested` fields
and bounded record arrays use `List`; tagged protocols open the selected child's
exact source window. Child builders write into the final parent allocation.
Opaque route payloads and specialized packed Reactor rows retain their explicit
readers. Packed Reactor batches select one little-endian width for each of
sequence, reader generation and response/request ID. Sequence and ID support
1/2/4/8-byte widths and the reader supports 1/2/4 bytes; a single checked batch
byte owns those choices. Full integer domains, exact principal tails, expiry
fields and cumulative payload ends remain available. Consumed entries release their owners, while
pending retries retain exact bytes. A small surviving span pins its whole chunk;
copy small business fields that need an independent long lifetime.
[Reactor ingress](../cdk-rsx/crates/cdk-rsx-reactor/README.md) ·
[Shared Nyxus collections](../cdk-rsx/crates/cdk-rsx-collections/docs/guide.md)

Takt stores progress in typed native rows. Direct completion commits drop
displaced values after releasing the row guards. [Takt memory contract](../cdk-rsx/crates/cdk-rsx-takt/src/memory/README.md)

The Tripwire peer endpoint uses one fresh-install outer envelope containing
version, segment count, codec and the complete inner byte length. It sends either
the exact inner bytes or one independent LZ4 block, selecting compression only
when it reduces payload length. LZ4 comes from the reusable
[compression workspace](../cdk-rsx/crates/compression/README.md). Raw mode belongs to this same current envelope;
there is no earlier-format reader or codec negotiation. Every communicating peer
must install the same contract. Existing receive authorization and version checks
precede decompression. The original length is bounded at 2,000,000 bytes before
allocation, and the decompressed header must agree with the admitted outer
header. For IC sources, compressed input and decoded output occupy disjoint
spans in one bounded ordinary allocation. Already-owned slice sources keep their
borrowed input and allocate only decoded output. The workspace stays inside
synchronous receive; accepted fields still copy into the bounded retained chunks
above. No queued field retains the whole temporary decoded packet. Application
payloads and saved operation bytes remain exact.

The IC controller lazily reuses time within each synchronous scheduler turn:
IC time is constant during that invocation. Later turns, callbacks and resumed
async work get a fresh closure. The general scheduler keeps its injectable clock,
and instruction-budget counters continue to read progressing execution cost.

Saved retry bytes and operation identities remain unchanged across transport
retries. A timeout does not cancel a physical call or authorize a replacement
effect. See [Wire](../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) and [status](status.md) for protocol and support limits.

## Actions and private reducers

A thunk is an ordinary application function. It can authenticate, consult many
read-only selectors, choose actions, start workflows and build the reply.
After an await, revalidate facts that could have changed. For example,
an order thunk can choose a market and route from price and account
selectors. The balance reducer checks available funds. The book reducer
checks the order against its own state. Each returns a plan or a refusal.

Put all facts needed for replay into the action or its versioned record
contract. For example, record the accepted quantity, price and authorized
account. Keep the route search in the thunk. Replaying a trade must not
ask a live price feed, rerun the thunk or issue a second payment.

[Store](../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#decide-and-apply-a-private-change)
composes the bound reducers, including private children and Ashroot
owners. Use a single tuple dispatch for a joint decision. If the thunk
dispatches twice, a business refusal on the second action can leave the
first action applied. [Rechain](../cdk-rsx/crates/cdk-rsx-rechain/README.md#compose-private-children)
wraps a whole tree when the action needs recording. Keep that raw tree
private. An unlogged setting must never silently change replay.

### What gets recorded

In the [nested service](../tests/canisters/nested-owner/src/notices/mod.rs),
`self.reducer()` binds the serial, counter and directory in one write
scope. The service can submit that tree to Rechain as follows, omitting
the fixture's test listener.

```rust
let reducers = recorded::<RoadClosures, _>(self.reducer());
history.dispatch::<RoadClosures, _>(notice, &reducers, 0, |_, _| Ok(()))
```

| Value | Lifetime and purpose |
| --- | --- |
| `notice` | Input action. With recording enabled, the default record stores the canonical action payload with block metadata. A custom `Chain::record` selects the representation. |
| `reducers` | Temporary wrapper authorizing the tree for this chain. Constructing it performs no writes. |
| Prepared plans | Each owner chooses a change, such as a new count or an indexed row. A refusal drops the plans. An accepted dispatch consumes them in this turn. |
| Private memory | Holds the resulting business state and can also contain independent, unlogged data. |

Use `cdk_rsx_store::reducer::dispatch(&action, &tree)` inside an owner
for an unlogged group. A single owner can use `memory.transition`.
With Rechain's `record: false`, dispatch still assigns a sequence number.
The [record and read hooks](../cdk-rsx/crates/cdk-rsx-rechain/README.md#record-and-read-hooks)
describe what each reader can recover. A redacted record may be insufficient
for a particular projection.

### Refusal and rollback

Return business refusals from `prepare`. In a custom `Commit`, propagate
every failed child write with `?` so the dispatcher can trap. Returning
success after a write error can persist only part of the action. In a
[three-owner rehearsal](../research/verification/experiments/2026-12-17-store-composition/README.md#a-late-write-failure-with-no-history),
the last child could still read its balance but failed to acquire a
write loan. Propagating the error rolled back the first two debits.
Swallowing it kept both debits and reported success.

[Design the protocol](../verification/docs/workstreams/app-kit.md) before
building. Reuse its reducer rules for a
[finite native comparison](../verification/docs/workstreams/reducer-graph.md).
Check each canister's commit separately across asynchronous boundaries.

## Dispatch an action from Takt

Consider a ticket desk. The endpoint authenticates the buyer and starts a
workflow with the verified account, order ID, quantity and agreed price.
A `Local` handler can call the same synchronous reservation thunk as a
direct endpoint. Pass the current scoped services into the thunk. Opening
another root write frame inside the handler would reenter the actor.

1. **Reserve.** Check the operation ID and its bound input. Read the
   event and account selectors, then submit one action to the owning
   service. The seat and balance owners can each refuse. On acceptance,
   keep a receipt that lets the thunk recognize a repeat without appending
   again. Propagate a typed refusal as a workflow result. Keep unexpected
   write failures on the trap path.
2. **Wait for payment.** Return a bounded, owned reservation ID. Release all
   loans and views. Use a `Remote` state for the peer operation. A timeout,
   transport ACK or malformed reply cannot establish whether the peer charged
   the buyer. Preserve the request bytes and identity. Reconcile uncertainty
   unless the participant contract permits a safe retry.
3. **Settle.** In a fresh scope check the reservation, version and payment
   identity again. Dispatch the next action once. A later trap cannot undo an
   earlier committed reservation or a peer's charge. Release reserved seats
   only when the protocol justifies it.

Takt retains progress and outcomes. Rechain records only the business
actions submitted to a recording chain. A workflow can retain a failed
execution without appending a block. Conversely, Takt checks a local
handler's result size **after** it runs. A storage-limit block can coexist
with a committed action. Bound both success and error values, and check
the receipt before recovery. `Known::Err` is a workflow outcome and does
not reverse writes.

See [the scoped handler recipe](../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md#call-a-thunk-from-a-local-step).
In [Chat's graph](../tests/canisters/rrt-chat/src/workflows/send/send.takt.json),
`DeliverLocal` selects `ops.deliver`. Its [Rust binding](../tests/canisters/rrt-chat/src/workflows/send/operations.rs)
dispatches the action and returns a receipt or a typed error. Test a
duplicate, an intervening operation and recovery with the original identity.

## History replay and archives

[Rechain](../cdk-rsx/crates/cdk-rsx-rechain/README.md) provides optional
Reader, archive Store and transfer Coordinator owners. The Reader binds a saved
cursor to one source and chain, traverses bounded archive redirects, checks the
contiguous hash chain and advances only the application's acknowledged prefix.
A resumed reader uses its saved archive range before asking the source for the
next range. Apply rows and acknowledge their prefix in the same local write
frame.
For [direct stable recording](../cdk-rsx/crates/cdk-rsx-rechain/README.md#direct-stable-recording),
the source stores each block in its own Hylix arena at dispatch. Use
`stable::configure` and `Runtime::bind_stable` for that owner. The normal
reader and optional remote archive semantics apply to either local store.

Archive transfers persist exact retry bytes and release local history only after
validating the accepted prefix. Count retention and explicit prefix targets are
maintenance operations; local-only producers attach no archive owner.

Hosts provision and register archives, run calls under shared Reactor permits,
and supply polling/backoff and maintenance scheduling. Automatic archive
creation, funding, monitoring/upgrades and age/byte retention triggers are not
implemented. These primitives do not establish a complete archive-fleet
lifecycle. `memory::configure` separately supports admission-limit/catalog
changes before the actor's one Rechain Runtime binding, preserving history.
[Installed archive and Reader replay](../tests/canisters/rechain-archive-reader-probe/README.md)

## Workflow evolution and upgrade boundaries

The default RRT lifecycle drains business work and transport. Takt's local-work
profile can retain eligible pending work under its exact definition, and its
cold planner can convert selected states. An addressed reply already accepted
by Reactor can cross KEEP with its waiting Takt execution under the joint
checkpoint. Reactor's separate reader-upgrade profile retains eligible
future-reader inbox frames. Use the generated switch to pause dispatch while
callbacks retire. The old image still runs both SDK and owner lifecycle checks.
[Generated controller switch](../cdk-rsx/crates/cdk-rsx/docs/dispatch.md) ·
[Takt definition and execution evolution](../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md) ·
[Reactor reader capability](../cdk-rsx/crates/cdk-rsx-reactor/README.md#author-bounded-replies-and-events) ·
[Store upgrade rules](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)

Rechain's public block Reader persists its replay cursor and exact chain identity.
Its payload and projection contracts evolve separately from both Takt execution
state and Reactor reader generations.
[Rechain history evolution](../cdk-rsx/crates/cdk-rsx-rechain/docs/history-evolution.md)

## Hash contracts

Rechain blocks and transaction replay fingerprints use the optimized
[`cdk-rsx-crypto-blake3` 1.8.8](../cdk-rsx/crates/crypto/vendor/blake3/) with `pure`, `zeroize`
and `wasm32_simd` enabled. Current RRT Rechain advertises
`blake3-header-body-v3`: its body commitment hashes
`b"rechain/body-commitment/v3\0" || opening[32] || payload-length-u64-le || payload`,
and its public block hash hashes `b"rechain/header-chain/v3\0" || canonical-Wire-header || body-commitment`.
The header commits deployment, index, parent, trusted commit time and hook policy.
Original reads disclose the body and opening; redacted/restricted reads retain
its original commitment. Chain-declared record/read hooks and a private native
blinding key support omitted secret fields, access control and delayed reveal.
See the [RRT Rechain contract](../cdk-rsx/crates/cdk-rsx-rechain/README.md).
Transaction identities use the `rechain:idempotency:blake3:v1` domain and keep
their framed caller, metadata and selected identity bytes.

The Takt generator uses the same BLAKE3 implementation for definition signatures,
preserving its `cdk-rsx-takt-definition-v1\0` domain, canonical JSON, original
state order and Rust bindings. RRT benchmark semantic graph policies also use
BLAKE3 with their existing `cdk-rsx-semantic-source\0` frame. Generated code comes
from JSON through the generator; these fingerprints own no workflow schema.
Reactor hashes no application values and retains its exact saved transport bytes.

IC certified trees, management module hashes and source/artifact integrity
receipts use SHA-256. The RRT host independently verifies block BLAKE3 and
reconstructs the IC certificate trees. It obtains the canonical header bytes
from the selected artifact's generated Wire schema.

The dated qualification records give the source and artifact identities,
tested workload and measurements. [Rechain V3 Heavy16](../research/benchmarks/heavy16/bench-2026-10-29-rechain-record-hooks.md) ·
[BLAKE3 qualification](../research/experiments/2026-10-26-takt-reactor-blake3/qualification/README.md)

## Composed certification

RRT Rechain owns the canister's certified root. An application that also certifies
HTTP responses registers its complete labeled subtree with
`cdk_rsx_rechain::ic::set_application_root`. For HTTP certification this subtree
already contains the `http_expr` label, which sorts before `rechain`. Rechain
publishes their fork as one root whenever either branch changes; applications
must not call `certified_data_set` independently.

`ic::application_witness` checks the supplied witness against the registered
application digest and adds the current pruned Rechain sibling. Tip certificates
add the pruned application sibling to their own witness. Both authenticate the
same root while preserving the existing labeled lookup paths. Updating the
application branch does not flush tips deferred by Rechain's adaptive publisher.

The application digest is a transient registration. Restore the durable public
snapshot and register its subtree after Rechain startup on init/restore, before
serving queries. Canisters without an application branch retain their Rechain
root alone. HTTP request bounds, response certification, cache policy and public
snapshot freshness belong to the application; composition grants no write or
financial authority.
[Composed HTTP certification recipe](../cdk-rsx/crates/cdk-rsx-rechain/docs/composed-http-certification.md)

## Physical delivery and acknowledgements

The Reactor IC driver reports two independent values to `Host::finish`:
an optional decoded Reactor acknowledgement and `PhysicalDisposition`.
`ReplyReceived` includes replies rejected locally for byte size or ACK framing;
`NotDispatched` identifies cycle preflight or `call_perform` failure;
`DefiniteReject` identifies a genuine known reject response. Those events can
retire a host's delivery reservation without acknowledging a logical frame.
The existing transport finish path retains and retries any unacknowledged bytes.

`UnknownOrAbandoned` covers `SYS_UNKNOWN`, unclassified reject codes and guard
drop. It retains the conservative possible-late-delivery premise even though
the IC gives the caller at most one response callback. Callback completion is
not proof that an unknown request or callee effect cannot occur later.
`retires_delivery_debt` is a positive whitelist; business success, accepted
prefixes and financial idempotency still come from their own contracts.

The CDK distinguishes cleanup-generated `CallRejected` placeholders from
genuine rejection callbacks through `is_cleanup()`. Code/message matching must
not turn a trapped callback's synthetic error into a confirmed remote reject.
The existing guard/drop and fresh Store-frame boundaries remain in effect;
neither a view nor a memory guard crosses the awaited call. This metadata is
transient and does not change retained messages or their Wire format.
[Standalone Reactor request recipe](../cdk-rsx/crates/cdk-rsx-reactor/README.md#send-a-standalone-request)

## Build and qualify

The [RRT benchmark guide](../benches/rrt/README.md) owns Heavy16 build, run,
audit and composed lifecycle commands. The [factory test guide](testing.md)
owns native/tooling checks and standalone IC fixtures. Use the canonical
[SDK builder](building.md) directly for fixture Wasm.

Run library tests from the repository root:

```sh
source tools/env.sh
cargo test --manifest-path cdk-rsx/Cargo.toml --workspace --offline --locked
```

Keep native checks, actual install/KEEP/rollback and performance qualification
separate. Source relocation requires fresh artifacts and does not qualify
unchanged performance. Use [benchmark records](../research/benchmarks/README.md)
for recorded results and source identities, and [profiling](profiling.md) for
measurement rules. Historical reports retain their original implementation
names and paths.
