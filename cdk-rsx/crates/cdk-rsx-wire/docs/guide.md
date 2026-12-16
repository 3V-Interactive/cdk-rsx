# Bounded Wire interfaces

Use IC Wire for ordinary application and peer protocols. The SDK's
`#[cdk_rsx::update]` and `#[cdk_rsx::query]` endpoints use the Serde/Postcard
format from [IC Wire 0.34.10](https://crates.io/crates/ic-wire/0.34.10)
through `cdk-rsx-wire`. Fixed IC protocols
such as management calls, HTTP transforms and HTTP gateway envelopes use their
IC-specified Candid contracts.
```rust,ignore
use cdk_rsx::Principal;
#[cdk_rsx::dto]
pub struct Transfer { pub destination: Principal, pub amount: u64 }
#[cdk_rsx::update]
fn transfer(request: Transfer) -> Result<u64, String> { /* application */ }
```

`#[cdk_rsx::dto]` is optional declaration sugar for `Serialize`, `Deserialize`
and `WireType`, using the SDK's Serde reexport. It preserves ordinary Serde/Wire
field attributes, existing derives and an explicit `serde(crate = ...)` setting.
It works on structs, enums and generic DTOs, with no options or new wire format.
Persistent storage still follows its engine's own contracts; this attribute adds
message codecs and interface metadata, not serialization to Nyxus collections.
Shared DTO crates without the SDK can keep the explicit derives.

The SDK generates a sparse tuple for the method parameters and a one-slot
sparse tuple for the declared return type. Generated clients pass the parameter
tuple and unpack the return value. An empty extension block costs one byte
per direction. The IC method name selects the contract.

Use `#[evolve]` on an argument or `evolve_reply` on the method to compose
a Wire-derived DTO inside the method tuple. Wire manages temporary extension
storage within the encoder's limits.
[Evolution conventions and examples](evolution.md)

Publish the generated schema and client with the service. Heavy16 qualifies
the sparse-root contract on a fresh fleet. SDK-produced application and
persistence payloads use the same sparse root. Rechain's V3 canonical header
commitment covers its established header field bytes, and its body commitment
covers the exact action bytes stored with each block.

`WireType` emits native-only interface metadata, not runtime Wasm type tables.
Descriptor generation shares exactly equal anonymous definitions across distinct
Rust DTOs. Field names, ordering, bounds and all other metadata must match;
explicitly named payload aliases remain exported. This only reduces descriptor
size and does not change typed Rust codecs or message bytes.
Use `cdk_rsx_wire::WireType` for shared DTO crates without the IC SDK. The derive
supports ordinary structs, tuples, enums, renames, and byte-buffer adapters.
Public integer fields must use explicit fixed-width types such as u32/u64 or
i32/i64. `usize` and `isize`, including nested aliases, have no `WireType`
implementation: their Wasm32 value ranges would disagree with the native
descriptor's 64-bit ranges. Internal indexes and persistent native fields may
still use pointer-sized types under their own target representation contracts.
Unsupported Serde representation changes fail metadata generation; custom
serializers need an explicit truthful `WireType` implementation or field
`#[wire(as = ActualWireType)]` declaration. This is a build-time contract, not
runtime inference. `Principal` uses its bounded raw bytes; `wire::Nat` and
`wire::Int` use canonical little-endian magnitude bytes (zero empty), with a sign
for Int. Negative zero and nonminimal magnitudes are rejected.

### Payloads outside typed methods

An HTTP body or another explicitly bounded binary payload may need a client
schema without being a typed canister endpoint. Register that payload only in
the host descriptor build:

```rust,ignore
#[cfg(not(target_family = "wasm"))]
cdk_rsx::interface::inventory::submit! {
    cdk_rsx::interface::PayloadType {
        package: concat!(env!("CARGO_PKG_NAME"), "@", env!("CARGO_PKG_VERSION"), ":", env!("CARGO_MANIFEST_DIR")),
        name: "PublicSnapshot",
        schema: <PublicSnapshot as cdk_rsx::wire::WireType>::wire_type,
    }
}
```

The descriptor exports that named alias in its existing `types` map. It adds no
method, poll, Wasm registry or runtime protocol branch. Registration is scoped
to the exact application package; duplicate names, conflicts with registered
types, invalid client identifiers and invalid schemas reject descriptor
generation. All payload schemas are collected before publishing their explicit
names; a name conflicting with any generated definition rejects even when their
schemas are equal. Method and constructor schemas are collected first, so registering
a payload does not renumber their existing reflected type identities.

## Limits and owned values

The endpoint owner chooses `request_limits` and `response_limits`. CDK RSX
supplies defaults, validates the chosen limits, and records them in the
generated `.wire.json`. IC Wire 0.34.10 meters Rust encoding and decoding with
those limits. Requests and replies can have different budgets.
[SDK defaults](../src/lib.rs#L415) ·
[IC Wire meter](https://raw.githubusercontent.com/dragginzgame/ic-wire/d8f36bf8a8e6a8fb0366db060241bc2816767d28/crates/ic-wire/src/meter.rs)

`wire::DEFAULT_LIMITS` allows **2 MiB (2,097,152 bytes) in each direction**.
`LARGE_PAYLOAD_LIMITS` remains available with the same values. The default
allows 17,825,792 node visits, depth 64 and 520 MiB of conservative Rust
allocation accounting. These are counters. Setting them does not allocate
520 MiB. Owned encoding charges both sizing and writing to one budget.

The byte cap covers the complete encoded frame. For example, a single
`Vec<u32>` containing 2,097,148 ones fills a 2 MiB reply with three bytes
for the count, one byte per integer and one byte for the empty extension
block. The same frame can hold 419,429 copies of `u32::MAX` at five bytes
each. Ordinary integer lists keep their variable-length encoding.

The [IC transport limits](https://docs.internetcomputer.org/references/resource-limits/#message-limits)
apply separately. For signed updates, leave room for the ingress envelope,
including signatures and delegations. Cross-subnet requests count the
method name as well as the argument. Replicated replies can use the full
2 MiB. A non-replicated query can opt into a larger response up to 3 MiB
if every caller supports it. Set `response_limits` to a constant such as
`Limits { bytes: 3 * 1024 * 1024, ..DEFAULT_LIMITS }` for a large byte buffer.
Keep replicated calls within their smaller bound.

Tighten either direction independently. This query accepts a small request
and keeps the default response budget.

```rust,ignore
const LOOKUP: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 1024,
    nodes: 256,
    allocation: 64 * 1024,
    depth: 8,
};

#[cdk_rsx::query(request_limits = LOOKUP)]
fn lookup(id: u64) -> Option<String> {
    (id == 1).then(|| "First entry".to_string())
}
```

To lower only the frame cap, use `Limits { bytes: 1024, ..DEFAULT_LIMITS }`.
Keep business limits on row counts and field lengths. Small encodings can
still take many visits or expand into large in-memory collections. Rehearse
each method's largest legal input and output on the intended Wasm target.

`request_limits` and `response_limits` must be target-independent constant
expressions, evaluating equally in native metadata and Wasm. Invalid
budgets fail compilation. Reply encoding completes under its budget before
appending any reply bytes.
`raw request exceeds endpoint byte allowance` means the encoded argument is
larger than the request byte cap. It traps before the argument copy. The
separate `wire allocation limit`, `wire nodes limit`, and `wire depth limit`
messages come from Rust Wire decoding. Malformed requests get a generic
decode trap.
The root attribute accepts `request_limits = INIT_LIMITS` for its constructor
tuple, using the same `Limits` type and compile-time validation. It defaults to
`DEFAULT_LIMITS`. Native metadata and initialization use the same declared
expression. Avoid target-dependent values such as `size_of::<usize>()` or
target-specific configuration when defining those limits.

The allocation meter reserves the full configured byte cap, then debits the
remaining allowance for visited Rust value sizes and text or byte spans.
IC Wire weights those visit charges by eight within the allowance. This is
conservative accounting, including for already-owned and borrowed values and
when the encoder can use stack output. It depends on the target's Rust layouts
and is separate from actual heap usage. Increasing `bytes` alone leaves less
room for visits. A producer that visits each byte in a `Vec<u8>` may need
more allowance. For opaque buffers, use
`#[serde(with = "cdk_rsx::wire::bytes")]`.

For `wire allocation limit`, identify the rejecting method and direction first.
`Wire request rejected` occurs during Rust admission, before the handler.
`Wire reply rejected` occurs during Rust encoding, after the handler returns.
Read that build's `requestAllocation` or `responseAllocation` in `.wire.json`
alongside the byte, node, and depth caps. Reproduce with the same value, then
adjust the allowance that refused it while keeping the tested business and
frame bounds. Generated TypeScript's byte, node, and depth checks leave the
native allocation check to Rust.

Decoding checks the budget before visitor allocations. Custom Serde code owns
work outside visited values and must serialize consistently across sizing and
writing passes.

Generated arguments require `DeserializeOwned`. Their input buffer can be
released while the decoded value remains owned across `await`. Decoding checks
full consumption and traversal bounds without a canonicalizing re-encode.

### Test a rejected Wire request

Start with a successful call, then change one thing. A generated client may
refuse a value before sending it. To test the installed decoder, encode a
valid request, damage the bytes, and send them through PocketIC as an
authorized caller. In Quickstart's `test/rehearse.mjs`, `seed` receives
`{baseline, call, pic, canisterId, sender}` from the local runner.

```js
const before = await call(baseline, 'count');
const increment = baseline.wire.increment;
const sendRaw = arg => pic.updateCall({canisterId, sender, method: increment.methodName, arg});
const truncated = increment.encodeRequest([1]).slice(0, -1);
await assert.rejects(sendRaw(truncated), /invalid or excessive evolving Wire arguments/);
await assert.rejects(sendRaw(new Uint8Array(400 * 1024 + 1)), /raw request exceeds endpoint byte allowance/);
assert.equal(await call(baseline, 'count'), before);
assert.equal(await call(baseline, 'increment', 0), false);
```

Match the relevant trap substring. PocketIC can add replica details around
it. These diagnostics describe the current SDK. Give clients a typed return
value for expected application refusals, as `increment(0)` does here.

| What the test exercises | Expected diagnostic |
| --- | --- |
| Malformed frame at a generated typed query or update, even with fixed arguments | `invalid or excessive evolving Wire arguments` |
| Malformed frame decoded directly by `argument_with_limits` | `invalid or excessive Wire arguments` |
| Frame larger than the endpoint byte allowance, checked before decoding | `raw request exceeds endpoint byte allowance` |
| Rust decoding budget exhausted | `Wire request rejected: wire allocation limit`, `Wire request rejected: wire nodes limit`, or `Wire request rejected: wire depth limit` |

Quickstart explicitly limits `increment` requests to 400 KiB so the test
can reach the canister before ingress admission rejects the request.
To test another method's refusal, use its byte limit plus one when that fits
the transport. Test the caller guard separately with a valid frame from an
unauthorized caller.

### Rehearse a maximum-size reply

The [full-page reply test](../tests/reply_budget.rs) uses the one-slot
frame emitted by an `evolve_reply` endpoint. It fills every row, uses
maximum-width fields and present tagged additions, and runs the same
scoped encode path as a generated reply. It decodes the complete result
and checks node and allocation refusals with the encoded byte cap held
constant. An ordinary typed reply uses a `Fixed<Page>` inside that slot.

Set `sdk` to the checkout's `cdk-rsx` directory or the extracted tools
bundle. After fetching its locked dependencies, run the test.

```sh
source "$sdk/tools/env.sh"
cargo test --manifest-path "$sdk/Cargo.toml" --offline --locked \
  -p cdk-rsx-wire --test reply_budget
```

For your app, use its actual DTOs, generated tuple shape and declared limits.
A length probe via `encoded_len` checks only sizing. Rehearse the largest
legal request and reply through the codec, then install on the intended Wasm
target and use its matching generated client.

Include wide integers, maximum UTF-8 byte lengths, present optional fields,
and the largest nested collections the app accepts. For a paginated read,
use normal app writes or peer traffic to fill a page and leave a second page.
Confirm that the full response decodes and the cursor continues correctly. If a
well-formed update can exceed the request byte cap, send it as raw bytes and
check that retained state is unchanged. The generated client enforces the
advertised byte cap. Repeat these checks when the shape or limits change.
[Installed request-limit example](../../../../tests/canisters/root-authoring-probe/README.md) ·
[Recall registry full-page replay](../../../../research/experiments/2026-11-28-ai-agent-app-trials/wave-4/xx19-product-recall.md) ·
[Controller status budget](../../../../research/experiments/2026-11-28-ai-agent-app-trials/release-replay/dispatch-pause.md#checks-without-a-workflow-fixture)

## Calls, clients, and artifacts

`Call::with_args(&tuple)` and `with_arg(value)` encode bounded Wire with
fixed argument slots inside the sparse root. A call without explicit arguments
sends the empty tuple. `with_args_with_limits` selects a peer-specific request
budget. `with_response_limits` caps successful callback bytes before copying
them and sets the subsequent decoding budget. Both use the ordinary default
unless the caller supplies a budget. Match the peer's large-payload direction
explicitly when needed. `Response::wire::<Return>()`
decodes a fixed reply slot. For nested evolving parameters or replies, use
`wire::evolve` with a corresponding Wire-derived request or reply tuple. A locally oversized response is an uncertain successful
peer execution, not a clean rejection authorizing a replacement effect.
Raw calls preserve exact supplied bytes, including required management messages.

### Save the bytes of a typed peer request

For a fixed-slot method such as `deposit(id: u64, image: ByteBuf)`, the
bytes that `Call::with_args_with_limits(&(id, image), limits)` would send
are the **payload** returned by `wire::encode(&(id, image), limits)`. The
payload already includes the sparse root. The IC supplies the method name.
For one parameter use `&(value,)`, including when the value is a tuple.
Encoding explicitly lets you handle a size error before recording an intent.

```rust
use cdk_rsx::{Principal, call::Call, wire::{self, Limits, bytes::ByteBuf}};

fn prepare(id: u64, image: ByteBuf, limits: Limits) -> Result<Vec<u8>, wire::Error> {
    wire::encode(&(id, image), limits)
}

async fn send_saved(peer: Principal, exact: Vec<u8>, reply: Limits) -> Option<bool> {
    Call::bounded_wait(peer, "deposit")
        .take_raw_args(exact)
        .with_response_limits(reply)
        .await.ok()?
        .wire::<bool>().ok()
}
```

Save the destination, method, operation ID and encoded bytes in the owner
before the first send. End the Store scope and pass an owned copy to
`send_saved`. Here `deposit` returns a fixed `bool`. On `None` keep the
operation unresolved. A retry sends the saved bytes to a peer that deduplicates
the operation by caller and ID and checks the payload. Passing the bytes to
`with_arg` would encode them again as a new argument. For evolving slots use
the [evolving peer recipe](evolution.md) to prepare the original bytes.

For requests that survive KEEP, declare the Wire policy on the owner that
interprets those bytes. For example, an outbox with its DTO and encoding
helpers in `src/outbox/request.rs` can include them in its existing
`src/outbox/memory/v1.rs` declaration.

```rust
#[cdk_rsx_store::memory(
    owner = crate::outbox,
    sources = [include_str!("../request.rs")],
    dependencies = [cdk_rsx::wire::WIRE_POLICY]
)]
pub struct Memory;
```

Keep the peer's argument schema and method meaning pinned too. Include
other serialization helpers in the owner's source closure if needed.
Before changing them, rehearse a pending retry under the successor.
See the [Store upgrade rules](../../cdk-rsx-store/docs/upgrades.md).

In an installed test, compare the saved bytes with the generated method's
`encodeRequest([id, image])` and check that two deliveries produce one effect.
See the [two-canister test](../../cdk-rsx/docs/peer-testing.md) for installing both peers.

The root declaration's native `wire_interface()` generates `.wire.json`.
`cdk-rsx build` links its generated descriptor symbol independently of
the enclosing module's name or visibility, embeds it in `icp:public cdk-rsx:wire`,
validates methods/modes against exports, and publishes `.wire.ts` plus
application-named runtime files. The `.wire.runtime.mts` file is the SDK semantic
adapter. The SDK generates `.wire.codec.mts` from the pinned IC Wire runtime
with an [opt-in for non-finite floats](#client-numbers-and-byte-buffers). Node 24 or newer
transforms both into the corresponding `.mjs` modules, which the generated
bindings import. No `.did` is generated
for our canisters. Tools that need the generic Wire codec without an application
descriptor can use the [Wasm tool's runtime exporter](../../cdk-rsx-wasm/README.md).
TypeScript uses the same native-only schema.

For a TypeScript frontend, keep the generated `.wire.ts` with both `.mts`
sources and both `.mjs` runtime modules. TypeScript resolves the `.mjs` imports
to the matching `.mts` sources for type checking.

The SDK adapter projects Principal, Nat and Int semantic values into upstream
schemas and composes request/response payload codecs as
`createMethodCodec(method, types, checks)`. The codec module handles byte
serialization and parsing. `createPayloadCodec({schema, bytes, nodes, depth},
types, checks)` is the separate standalone payload API, with `encode` and
`decode` methods. Its schema identifies the sparse top-level tuple or record.
Named payload registration emits a schema entry in the descriptor's `types`
map and a TypeScript type alias. Use the generated runtime's
`createPayloadCodec` with the schema that matches the producer's framing and
a reference to the named type inside it. For a payload encoded as one value
in a sparse tuple, use an `extension-tuple` schema with one `ref` item and no
outer extensions. The SDK stores no duplicate JavaScript codec.

The generic client codec uses arrays for tuples, objects for records,
`{tag, value}` for enums, `null`/`{some}` for options, `{ok}`/`{err}` for results,
`bigint` for wide integers and Nat/Int, and byte arrays for principals and bytes.
Transport adapters can turn only `k: "principal"` nodes into their Principal
object type. Unit is `null`, including the `value` of a unit enum case.
The JSON schema preserves the semantic difference between principals and
ordinary bytes. Low-level generated decoders can return records with a null
prototype. In Node strict assertions, spread a flat record into a plain
object or project the needed fields from nested records. Here `pending` and
`page` are decoded records.

```js
import assert from 'node:assert/strict';

assert.deepEqual({ ...pending }, { status: 'Pending', can_reconcile: true, attempt: 1 });
assert.deepEqual(
  page.tickets.map(({ order, summary }) => ({ order, summary })),
  [{ order: 17n, summary: 'Door does not close' }, { order: 23n, summary: 'Boiler pressure' }],
);
```

The generated JavaScript runtime enforces its encoded-byte, node and depth
limits. Those limits do not model native allocation accounting or JavaScript
heap usage.
Codec construction freezes its metadata, top-level registry and reachable
schema nodes, arrays and field descriptors for the codec's whole lifetime.
Metadata must use own data properties; accessors reject. Construct a
new codec with new metadata to change a contract. Payload values are not frozen.
Custom validators remain trusted consumer code.

### Client numbers and byte buffers

Plain Rust `f32` and `f64` use JavaScript `number`, including signed zero,
both infinities and NaN. A finite `f32` input must already fit exactly.
Use `Math.fround` when you intend to round it. JavaScript may change NaN
payload bits. Retain the original bytes for exact replay.

The SDK marks plain floats with `allowNonFinite: true` in the descriptor.
The [generator](../src/typescript.rs) extends IC Wire's two scalar checks
for this flag. The byte order, width and traversal budgets stay the same.
Float schemas without this flag remain finite-only, including earlier
clients, IC Wire's `FiniteF32` and `FiniteF64`, and packed finite words.
Regenerate clients before sending non-finite values.

An unannotated Rust `Vec<u8>` produces a list whose JavaScript value is a
number array. For an opaque `Uint8Array` payload, use
`cdk_rsx::wire::bytes::ByteBuf` or annotate the field with
`#[serde(with = "cdk_rsx::wire::bytes")]` or `#[serde(with = "serde_bytes")]`.
For a newtype enum variant, place the adapter on the variant or its sole field.
The Serde adapter writes a length prefix. On `[u8; N]`, both the client
and Rust require exactly `N` bytes. A plain `[u8; N]` uses a number array
without a length prefix. The derive rejects `#[wire(bytes)]` on its own
because that attribute cannot change Serde's encoding. A recognized byte
adapter determines the schema directly and cannot be combined with
`#[wire(as = ...)]`.

## Explicit controlled frames

[Tripwire](../../cdk-rsx-tripwire/docs/guide.md) is an experimental opt-in
performance format for fixed areas and lazy IC argument reads. Use it in
explicit performance experiments that read selected parts of a large message.

`wire::encode`/`decode` handle the ordinary sparse-root payload with
explicit `Limits`. Here “unframed” means there is no additional method envelope.
`encode_request`/`decode_request` and response counterparts add/check the existing
11-byte `IW`, method ID, direction envelope for controlled peer protocols.
Authentication and durable effect identity remain application responsibilities.
Use `#[update(raw, max_arg_bytes = CONST)]` on exactly `Vec<u8> -> Vec<u8>` when
that explicit contract owns its framing. The macro checks byte size before copy;
the handler must perform bounded Wire decoding and encode a bounded response.
Raw methods have separate compiler metadata and are excluded from the typed
interface. Custom typed `decode_with`/`encode_with` shortcuts are removed.

Root initialization uses its declared bounded Wire constructor tuple. Outer
management `install_code` messages retain the fixed IC protocol.
