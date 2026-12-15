# Bounded Wire interfaces

Use IC Wire for ordinary application and peer protocols. The SDK's
`#[cdk_rsx::update]` and `#[cdk_rsx::query]` endpoints use the Serde/Postcard
format from [IC Wire 0.37.3](https://crates.io/crates/ic-wire/0.37.3)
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

Typed requests, replies and constructors default to a **2 MiB encoded frame**
in each direction. `wire::LARGE_PAYLOAD_LIMITS` keeps its previous 2 MiB value.
A method can lower one or both byte caps independently. For example, a small
lookup can accept 1 KiB of arguments and allow a 64 KiB reply.

```rust
#[cdk_rsx::query(
    request_limits = cdk_rsx::wire::Limits::new(1024),
    response_limits = cdk_rsx::wire::Limits::new(64 * 1024),
)]
fn lookup(id: u64) -> Option<String> {
    (id == 1).then(|| String::from("first"))
}
```

The generated `.wire.json` records `requestBytes` and `responseBytes`.
When moving from IC Wire 0.34, replace Rust `Limits` struct literals with
`Limits::new(bytes)`. Preserve any smaller cap that belongs to the method.
Regenerate the client and runtime together. For a standalone payload, pass
`{schema, bytes}` to the new JavaScript codec. Keep each supported older
client with its original runtime and descriptor.

IC Wire 0.37.3 sets a ceiling of 1,048,576 visits per codec operation,
depth 64 and 128 MiB of conservative Rust allocation accounting. These
ceilings stay the same when you change the byte cap. One element can cost
several visits, even if it encodes to a single byte. Keep application bounds
for row counts and field lengths. Test the largest legal values on the intended
Wasm target before tightening the caps of a supported endpoint.
[SDK defaults](../src/lib.rs#L413) ·
[IC Wire limits](https://github.com/dragginzgame/ic-wire/blob/1350018e26724fe60f4953664d921f06fbc2d356/crates/ic-wire/src/limits.rs)

Generated replies first try a short stack buffer. Large replies normally use
IC Wire's owned encoder, which shares one visit budget across sizing and writing.
If that encoder exhausts its node allowance, RSX measures once and writes once
into a buffer of exactly that size. Each call enforces the full limits independently.
A size mismatch or another error rejects the reply before any bytes are sent.
The extra work applies only to dense replies that need this recovery.
Low-level `wire::encode`, peer calls and JavaScript clients have their own
traversal costs. Exercise both ends of a large exchange.

Choose a representation when you design a new endpoint.

- For opaque data use `wire::bytes::ByteBuf` or a byte field. A generated
  single ordinary `Vec<u8>` argument or reply also uses a byte span in Rust,
  preserving Postcard bytes and the original JavaScript number-array contract.
  JavaScript still traverses this list. Nested vectors, multi-argument tuples
  and custom evolving fields retain their existing Serde behavior.
- For large integer arrays, ordinary `Vec<u32>` uses an element count and
  variable-length integers. Small values often take less space this way.
  `wire::Packed<u32, 200_000>` instead checks the word count, writes a byte
  length and stores four little-endian bytes per word. The client receives
  a `Uint32Array`. `Packed::new(words)` returns an error above the declared
  element bound. Use `as_slice()` to borrow the words or `into_vec()` to take
  ownership. Packed data changes the contract. Add a new method or version
  for clients that already use an ordinary list.
- Page large collections of records. A byte cap alone cannot bound the number
  of fields the codec traverses.

A frame includes Wire framing and DTO metadata. Leave room for both and for
the IC message envelope when sizing file chunks. Verify the largest chunk
through the matching generated client on the intended target.
[IC message limits](https://docs.internetcomputer.org/references/resource-limits/#message-limits)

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
remaining 128 MiB allowance for visited Rust value sizes and text or byte spans.
IC Wire weights those visit charges by eight within the allowance. This is
conservative accounting, including for already-owned and borrowed values and
when the encoder can use stack output. It depends on the target's Rust layouts
and is separate from actual heap usage. A producer that visits each byte in a
large `Vec<u8>` can exceed the built-in node or allocation ceiling. For opaque
buffers, use `#[serde(with = "cdk_rsx::wire::bytes")]`.

For `wire allocation limit` or `wire nodes limit`, identify the rejecting method
and direction first. `Wire request rejected` occurs during Rust admission,
before the handler. `Wire reply rejected` occurs during Rust encoding, after the
handler returns. Read that build's `requestBytes` or `responseBytes` in
`.wire.json`, reproduce with the same value, and check the collection sizes.
Use a separate paged or bulk endpoint when existing clients depend on the
original representation. Generated TypeScript enforces the
advertised byte cap alongside IC Wire's built-in node and depth ceilings,
leaving native allocation accounting to Rust.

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

Quickstart explicitly gives `increment` a 400 KiB request allowance. For another endpoint
use its generated request byte limit plus one. Test the caller guard
separately with a valid frame from an unauthorized caller.

### Rehearse a maximum-size reply

The [full-page reply test](../tests/reply_budget.rs) uses the one-slot
frame emitted by an `evolve_reply` endpoint. It fills every row, uses
maximum-width fields and present tagged additions, and runs the same
scoped encode path as a generated reply. It decodes the complete result
and checks refusal just below the encoded byte cap. An ordinary typed reply uses
a `Fixed<Page>` inside that slot.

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

The root declaration's native `wire_interface()` generates `.wire.json`.
`cdk-rsx build` links its generated descriptor symbol independently of
the enclosing module's name or visibility, embeds it in `icp:public cdk-rsx:wire`,
validates methods/modes against exports, and publishes `.wire.ts` plus
application-named runtime files. The `.wire.runtime.mts` file is the SDK semantic
adapter; `.wire.codec.mts` is the official published TypeScript runtime. Node 24 or newer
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
`createMethodCodec(method, types, checks)`. All byte serialization and parsing
run in the official runtime. `createPayloadCodec({schema, bytes}, types,
checks)` is the separate standalone payload API, with `encode` and `decode`
methods. Its schema identifies the sparse top-level tuple or record.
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

The official JavaScript runtime enforces its encoded-byte, node and depth
limits. Those limits do not model native allocation accounting or JavaScript
heap usage. An unannotated Rust `Vec<u8>` produces a list whose JavaScript
value is a number array. A byte-buffer schema uses `Uint8Array`. Use
`cdk_rsx::wire::bytes::ByteBuf` or annotate a field with
`#[serde(with = "cdk_rsx::wire::bytes")]` for an opaque payload.
Codec construction freezes its metadata, top-level registry and reachable
schema nodes, arrays and field descriptors for the codec's whole lifetime.
Metadata must use own data properties; accessors reject. Construct a
new codec with new metadata to change a contract. Payload values are not frozen.
Custom validators remain trusted consumer code.

## Explicit controlled frames

[Tripwire](../../cdk-rsx-tripwire/docs/guide.md) is an experimental opt-in
performance format for fixed areas and lazy IC argument reads. Use it in
explicit performance experiments that read selected parts of a large message.

`wire::encode`/`decode` are unframed and accept explicit `Limits`.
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
