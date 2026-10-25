# Test applications with PocketIC clients

Use the Rust `pocket-ic` crate or [pic-js](https://github.com/dfinity/pic-js)
for transport. Our application interfaces use bounded Wire. Reuse the
canister's target-independent DTOs and generated `.wire.json`; Candid helpers
are only for external protocols that require Candid.

## Rust

The repository pins `pocket-ic = "=16.0.0"` in the native
[application test crate](../tests/apps/Cargo.toml). Send an encoded argument tuple
through `update_call` or `query_call`, then decode the declared response directly:

```rust,ignore
use cdk_rsx::{Principal, wire};
use shop_canister::api::Listing;

let request = wire::encode(&(7u64,), wire::DEFAULT_LIMITS).unwrap();
let bytes = pic.query_call(canister_id, Principal::anonymous(), "listing", request).unwrap();
let listing: Option<Listing> = wire::decode(&bytes, wire::DEFAULT_LIMITS).unwrap();
assert_eq!(listing.unwrap().available, 20);
```

A zero-argument request is `()`, one argument is `(value,)`, and multiple
arguments form their tuple. A reply is its declared type: `u64`, `Option<Listing>`,
`Result<Success, Error>` or a tuple only when that is the actual return type.
Use the method's generated limits when it overrides the defaults. An IC rejection
and an application error inside a successfully decoded `Result` remain distinct.

## JavaScript

Use the shared [Wire PocketIC adapter](../tools/wire-client.mjs) with the generated
`.wire.json`. It invokes the generic schema-driven codec and the client's raw
query/update transport. There is no IDL factory or Candid compatibility wrapper.
Principal input nodes accept the adapter's documented principal objects; decoded
principals are canonical byte arrays. The [Wire guide](wire.md) specifies record
order, option/variant values, bigint fields and byte buffers.

Build and run the existing actual-canister suite from `ver1/` with
`bash tools/run-examples.sh`. It prepares wasm64 artifacts, installs separate
canisters and exercises public operations, traps, authorization, populated
upgrades and KEEP. See its [commands and evidence](../tests/apps/README.md).
Native domain tests use generated root/Actor access; actual endpoint and
installation behavior belongs in PocketIC tests.

## Memory and performance diagnostics

Inside a canister, `cdk_rsx::storage_statistics()` returns owned
`(all, retained, stable)` allocation/capacity statistics. Call it outside a
`root::read`/`root::with` scope; it acquires its own Store access. A test app can
map selected fields into an owned diagnostics DTO. The management canister's
`canister_status` supplies Wasm/stable capacity and overall canister metrics.
Keep diagnostic transport types outside frozen memory contracts.

Record allocated bytes separately from backing capacity/high water. Free blocks
can be reused without shrinking the backing extent; neither number measures
host RSS or a migration's temporary peak. Instruction counters need explicit
boundaries: a converter declaration alone is not the complete graph conversion.
Use the existing [benchmark runner](../../bench/README.md) for matched collection
measurements and its full per-operation memory/instruction tables.
