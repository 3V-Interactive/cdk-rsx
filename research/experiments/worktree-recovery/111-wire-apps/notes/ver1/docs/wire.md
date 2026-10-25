# Bounded Wire interfaces

Ordinary `#[cdk_rsx::update]` and `#[cdk_rsx::query]` endpoints use the pinned
`ic-wire` native Serde/Postcard codec. There is one public format and no Candid
reader, fallback, schema negotiation, or saved-request conversion. Fixed external
IC protocols such as management calls and HTTP transforms retain the Candid
bytes required by the IC; that codec lives in `cdk-rsx-management`, not the core
SDK dependency graph.

```rust,ignore
use cdk_rsx::{Principal, WireType};
use serde::{Serialize, Deserialize};
#[derive(Serialize, Deserialize, WireType)]
pub struct Transfer { pub destination: Principal, pub amount: u64 }
#[cdk_rsx::update]
fn transfer(request: Transfer) -> Result<u64, String> { /* application */ }
```

A request encodes the function's parameter tuple: `(request,)`, `(a, b)`, or
`()`. A response encodes the declared return value directly. The IC method name
selects the contract, so public payloads have no redundant method envelope.
Struct fields and enum indices follow their Serde declaration order. Changing
that order changes the protocol. Peers update contracts together and preserve
exact retained retry bytes; no compatibility reader is generated.

`WireType` emits native-only interface metadata, not runtime Wasm type tables.
Use `cdk_rsx_wire::WireType` for shared DTO crates without the IC SDK. The derive
supports ordinary structs, tuples, enums, renames, and byte-buffer adapters.
Unsupported Serde representation changes fail metadata generation; custom
serializers need an explicit truthful `WireType` implementation or field
`#[wire(as = ActualWireType)]` declaration. This is a build-time contract, not
runtime inference. `Principal` uses its bounded raw bytes; `wire::Nat` and
`wire::Int` use canonical little-endian magnitude bytes (zero empty), with a sign
for Int. Negative zero and nonminimal magnitudes are rejected.

## Limits and owned values

`wire::DEFAULT_LIMITS` allows 2 MiB encoded bytes, 32 MiB conservative allocation
accounting, 1,048,576 visited nodes, and depth 64. These are SDK defaults, not a
claim that every IC context has the same transport cap. Override them explicitly:

```rust,ignore
const RESPONSE: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 3 * 1024 * 1024,
    allocation: 64 * 1024 * 1024,
    nodes: 4 * 1024 * 1024,
    depth: 64,
};
#[cdk_rsx::query(response_limits = RESPONSE)]
fn download() -> Vec<u8> { /* bounded application result */ }
```

`request_limits` and `response_limits` must be constant expressions. Invalid
budgets fail compilation. Input byte admission precedes the IC argument copy;
reply encoding completes under its budget before appending any reply bytes.
Traversal accounting is not actual total heap/RSS or an instruction budget.
Custom Serde implementations remain trusted for work outside visited values.
A plain `Vec<u8>` is a sequence and can hit its node bound before its byte bound;
use `#[serde(with = "cdk_rsx::wire::bytes")]` for byte-buffer DTO fields.

Generated arguments require `DeserializeOwned`. Their input buffer can be
released while the decoded value remains owned across `await`. Codec allocation
scopes never reset or invalidate escaped values. Decode checks full consumption
and traversal bounds without a canonicalizing re-encode.

## Calls, clients, and artifacts

`Call::with_args(&tuple)` and `with_arg(value)` encode bounded Wire.
`with_args_with_limits` selects a peer-specific request budget.
`with_response_limits` caps successful callback bytes before copying them and
sets the subsequent decoding budget. `Response::wire::<Return>()` decodes the
actual return value. A locally oversized response is an uncertain successful
peer execution, not a clean rejection authorizing a replacement effect.
Raw calls preserve exact supplied bytes, including required management messages.

`root::wire_interface()` generates `.wire.json`. Canonical `build-app.py` embeds
it in `icp:public cdk-rsx:wire`, validates methods/modes against exports, and
publishes `.wire.ts` plus application-named runtime files. No `.did` is generated
for our canisters. The Wasm tool commands are `prepare --wire-interface`,
`check-wire`, and `wire-bindings`. TypeScript uses the same native-only schema;
the plain JavaScript runtime is generated from its TypeScript source.

The generic client codec uses arrays for tuples, objects for records,
`{tag, value}` for enums, `null`/`{some}` for options, `{ok}`/`{err}` for results,
`bigint` for wide integers and Nat/Int, and byte arrays for principals and bytes.
Transport adapters can turn only `k: "principal"` nodes into their Principal
object type. Unit is `null`. The JSON schema preserves the semantic difference
between principals and ordinary bytes.

## Explicit controlled frames

`wire::encode`/`decode` are unframed and accept explicit `Limits`.
`encode_request`/`decode_request` and response counterparts add/check the existing
11-byte `IW`, method ID, direction envelope for controlled peer protocols.
Authentication and durable effect identity remain application responsibilities.
Use `#[update(raw, max_arg_bytes = CONST)]` on exactly `Vec<u8> -> Vec<u8>` when
that explicit contract owns its framing. The macro checks byte size before copy;
the handler must perform bounded Wire decoding and encode a bounded response.
Raw methods have separate compiler metadata and are excluded from the typed
interface. Custom typed `decode_with`/`encode_with` shortcuts are removed.

Raw lifecycle adapters retain their explicit `init_decode`/`init_max_arg_bytes`
and `upgrade_decode`/`upgrade_max_arg_bytes` contract. Otherwise initialization
and upgrade arguments use the ordinary bounded Wire tuple. Outer management
`install_code` messages remain the fixed IC protocol.
