# Rechain on RSX

Rechain validates every reducer before saving a canonical block, committing
reducer state and notifying a synchronous listener. Business failures are values;
persistence failures abort the IC execution. There is no local rollback journal.

A library memory handle attaches to the actor root like any other child. Each
application reducer has its own opaque `memory/v1.rs` handle. Bind services once;
endpoints call the application composition service, not raw reducer commits.

```rust,ignore
pub enum Main {}
impl cdk_rsx_rechain::Chain for Main {
    const ID: u8 = 0;
    type Action = Action;
}

// root/memory/v1.rs: root contains attachments only.
let rechain = cdk_rsx_rechain::memory::v1::new(tx, &[
    ChainConfig::of::<Main>("main", "Permanent business actions", Limits::default()),
])?;

// Application composition service. Dependencies are bound once at startup.
#[derive(Bindings)]
pub struct Commands {
    runtime: Rc<Runtime>,
    counter: Counter,
    replay: Idempotency,
}
impl<A: MutAccess> CommandsView<'_, A> {
    pub fn dispatch(&self, action: &Action) -> Result<DispatchResult<ReplayError<AppError>>> {
        self.runtime().dispatch::<Main, _>(
            action,
            &self.replay().with(self.counter()),
            action.received_at,
            |action, block| { /* queue durable notifications here */ Ok(()) },
        )
    }
}
```

Implement `Prepare<Action>` on the reducer's generated view with `A: Access`.
It may read its own memory and immutable action/configuration, and returns a
prepared plan or a business rejection. Implement `Commit<Action>` separately
with `A: MutAccess`; it receives the plan, assigned block ID and an unforgeable
`CommitToken`. Only library dispatch constructs that authority. Tuples compose
up to six reducers with the same error type, preserving validation and commit
order. Applications expose selectors and dispatch, keeping concrete reducers
private. A cleanup stream uses its own `Chain` marker and action enum that cannot
represent business actions. The type system does not sandbox deliberate global
side effects; purity and state ownership remain authoring conventions.

`Idempotency::with` runs replay validation first. Actions implement `Identify`
with the saved caller, receipt time, exact metadata and selected identity bytes.
Fingerprints retain `rechain:idempotency:v3` framing over the selected exact
identity bytes; changing receipt time does not change identity. A retained duplicate returns the original
block ID even after its admission deadline. The 24-hour creation window bounds
recognition; it never authorizes replacement of an uncertain expired effect.
Pruning is at most 1,000 records and occurs only within commit. Identity adapters
must preserve normalization and byte semantics across retries and upgrades.

History uses native retained `AppendLog` descriptors and owning immutable `Bytes`
payloads. Native replay indexes and native chain-state cells share the Store
ownership graph; private module envelopes attach them to one root. Cold chain
names/descriptions are separate from the frequently updated chain head. Payload
bytes are canonical native IC Wire, stored once without an extra value codec.
It does not recreate a separate Region allocator. Local queries preserve request
order and overlaps, capped at 1,000 blocks and a conservative 1.45 MB reply.
`Reader` validates parent links and conflicting duplicate IDs before application
callbacks. Opaque archives authenticate their owner and preserve exact payload
bytes; only a consumer with the compiled action schema can validate a Wire
payload. It persists exactly the acknowledged leading
prefix and checks saved position before applying an owned response.

`TypedReader<Action>` adds complete-batch bounded Wire decoding and a transient
`last_tx_time` observation to that same reader memory. Bind it once with the
action timestamp selector. `rechain_reader!` supplies typed actions to `on_read`
and delivers `ReaderError::App` or `ReaderError::Rechain` outside the Store scope.
Its optional `on_cycle_end` observes call-context instructions across the async
poll. Callbacks can be expressions, so startup/error observers need no
application target cfgs. Cursor/hash survive KEEP; the transient timestamp resets
until another action is acknowledged.

`cleanup::Cleanup` attaches bounded replay pruning to the shared scheduler at
Control priority. `start` takes a fresh-scope expiry selector and private
unrecorded dispatch callback. Known dispatch rejection backs off from one to
60 seconds; storage failure remains an error/trap. After business dispatch,
`changed(next_expiry)` marks readiness only when the earliest expiry changes,
without reentering a Store scope or dirtying Control on unrelated commits. Empty
expiry resets backoff; unrelated business changes do not. It owns no timer,
persistent index or business memory.

The runtime, replay, reader and archive opaque memory handles also implement
Retained: a native parent Map can own nested instances without exposing child
records or attaching every instance directly to the actor root. Service binding
is independent of attachment location. Removing the final stored alias retires
the child graph; transient Rust handles do not keep it alive.

Internal offsets use bounded `u64`; public get-blocks, archive callback and
certified-tip counters preserve arbitrary Wire `Nat`. Internal archive append, provisioning
and Reader polling use raw Wire endpoints. Canonical actions use native Wire,
with explicit arbitrary-integer DTOs where their domain requires them. This
intentionally changes payload bytes from Motoko's CandidX format. The V2 block
hash still frames the parent flag, parent hash and exact saved payload; source
versions and certification paths are unchanged. Named zero-extent protocol
markers reject old message, block and replay-index roots before typed access.
No old codec or queue conversion is retained.

`rechain_canister!` supplies standard queries and scoped host glue. Start it once
with the shared Reactor scheduler, including for unrecorded-only applications
so their certified tip is restored. Archive configuration embeds an immutable,
canonical transformed archive artifact (optionally gzip-compressed for the IC).
Its owned init and KEEP calls carry Wire request frames. The archive root binds
`init_decode`/`init_max_arg_bytes` and `upgrade_decode`/`upgrade_max_arg_bytes`;
the latter validates the private unit before Store reopening. Public application
roots retain their separately declared Wire application constructor and
upgrade interfaces.
The scheduler owns archive provisioning, exact pending transfers, record/byte/age
retention, fleet maintenance and certificate deadlines. Reader polling uses the
same scheduler with owned calls, weighted physical permits and stale-generation
exclusion. See `examples/rechain-basic` and `examples/rechain-multichain` for source-derived
application composition, `examples/rechain-ledger` for reader/fleet qualification,
and `examples/rechain-archive` for the separately built destination.

See [the coverage inventory](../../research/rechain.md) for the distinction
between implemented native behavior, actual PocketIC qualification, and remaining
source-suite coverage. See [RSX notes](../../research/notes-rechain.md).
The source repository's LICENSE is MIT; its mops metadata says Apache-2.0. The
copied MIT copyright and license are retained here.
