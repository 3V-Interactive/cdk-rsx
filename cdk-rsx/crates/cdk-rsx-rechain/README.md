# cdk-rsx-rechain

Rechain dispatches an action through synchronous Store reducers. With
recording enabled, each accepted action adds one block to a bounded
history in Nyxus or [direct stable storage](#direct-stable-recording).
The default payload is the canonical IC Wire encoding of that action.
Prepared plans stay in the current execution. Rechain never serializes
them or computes a memory diff.

Generate a standalone road closure register with `cdk-rsx new road-closures
--example rechain`. Its README walks through a local KEEP rehearsal with
populated history and a second run with a tagged payload addition. The
starter includes the shared Reactor lifecycle, a synchronous reducer, and
generated readers for the original record bytes.

## What goes into history

The starter's controller submits notice number 17 for a closed road.
Its domain service binds the reducer and dispatches the notice.

```rust,ignore
let reducer = recorded::<RoadClosures, _>(pure(self.memory, decide, apply));
history.dispatch::<RoadClosures, _>(notice, &reducer, 0, |_, _| Ok(()))
```

| Value | Role in this dispatch |
| --- | --- |
| `notice` | Action supplied to both the reducer and the chain's record hook, including the road and reason |
| `reducer` | Transient Store binding wrapped for this chain. Calling `recorded` does no preparation, encoding or writing |
| `17` | Temporary plan returned by `decide`. On commit, `apply` sets the owner's `last_number` to 17 |
| Block payload | The starter's custom `Chain::record` wraps the encoded notice in a kind-1 envelope. The header carries a separate zero-based block index |

For example, the first accepted notice can have number 17 and block
index 0. A duplicate number leaves both the owner and the history
unchanged. A full history can still refuse a valid notice after
preparation. Inspect the [record hook](#record-and-read-hooks) to
choose the right decoder for a custom chain.

## Keep the decision separate from the write

A **thunk** is ordinary application code. It authenticates the caller, reads
one or more owners through read-only selectors, makes decisions, dispatches
actions, starts workflows and returns responses. Keep service access in the
thunk. Release all views before an await. After a wait, check that a reply
belongs to the right operation and revalidate any facts that can go stale.
An endpoint and a Takt local handler can call the same synchronous thunk
in their existing write scope. Give a retried business operation a stable
identity and check for a prior result before repeating the effect.
Replaying history runs the recorded business rules without starting
workflows, resending calls or repeating the original thunk's selectors.

A **reducer** is a deterministic transition over the action and its own
private memory. It may refuse. It cannot consult another owner, even through
a read-only selector. Keep system calls, globals, other services, I/O and
dispatch out of the reducer and its helpers. If the decision needs a caller,
timestamp or observed version, have the thunk bind it in the action. Validate
the version against the owner that can enforce it. A caller-supplied field
by itself conveys no authority.

Use Store’s `reducer::pure` in the private service. Give it
two ordinary functions. `decide` reads the real data and returns an owned
change or a typed refusal. `apply` installs exactly that change. For example,
a Nyxus owner can search its B-tree from the high end of a price range.

```rust,ignore
use cdk_rsx_store::reducer::pure;
use cdk_rsx_rechain::reducer::recorded;

fn decide(data: &Mem::Data, bid: &Bid) -> std::result::Result<(u64, u64), Refusal> {
    let (&price, &volume) = data.levels.range(..=bid.limit).next_back()
        .ok_or(Refusal::NoLevel)?;
    let left = volume.checked_sub(bid.amount).ok_or(Refusal::Insufficient)?;
    Ok((price, left))
}

fn apply(data: &mut Mem::Data, (price, left): (u64, u64)) {
    *data.levels.get_mut(&price).expect("prepared level") = left;
}

// Inside the service's synchronous write method.
let levels = recorded::<Book, _>(pure(self.memory, decide, apply));
history.dispatch::<Book, _>(bid, &levels, 0, |_, _| Ok(()))
```

The owner chooses its native operations, iteration bounds and plan type.
A scalar, a pair of rows or a bounded list of updates all work. The adapter
does no implicit copying of the table or tracking of changed keys.
Retire displaced Hylix values as required by the storage type.

### Compose private children

Each child returns a bound Store reducer through a private service method.
A parent composes these in a tuple. Bind the complete tree to a chain
[once](src/reducer.rs) before exposing it for dispatch.

```rust,ignore
let tree = (serial, (totals, directory));
let reducers = recorded::<RoadClosures, _>(tree);
history.dispatch::<RoadClosures, _>(notice, &reducers, 0, |_, _| Ok(()))
```

Store prepares owners left to right with the same action and a common
refusal type. A refusal drops all earlier plans. Rechain checks history
admission, writes the record when enabled and supplies the chain and block
number. Store then applies the prepared tree in order. An unexpected
commit failure traps the turn. Use each owner once, keep parent links
stable and never dispatch recursively from a reducer.

Keep the raw tree private for replayable changes. Giving the thunk a raw
writable tree would let it dispatch locally and skip history. Expose a
method that takes the history view or return a recorded wrapper.

Handle the two result layers separately. The outer `?` propagates
infrastructure errors to the caller's trap path. The inner
`DispatchResult<Refusal>` returns a block index, `DispatchError::App`
or `DispatchError::Rechain`. A refusal leaves this dispatch unapplied.
It cannot undo an earlier successful dispatch in the same frame.

### Specialized owners and replay

A private Ashroot child can implement Store's `Prepare<Action>` and
`Commit<Action>` directly. Check the proposed inserts as a group with
`check_inserts`, map expected constraint failures to typed refusals and
keep the binding and validated inputs in its plan. The check reserves
nothing. Use the checked writer again at commit.
Propagate every child commit error with `?` or trap immediately.
Returning success after a failed write can preserve a partial action
and its block. A trap rolls back the block, owner writes and synchronous
listener together on the IC. Earlier messages and peer effects can stand.

When the operation itself needs the admitted block number, implement
`Prepare<Action, CommitToken>` and `Commit<Action, CommitToken>`
with the Reactor result type. Read `token.block()` and `token.chain()`
during commit. This is the same Store composition with a different
authority. For example, an idempotency owner can wrap the recorded
tree and save the exact admitted block. A service that enforces a
specific chain must check its identity. Keep all other children
independent of Rechain.

### Distinguish expiry from duplicate suppression

The [replay index](src/idempotency/mod.rs) uses `created_at_time` to
identify dated requests. With no creation time and no memo, `expire_at`
alone allows the same action to commit twice before the deadline. A memo
requires a creation time.

For retryable writes, keep the original caller, creation time, expiry,
memo and business identity fixed. Include the operation and effect-bearing
fields in that identity. While the dated identity is retained and within
its window, a duplicate returns the original block, even at the admission
deadline. At the end of the 24-hour window it returns `TooOld`. Changing
the expiry changes the fingerprint. If callers can issue a fresh request
for an old business operation, enforce the application's own key or
sequence rule too. A later refusal cannot establish what an earlier
attempt committed.

### Keep local settings independent of replay

A private service can use Store's `self.memory.transition(&action, decide, apply)`
for an unlogged change such as a display preference. Keep all writers of
replayable state behind the chain. Replay should reconstruct the recorded
state even when the preference differs. If the choice affects a recorded
decision, bind it into the action and enforce its authority in the thunk.
Use `cdk_rsx_store::reducer::dispatch(&action, &tree)` for a local
group. A chain configured with `record: false` still advances the
sequence on acceptance, but writes no block.

### Check the whole transition

Noncapturing functions exclude captured services. Rust still permits global
reads, interior mutation, side effects in destructors and unrelated writers.
Test the decision and the installed change together. Read affected and
unrelated values through the final public selector, including child links
and indexes. Check refusals, post-write traps, history capacity and replay
from the actual recorded payload. Keep every loan in one synchronous turn.

The generated `--example rechain` app ships an editable TLA+ rule and a
native comparison using the actual reducer. Extend its action set, replies
and independent readback for your app. A finite match covers only the
supplied observations. The [crate tests](src/reducer/tests.rs) exercise
native range search, competing loans, mixed owners and typed refusals.

## Record and read hooks

A chain declares `Action`, `CONTRACT`, `record` and `read`. The defaults record the
canonical IC Wire action and allow original reads. See [Decode the default
action record](docs/verify-history.md#decode-the-default-action-record)
for a typed client check. Custom hooks declare explicit
schema, record-hook and read-hook identifiers in `RecordContract`. These are
application-selected semantic identities. See [Pin your own record contract](docs/verify-history.md#pin-your-own-record-contract)
for the identity defaults and a matching test client.
`ChainConfig::with_domain(source, genesis)` binds a deployment and
`with_hook_data(bytes)` supplies bounded immutable, nonsecret record configuration.
Saved configuration is checked when binding. After the first action or key
installation, startup configuration cannot change that chain's domain, hook data
or contract. Admission capacities may grow, and new chains may be added.

`record(action, context, hook_data)` returns `RecordedPayload { bytes,
read_policy }`. It runs before history or business mutation and receives trusted
commit metadata, including deployment, chain, index, previous hash and time.
On the IC the time comes from the system API; the native dispatch time is a test
clock. The returned bytes are the one stored representation. A transformation
must retain everything its replay reducer needs. Omitting secrets is safe only
when replay can reconstruct the intended business state without those secrets;
Rechain does not infer this property or recreate a private keystore.

`read(header, original_bytes, context)` returns `Original`, `Redacted(bytes)` or
`Restricted`. Hosts construct `ReadContext::from_system()` at the query boundary;
caller and current time must not come from user arguments. The per-record policy
bytes are committed with the record, so a host can implement authorized readers
and delayed publication without recomputing old deadlines. These are hooks,
not a built-in global access-control framework or reveal scheduler.

Read responses identify their disclosure explicitly. Only `Original` carries
the exact bytes and opening needed by `ReadBlock::into_original`; redactions and
restrictions cannot replay as originals. Local and archive reads use the same
configured hook. Restricted and redacted responses do not copy the original
payload into the response. Read hooks are still trusted application code and
must not leak secrets through their redactions, policy bytes or errors.

## V3 commitments and replay

The fresh V3 format separates a body commitment from the public header chain:

```text
C = BLAKE3("rechain/body-commitment/v3\0" || opening32 || len_u64_le || payload)
H = BLAKE3("rechain/header-chain/v3\0" || canonical_ICWire_header || C)
```

The header commits the source, genesis, chain, index, parent, commit time, contract,
blinding epoch and read policy. For `blake3-header-body-v3`, encode the header
as a one-item IC Wire message and remove exactly the final `00` byte for its
empty extension block. Hash the original payload in full, including its framing.

A public chain uses the all-zero opening. A `Blinded` chain requires
`install_blinding_key` before its first recorded dispatch.
This private native key is retained separately from actions and DTOs. Each
opening is derived with keyed BLAKE3 from that seed, the complete header and a
payload digest. There is no public or zero-key fallback. Installation accepts
an exact repeat but rejects replacement. Key rotation is not implemented.

Every read supplies the original `C`, so even a restricted newest tail has a
verifiable header hash. Original disclosure supplies its opening and body;
clients verify `C` and then `H`. Redactions retain the original commitment and
are not certified replacement bodies. Hiding payload bytes does not hide public
header metadata, sizes, policy data or traffic. Confidential plaintext storage
requires a host whose private memory and archive storage meet its threat model.
A public unblinded commitment does not hide low-entropy payloads.

`reader::Reader` pins source, genesis, chain and record contract in its own
persistent module. It assembles and validates a contiguous original prefix before
running its application callback; `Restricted` or `Redacted` records do not advance
its cursor. The application decodes the stored record schema and uses reducers
that can replay it without external authentication or omitted private material.
A callback acknowledges a leading prefix, and cursor/hash advance by exactly that
acknowledgement. On the next poll, Reader resumes a saved archive range if it
covers the cursor. If the range starts later, Reader asks the source for the
missing prefix first, even with a budget of one request per poll.
Hosts own polling, backoff, authenticated transports and draining
physical calls on upgrade. Reader does not create a scheduler or detached future.

## Direct stable recording

Use this option on a fresh owner when records should live in the canister's
own stable memory from their first commit. A local-only chain needs no
transfer coordinator. See the [complete root](../../../tests/canisters/rechain-stable-probe/src/root/mod.rs)
and [installed test](../../../tests/canisters/rechain-stable-probe/README.md).

1. [Give the actor Store one Hylix arena](../cdk-rsx-store/docs/authoring.md#attach-the-hylix-arena).
   Format it on install and open it
   after a KEEP upgrade. Share that provider with the actor's other Hylix
   owners. Never format an existing arena during restore.
2. In the frozen parent, declare the child with its exact version,
   `cdk_rsx_rechain::stable::memory::v1::Memory`. Active code can use the
   `stable::Memory` alias. Attach the ticket returned by
   `stable::new(scope, &configs)?` in the install frame.
   The owner attaches and manages its private Nyxus child.
3. At startup bind the attached reference with
   `Runtime::bind_stable(access, history, &configs)?` or
   `Runtime::bind_stable_with_read_limits`. Use `stable::configure` before
   rebinding to reconcile supported settings changes.
4. Use the same dispatch, stats, read hooks, certification and optional
   archive APIs. A setting of `record: false` advances the action index
   without writing a history entry.

During dispatch the record hook and logical limit checks finish first.
Rechain writes the header and payload as immutable Hylix blobs with a
32-byte opening in a per-chain map keyed by absolute block index. The
private Nyxus child keeps settings, blinding material, range, totals and
tip. Its block queue stays empty. No second message moves records.
The append, prepared reducer commit and synchronous listener share one
execution. Internal failures after mutation must abort that execution.
On the IC a trap rolls back both memories. Native hosts must restore the
whole snapshot before reuse if a commit aborts.

The mode removes the retained heap copy. Encoding, hashing, range reads and
Hylix segment buffers still use working memory. Rechain limits each blob
write to 4 KiB to bound temporary cross-segment edits, even when the record
hook returns a much larger payload. Both stable and heap pages
can contribute to the IC's state delta. Reserve physical space for blob
allocation classes, index nodes and the arena. A configured limit returns
`StorageFull` before mutation. Physical allocation failure can trap.
Plan for retention or admission backpressure. A local chain keeps its
records until a verified archive acknowledgement retires a prefix.

Switching an existing Nyxus owner to this type changes the root catalog.
The experiment includes no converter. Keep the chosen type when reopening.

## Retention, archives and certification

By default, Nyxus retains the blocks and metadata. Both storage modes count
records and logical header, payload and opening bytes toward the local limits.
Physical space also includes indexing and allocation overhead. Read responses are bounded
by their actual encoded metadata and disclosed body, with a bounded record count.
The 2 MiB default Wire reply budget also applies to `wire_get_blocks`.
Check a full page through each supported generated client and reduce the
page size for clients with smaller reply budgets.
[Wire limits and rehearsal](../cdk-rsx-wire/docs/guide.md#limits-and-owned-values)

Source reads accept up to 1,000 submitted ranges by default, including empty
and duplicate ranges. Set a higher or lower cap with `Runtime::bind_with_read_limits`.
The coordinator uses the cap on its source. For archive endpoints, opt in with
`archive::View::get_blocks_with_read_limits` and pass the cap for that endpoint.
`ReadLimits::default()` selects 1,000. The original archive method is unchanged.

Neither cap is stored, so changing it does not require migrating history.
The caps do not change request decoding budgets or reply block and byte budgets.
To advertise the limit without changing chain-info replies, a query can return
`view.read_limits()` from the source or the `ReadLimits` passed by the archive.
[Source and archive query example](../../../tests/canisters/rechain-archive-reader-probe/src/lib.rs)

An optional `archive::Store` independently pins source, genesis and each chain's
read contract. Authenticated append retains original immutable records and checks
complete metadata and exact retries. The coordinator's internal original accessor
is for authenticated retention transfer, not a public query. Public local and
archive reads both apply their registered read hooks. Archive deployment must
install the same policy implementation and satisfy the private-storage contract.

`archive::Coordinator` retains exact request bytes until a source/range/hash-bound
acknowledgement releases a local prefix. Missing or rejected replies preserve
source records and uncertain work. Hosts explicitly provision archives, execute
calls through the shared Reactor and finish transfers in a fresh write frame.
Archive canister lifecycle, key provisioning, automatic age/byte maintenance and
physical-call draining remain host responsibilities.

Provision each registered archive for every chain it can receive. Register
its actual capacity and the same read contracts as the source. When adding
a chain, check this **before** enabling transfers. The coordinator selects
by capacity and contiguous range, and cannot discover a remote chain catalog.
The installed archive pins its catalog, so rebinding with extra chains fails.
An `UnknownChain` or contract refusal can leave the single transfer slot
pending for all chains. Registering another archive cannot redirect an
already pending request. Never treat a refusal or timeout as an acknowledgement.

Certified tips publish V3 chain hashes through the shared Reactor scheduler.
Start the Reactor IC controller and pass its scheduler to `rechain::ic::start`
on install and restore. Reactor drives deferred publication and clears its
timers on drained shutdown. [Basic Rechain startup](../../../tests/canisters/rrt-rechain-basic/src/lib.rs#L77) ·
[Root lifecycle](../../../tests/canisters/rrt-rechain-basic/src/root/mod.rs#L187)

Certification runs at `Priority::Control`. When Takt shares the scheduler,
checking for a due publication can defer even the first local step.
Follow the [permit recipe](../cdk-rsx-takt/docs/authoring.md#call-a-thunk-from-a-local-step)
to attach a workflow driver and query the admitted execution ID. Only
a successful recorded dispatch yields a new block.

Generated IC Wire clients expose the query's certificate, CBOR witness and tip
hash as `Uint8Array`. Earlier generated clients can still decode the reply as
byte lists. [Verify a certified history](docs/verify-history.md) adds a runnable
Node.js verifier to the road closure starter. It checks the signature, time,
canister and witness, then links the original records to the published tip.

To certify an HTTP page alongside history, follow the
[composed HTTP certification recipe](docs/composed-http-certification.md).
For new record kinds and supported old projections, see
[record family evolution](docs/history-evolution.md).

Public fingerprints do not prove payload availability or that a redaction is
complete. Certification trees retain IC-mandated SHA-256; application hashes and
replay identities use BLAKE3. See [composition](../../../docs/orchestration.md#composed-certification),
[source provenance](UPSTREAM.md), and current native and actual-IC qualification
results. Unit tests or narrow models do not establish whole-application replay or
production confidentiality. There is no previous-format decoder or migration.

The [V3 Heavy16 qualification](../../../research/benchmarks/heavy16/bench-2026-10-29-rechain-record-hooks.md)
measures the ordinary identity/public path against its pinned V2 control:
+3.22% replicated instructions, unchanged exact work, simulated latency and
grown capacity. This does not qualify high-volume private policies or actual-IC
archive/Reader lifecycle.

## License

This crate is available under the [ICP3V License](../../LICENSE-ICP3V.md).
