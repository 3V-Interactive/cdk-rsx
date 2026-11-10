# Why identical messages can have different Candid costs

The heap fixture does **not** retrieve or serialize its application maps through
Candid. Its lookups call ordinary `std::collections::BTreeMap::get`, and its writes
call `insert` ([heap.rs](../../../bench/app-scenarios/rsx-canister/src/heap.rs#L10)).
The generated endpoint decodes its arguments, calls the business function, then
encodes only that function's result
([export.rs](../../../ver1/crates/cdk-rsx-macros/src/export.rs#L252)).

All controls share the same business argument and reply types:

- Transfer takes four `u64`s and returns a small `Decision` variant.
- Checkout takes two `u64`s and three SKU IDs, returning the same `Decision`.
- Preview takes the same argument shape and returns the requested balance, three
  optional stock counts, price and optional receipt.

See the [typed endpoints](../../../bench/app-scenarios/rsx-canister/src/lib.rs#L17),
[shared DTOs](../../../benches/app-scenarios/protocol/src/lib.rs#L14) and
[actual runner dispatch](runner/src/frozen_helpers.rs#L93). The run checked equal
actions, replies and affected state across controls. Re-encoding the recorded
values with installed `didc 0.5.3` and those declared types gives 42-byte transfer
requests, 52-byte checkout/preview requests, 74-byte transfer/checkout replies,
and 75/83-byte preview replies (four missing-stock / 28 complete-stock replies).
These are local reconstructions, not an additional packet capture.

## The shared allocator is in a different state

Every RSX control uses the **same** `RuntimeAllocator`: the
[root macro](../../../ver1/crates/cdk-rsx-macros/src/root.rs#L228) installs the
[global allocator](../../../ver1/crates/cdk-rsx/src/memory.rs#L59). This is also the
allocator used by ordinary `Vec`, `Rc` and `std::BTreeMap` allocations.

The heap control populates three ordinary maps with 100,000 accounts, 100,000
stock rows and 10,000 receipts. Their nodes remain live between calls in that
allocator ([population](../../../bench/app-scenarios/rsx-canister/src/heap.rs#L57)).
Retained/stable controls put their collection nodes in separate Store-managed
storage ([memory definition](../../../bench/app-scenarios/rsx-canister/src/market/memory/v1.rs#L1)).
They still use the ordinary allocator for temporary runtime/Candid work.

Candid 0.10.38 itself creates and destroys temporary structures: `src/ser.rs`
contains `ValueSerializer::value: Vec<u8>` and `TypeSerialize`'s type-table vectors,
`BTreeMap`, type environment and result buffer (lines 84–94 and 239–257).
`IDLBuilder::new` also clears its Candid type memo environment (lines 21–29).
`src/de.rs:349–389` parses the message type table and constructs its `Rc`-owned
type environment and argument-type queue. These are Candid's own structures;
they are not the application's account/stock/receipt maps.

Our allocator selects a size bin with bounded bitmap operations; it does **not**
scan the heap ([selection](../../../ver1/crates/cdk-rsx-platform/src/transient.rs#L69)).
Allocating, splitting, freeing and coalescing nevertheless read/write the chosen
block and nearby/free-list headers
([release](../../../ver1/crates/cdk-rsx-platform/src/transient.rs#L111),
[free-list and split operations](../../../ver1/crates/cdk-rsx-platform/src/transient.rs#L263)).
Long-lived map nodes can therefore change where Candid's temporary blocks and
allocator metadata are touched. On the IC, newly touched/dirtied memory regions
can add metered instruction charges at those operations, even for a tiny message.

## What the measurement establishes

The phase probes establish that the heap fixture incurs 74.65–84.77% of its
measured endpoint instructions inside the reviewed Candid intervals. The
retained fixture incurs 4.56–5.34%. The intervals include internal allocation,
cleanup and memory-tracking charges; no application map access lies inside them.

The source establishes a concrete way for live ordinary-heap state to affect
serialization cost. It does **not yet identify** the exact allocation/free sites,
number of regions touched, fragmentation pattern, or split between ordinary Wasm
instructions and memory-tracking charges. Calling the whole difference a pure
Candid algorithm cost, a linear heap scan, or a database serialization cost would
be unsupported. The next focused attribution would count allocator operations
and touched addresses inside these already-qualified phase boundaries.
