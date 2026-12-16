# cdk-rsx-rechain

Rechain dispatches an action through synchronous reducers and retains a bounded,
canonical history in a private module. The application chooses Nyxus or
[direct stable recording](#direct-stable-recording). The original action is
prepared once. Recording, admission checks and all expected rejections finish
before the original prepared plan is committed. A failure after persistent
mutation traps so IC rollback covers history, reducers and synchronous listener.
No Store view crosses an await. Services are transient, nonowning bindings.

Generate a standalone road closure register with `cdk-rsx new road-closures
--example rechain`. Its README walks through a local KEEP rehearsal with
populated history and a second run with a tagged payload addition. The
starter includes the shared Reactor lifecycle, a synchronous reducer, and
generated readers for the original record bytes.

## Keep the decision separate from the write

A **thunk** is ordinary application code. It authenticates the caller, reads
one or more owners through read-only selectors, makes decisions, dispatches
actions, starts workflows and returns responses. Keep service access in the
thunk. Release all views before an await. After a wait, check that a reply
belongs to the right operation and revalidate any facts that can go stale.

A **reducer** is a deterministic transition over the action and its own
private memory. It may refuse. It cannot consult another owner, even through
a read-only selector. Keep system calls, globals, other services, I/O and
dispatch out of the reducer and its helpers. If the decision needs a caller,
timestamp or observed version, have the thunk bind it in the action. Validate
the version against the owner that can enforce it. A caller-supplied field
by itself conveys no authority.

Use [`reducer::pure`](src/reducer/replacement.rs) in an owner service. The
first function selects the relevant part of this owner's data from the action.
The second computes a new value or refuses. Both are noncapturing functions.
For a small `Copy + Eq` record the selector can simply return `Value`.

```rust,ignore
use cdk_rsx_rechain::reducer::{Value, pure};

fn reduce(mut state: Mem::Data, tx: &Transfer) -> Result<Mem::Data, Refusal> {
    state.total = state.total.checked_add(tx.amount).ok_or(Refusal::Overflow)?;
    Ok(state)
}

// Inside a method on the owner's writable service view.
let reducer = pure::<Transfers, _, _, _>(self.memory, |_| Ok(Value), reduce);
history.dispatch::<Transfers, _>(tx, &reducer, 0, |_, _| Ok(()))
```

The opaque plan retains a read loan on the original binding through the
decision and admission. No loan reaches the decision function. Dispatch
prepares every participating reducer before committing any of them. After
admission the adapter checks the chain ID, releases its read loan and takes
the same owner's write loan with no application code in between. Refusing
or dropping the plan releases its loan. Use one reducer per owner in the
intended refusal order. Overlapping plans on one owner block the write,
even on disjoint keys, and cause dispatch to trap. Combine those selections.

### Select bounded parts of a collection

For an owner with `Data = (Map<u64, u64>, Set<u64>, u64)`, one action
might update two balances, their funded membership and a sequence. Use
`cdk_rsx_collections::nyxus` or `cdk_rsx_collections::hylix` according to
the memory declaration. Keep the existing layout for installed owners.

```rust,ignore
use cdk_rsx_rechain::reducer::{Keys, Value, pure};

type Pair = Keys<u64, 2>;
type State = ([Option<u64>; 2], [bool; 2], u64);

fn select(tx: &Transfer) -> Result<(Pair, Pair, Value), Refusal> {
    let keys = Keys::new([tx.from, tx.to]).ok_or(Refusal::SameAccount)?;
    Ok((keys, keys, Value))
}

// The owner supplies fn reduce(State, &Transfer) -> Result<State, Refusal>.
let reducer = pure::<Transfers, _, _, _>(self.memory, select, reduce);
```

| Selection | Decision input and output |
| --- | --- |
| `Value` | One owned record or field |
| `Keys::new([k1, …])` on a map | Array of optional values. Returning `None` removes the entry. A stored zero is present. |
| The same keys on a set | Array of membership flags |
| `Skip` | Unit. No field access by that projection |
| Tuple of selections | Corresponding tuple of values, nestable with up to eight fields per tuple |

The adapter looks up just the selected keys and writes changed rows.
Use small key counts.
Duplicate detection compares each key to earlier keys using `Ord`.
A selection refusal precedes the decision. Check caller authorization
earlier in the thunk or selection when it must take precedence.
Test the actual order with `keys.into_keys()`.

Nyxus supports plain `Copy + Eq` snapshots. Hylix also requires
`reducer::HylixPlain` for snapshots and built-in key selections. Integers,
booleans, principals, unit and combinations of options, arrays and tuples
are supported. Implement the marker on an application type only when all
fields have independent value semantics and require no retirement. Storage
traits still apply to persisted data. A stable handle can have a copyable
representation while still requiring explicit retirement.

### Adapt an existing layout or optimize a hot path

Implement [`Projection<Data>`](src/reducer/replacement/projection.rs) on
a private application type. There is no SDK registration step. This example
keeps a named record, uses the standard map projection on one field and
leaves every other field alone.

```rust,ignore
use cdk_rsx_rechain::reducer::{Keys, Projection};

struct Accounts(Keys<u64, 2>);

impl Projection<Mem::Data> for Accounts {
    type State = [Option<u64>; 2];

    fn snapshot(&self, data: &Mem::Data) -> Self::State {
        self.0.snapshot(&data.balances)
    }

    fn apply(&self, data: &mut Mem::Data, before: Self::State, after: Self::State) {
        self.0.apply(&mut data.balances, before, after);
    }
}
```

Return `Accounts` from the action selection function. A nested structure
can project only a few votes or counters. Keep persistent owners in place.
The owner's read loan must protect everything selected. Shared cells and
interior mutation can bypass it. Use a separate protocol with explicit
validation for that kind of storage. The loan protects the record only.
Keep parent links stable during dispatch and verify any listener that
can detach or replace an owner.

For a streaming algorithm, variable-size plan or specialized storage update,
implement [`Prepare` and `Commit`](src/reducer.rs) directly. Implement
preparation generically for `A: Access` and commit only for a writable
scope. Both paths use the same dispatch, history and admission rules.
Measure the proposed optimization against matching installed work.

For example, an app that changes only a few fields in a large record can
return a small, owned `Plan` from a pure function. In its private
`Prepare::prepare` method the only Store operation is the read.

```rust,ignore
fn prepare(&self, action: &Action) -> Result<core::result::Result<Plan, Refusal>> {
    let data = self.memory.read()?;
    Ok(reduce(&data, action))
}
```

In this version the loan ends on return. Keep other writers away through
commit, bind the plan to the intended owner and check the actual fields
written by the application. Neither an owned plan nor a borrowed record
requires copying the whole record.

### Check the whole transition

The Rust types cannot exclude all side effects or guarantee faithful
equality, ordering and custom storage logic. Check that the selected values
match the intended action, application of the plan realizes the decision
and independent reads of unrelated data stay unchanged. Include refusals,
history capacity, post-write traps and other writers such as callbacks,
maintenance and listeners. If replay matters, verify the recorded action
including any transformation reproduces the same decision.
Read through the final public selector as well as the original binding.
A sibling that changes a parent link can leave the old record correct
while directing users to another record.

The generated `--example rechain` app ships an editable TLA+ rule and a
native comparison using the actual reducer. Extend its action set, replies
and independent readback for your app. A finite match only covers the
supplied observations. The [crate tests](src/reducer/replacement/tests.rs)
also exercise competing loans, mixed owners and typed refusals.

## Record and read hooks

A chain declares `Action`, `CONTRACT`, `record` and `read`. The defaults record the
canonical ICWire action and allow original reads. Custom hooks declare explicit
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

Certified tips publish V3 chain hashes through the shared Reactor scheduler.
Start the Reactor IC controller and pass its scheduler to `rechain::ic::start`
on install and restore. Reactor drives deferred publication and clears its
timers on drained shutdown. [Basic Rechain startup](../../../tests/canisters/rrt-rechain-basic/src/lib.rs#L77) ·
[Root lifecycle](../../../tests/canisters/rrt-rechain-basic/src/root/mod.rs#L187)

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
