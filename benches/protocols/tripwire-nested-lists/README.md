# Typed nested orders and record lists

This small order intake fixture uses actual caller authorization, a nested
shipping address, and bounded lists of fixed or variable records. It selects one
line with `get`, then iterates all lines to validate quantities, compute exact
prices and tax, and digest every business field. It writes one aggregate only
after all validation succeeds. A zero spending limit rejects before selecting
the address or list. The persisted installer principal authorizes each call;
no caller identity is trusted from request bytes. This is a benchmark fixture,
with no payment effects or public deployment.

The typed API is used directly:

```rust
#[cdk_rsx::tripwire::message]
pub struct Order {
    address: Nested<Address>,
    items: List<Item, 128>,
}

let address = request.address()?;
let city = address.city()?.read_into(&mut city_storage)?;
let items = request.items()?;
let selected = items.get(index)?;
for item in items.iter() {
    let item = item?;
    let quantity = item.quantity();
    // Validate and accumulate before committing anything.
}

OrderArgs {
    address: AddressArgs { postal_code: 8001, city: "Zürich", street: "42 Rust Road" },
    items: &[ItemArgs { sku: 1000, quantity: 2, unit_price: 123, taxable: true }],
}.encode_into(&mut destination)?;
```

There is no nested-byte adapter, per-element owned DTO, asynchronous loan, or
second host implementation of the nested codec. Child views own their compiled
headers and borrow the original source. The native `packets` CLI uses generated
Rust Args for both Tripwire and Wire requests. Host oracles independently check
the exact totals, tax, selected SKU, full-field digest and committed revision.
Replies use each codec's ordinary contract; the Tripwire reply is fixed scalars.

Native tests cover every benchmark count plus zero, count caps, directory
ordering and bounds, truncated outer/nested/child frames, invalid bool/UTF-8,
last-line business failure, full primitive widths, direct final encoding,
zero-width lists, source reads on early rejection and children retained past
local parent views. A compile-fail example forbids escaping the source callback.
The actual IC run verifies unchanged state after every rejected or trapped
malformed input, and after calls from a different actual sender.

Prepare separate `wire` and `tripwire` canonical images with the SDK builder,
run native tests for each feature, then capture the native packet manifest:

```sh
cargo run --manifest-path benches/protocols/tripwire-nested-lists/Cargo.toml \
  --locked --offline --features tripwire --bin packets -- /absolute/packets.json
node benches/protocols/tripwire-nested-lists/run.mjs \
  --wire /absolute/wire-artifacts --tripwire /absolute/tripwire-artifacts \
  --packets /absolute/packets.json --pocket-ic /absolute/pinned/pocket-ic \
  --out /absolute/fresh/results
```

The runner verifies canonical artifact hashes and archived sources, reuses the
existing pinned PocketIC trace harness, owns and closes one private server, and
records eight physical calls for each codec/kind/profile/count cohort. Counts
are 1, 8, 32 and 128; full consumption and early rejection use the same packets
apart from the spending limit and unique request ID. One warmup per codec is
excluded. Functional probes run after measured calls. Complete call instructions
and actual heap page fees are primary; the reply's body instruction counter
excludes SDK input/reply/cleanup and includes its own instrumentation. No Wasm
size optimization or whole-application performance claim is made.

Run `node --test benches/protocols/tripwire-nested-lists/oracles.test.mjs` for the
independent host oracle checks. Native/IC receipts belong in
`research/experiments/2026-10-29-tripwire-typed/`.
