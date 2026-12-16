# Evolve a Wire interface

Canisters and callers can upgrade independently when their request and reply
schemas stay compatible. Compatible additions keep the Candid-style
behavior of filling in missing optional values and skipping unfamiliar fields.
Each call still takes a single round trip. The canonical build emits schema
metadata for client generation and offline compatibility checks. Messages
carry Postcard values. A present extension carries a compact numeric ID, a
length, and its value. Readers skip unknown IDs by length. An empty extension
block costs one byte at each evolving record or tuple, and omitted extensions
add no entries. Keeping schema descriptions in host tooling leaves the Wasm
codec to process values and extension blocks.

## Choose the application lifecycle

New applications start as prototypes. Replace superseded message formats,
update their callers together, and reinstall disposable local canisters when
their saved state must be replaced. After the user declares production, record
which shipped client and peer contracts each change must preserve. If an
existing ICP deployment's status is unclear, ask the user whether it has
entered production before choosing a compatibility or reinstall path.
[Application evolution policy](../../../../docs/evolution.md)

Wire compatibility governs messages exchanged by clients and peers. Store
KEEP admission governs whether new Wasm can reopen persisted state. Test each
boundary when a release changes both. For a source KEEP, follow the installed
root's controller procedure.
[Store upgrades](../../cdk-rsx-store/docs/upgrades.md) ·
[Pause outgoing dispatch for KEEP](../../cdk-rsx/docs/dispatch.md)

## Declare evolving types in V1

Typed `#[cdk_rsx::query]` and `#[cdk_rsx::update]` methods automatically use
sparse request and reply tuples. The SDK decodes the request before calling
your Rust function and encodes the returned value. Its generated TypeScript
client handles the same framing.

From the first supported release, use `#[derive(ic_wire::Wire)]` on the DTOs
you intend to evolve. Add the same exact IC Wire version the SDK uses to your
app's `[dependencies]`.

```toml
ic-wire = "=0.34.10"
```

Update any direct `=0.34.0` pin, including in an older Rechain project,
and refresh the app lockfile alongside the SDK upgrade. Cargo must resolve
one `ic-wire` package that the app and SDK share. Mark each
evolving argument with `#[evolve]` and use `evolve_reply` for an automatically
encoded evolving return value. Ordinary SDK `WireType` DTOs
keep their fixed Serde layout inside those method tuples. Use
`cdk_rsx::wire::evolve::Fixed<T>` to preserve the ordinary Serde layout of a
field inside an evolving DTO. For example, a field
`refusal: Fixed<Option<Refusal>>` can wrap a regular SDK DTO and take the
values `Fixed(None)` or `Fixed(Some(refusal))`.

A DTO that implements both `WireType` and `ic_wire::Wire` can appear in
both layouts, even within one method. For example, a query with an ordinary
`item: Shared` argument and `evolve_reply` on a `Shared` reply adds an inner
extension block only on the reply. The generated client follows the layout
of each argument and reply independently.

A recursive Serde DTO such as `Tree { children: Vec<Tree> }` can be used
as `Fixed<Tree>` or `Fixed<Vec<Tree>>`. The `WireType` derive supplies named
references for recursive fields. For a hand-written recursive `WireType`,
use `registry.define_wire_type::<Self>(...)` so the generator can resolve
references inside a fixed container. Encoded values still have to fit the
[endpoint limits](guide.md#limits-and-owned-values), including depth.

```rust
#[derive(ic_wire::Wire)]
struct GetPost {
    post_id: u64,
}

#[derive(ic_wire::Wire)]
struct GetPostReply {
    found: bool,
}

#[cdk_rsx::query(evolve_reply)]
fn get_post(#[evolve] request: GetPost) -> GetPostReply {
    GetPostReply {
        found: request.post_id == 42,
    }
}
```

If the app gets IC Wire through the SDK alone, use
`#[derive(cdk_rsx::wire::upstream::Wire)]` with
`#[wire(crate = "::cdk_rsx::wire::upstream")]`. The string gives the upstream
derive a Rust path to the SDK's reexport of the same crate. The derive
otherwise emits paths under `::ic_wire`, which a direct dependency supplies.

The derive writes an extension block from V1 even when the types have only
core fields. Switching an existing fixed DTO to this layout changes its
bytes. Coordinate that switch with its callers before relying on independent
upgrades.

## Add fields in V2 and later

Edit the original declarations in place. Keep the method name, mode, and
parameter types stable. In V2, add one tagged field to each type.

```rust
#[derive(ic_wire::Wire)]
struct GetPost {
    post_id: u64,
    #[wire(id = 1)]
    include_comment_count: Option<bool>,
}

#[derive(ic_wire::Wire)]
struct GetPostReply {
    found: bool,
    #[wire(id = 1)]
    comment_count: Option<u32>,
}
```

The V2 handler treats a missing `include_comment_count` as `None` and can
return `Some(count)` when it has a count to report. A V1 caller reads `found`
and skips the new reply field. A V2 caller reading a V1 reply sees
`comment_count: None`. In V3, an additional request field such as
`include_author: Option<bool>` can use `#[wire(id = 2)]`.

Use fresh positive IDs within each record and preserve the meaning and wire
type of every published ID. Two different records can each use ID 1. Keep
untagged core fields in their original order and preserve their types. An
untagged addition changes that positional core, even if its Rust type is
`Option<T>`. To stop sending an optional field, keep its ID reserved and
write `None`. Keep the schema declaration if supported code still uses it.

## Append a tuple slot or evolve a nested value

For a tuple struct, keep the published positions and append an optional
tagged slot. The ID is its one-based position in the full tuple. This V2
appends a slot to the V1 `Page(u32, bool)`.

```rust
#[derive(ic_wire::Wire)]
struct Page(u32, bool, #[wire(id = 3)] Option<u16>);
```

Append consecutive IDs for later slots. Keep unused published slots in the
schema and send absence. V2 reads a missing slot as `None` and V1 skips a
present slot it does not know. The SDK generates the outer method tuple,
so put appendable slots in a Wire-derived DTO instead of adding parameters
to the method signature.

Record and tuple additions follow the same rules inside lists, arrays,
options, results, and other Wire-derived records. Give each nested DTO
its own `Wire` derive and declare additions at that DTO. For example,
adding a tagged field to a `Filter` inside a list of filters gives each
element its own optional value. Missing or unknown extensions leave the
element's known fields and siblings readable.

## Choose an open variant and its recovery boundary

Use a stable numeric ID per case when the protocol declares an open variant.
Old cases remain readable. An old reader maps an unfamiliar case in an
optional `OpenSlot` to `None` at that slot. For a required
`OpenSlot<'a, State, true>`, an unfamiliar case clears the nearest declared
`RecoverSlot`. That branch becomes `None` and decoding continues to check the
known siblings. A required unknown case with no recovery boundary reports
incompatibility. Malformed known values, invalid lengths, and exhausted
limits still fail decoding.

Declare open slots and recovery through IC Wire's explicit projection API.
Use `Evolve` for the case declaration and `RecoverSlot::project` for the
bounded optional branch. Ordinary Rust `Option<T>` still encodes absence
and presence through Serde. Declaring a recovery boundary takes an explicit
projection, including `decode_extensions_in` if a missing required
extension should drop that branch.
[IC Wire open-slot and recovery examples](https://github.com/dragginzgame/ic-wire/blob/d8f36bf8a8e6a8fb0366db060241bc2816767d28/docs/design/evolution.md#choose-where-recovery-is-allowed)

## Check both message directions before upgrading

Read the table from the perspective of the service upgrade. The same
rules apply to fields inside nested values.

| Change in V2 | V1 request read by V2 | V2 reply read by V1 |
| --- | --- | --- |
| Add an optional tagged record field | V2 supplies `None` | V1 skips the new field |
| Append an optional tuple slot | V2 supplies `None` | V1 skips the new slot |
| Add an open variant case | V2 accepts existing cases | An unfamiliar case clears its optional slot or the nearest declared recovery branch. A required case outside recovery is incompatible. |
| Add a required tagged record field | Incompatible if V1 omits it, unless an explicitly recovering projection can drop that branch | V1 skips the new field |

A required named extension uses `#[wire(id = N, required)]` on a
non-optional field. A new client that requires a field in a reply cannot
read a V1 reply that omits it without a declared recovery boundary. Keep
new request fields optional while old callers can still send that request.

Keep the shipped `.wire.json` descriptor, generated client, runtime and codec
together for each supported release. Build the candidate and test V1 requests
against the V2 reader and V2 replies against the V1 reader. Also test V2
requests on V1 and V1 replies on V2 when new callers must work with old
services.
Exercise present and missing extensions, expected branch loss, and malformed
known values. Seed V1 and V2 for their largest legal requests and replies,
including full pages where applicable. Replay each supported client and
service pairing with the client's original runtime files and published caps.
A wire-compatible addition still needs the new reply to fit the supported
V1 client's budget with the field present.
The 2 MiB default applies to newly generated clients. Previously shipped
clients still enforce their original limits, often 400 KiB. Keep replies
within their caps using pagination or an explicit response limit until
clients have upgraded. Keep requests within the old service's limits while
calling older deployments.

An update can commit even if the caller cannot decode its reply. For
example, a 400 KiB create request can produce a larger reply when the
service returns the new ID alongside the submitted value. Before raising
a reply cap, update the callers or keep the existing method bounded and
offer the larger response on a new method. If an old client reports a
local decode error, check the operation's status or use the application's
deduplication mechanism before retrying.

Use the same checks against each supported baseline for V3 and later.
[Populated endpoint rehearsal](guide.md#rehearse-a-maximum-size-reply) ·
[Client and artifact generation](guide.md#calls-clients-and-artifacts) ·
[Host codec tests](../tests/client-runtime.mjs)

Export one reviewable contract per completed build receipt:

```sh
cdk-rsx wire manifest artifacts/forum.manifest.json > forum.wire-contract.json
```

The command verifies the completed outputs and checks the descriptor against
the embedded metadata and deployed Wasm exports. The export preserves SDK
method modes, the zero-byte framing header, per-direction payload and native
allocation limits, and the original domain metadata alongside the lowered IC
Wire schemas. It also records the constructor and the names and modes of raw
methods. Compare the snapshots from successive builds to review changes.
The IC Wire `evolution-upgrade` qualification example takes a different input
format. It compares old requests against new readers and new replies against
old readers and reports tolerated data loss separately.
[Upstream manifest comparison](https://github.com/dragginzgame/ic-wire/blob/d8f36bf8a8e6a8fb0366db060241bc2816767d28/docs/design/evolution.md#check-upgrades-from-shipped-metadata)

The release bundle's `examples/quickstart` runs both controls with generated
clients on populated KEEP upgrades. A required request field rejects the
original writer. An optional reply field fits on a short page and exceeds
the original client's cap on a full page. The supported successor makes the
new request field optional and sends the expanded reply only on request.
[Run the packaged Wire rehearsal](../../../../tests/canisters/quickstart/README.md#rehearse-wire-evolution-with-the-original-client)

For Rust inter-canister calls with nested evolving DTOs, share Wire-derived
request and reply tuple types. Use `wire::evolve::encode_payload` with
`Call::take_raw_args`, set the callback limit via `with_response_limits`,
and decode `Response::into_bytes()` with `wire::evolve::decode_payload`.
`Call::with_args` and `Response::wire` use fixed inner values. Keep the
original bytes for durable peer retries.
