# Sparse memory32 address-cap probe

This fixture exercises the actual memory32 shared page provider, Nyxus and
ordinary transient allocation near the 65,535-page limit. Its generated root is
declarative; `probe/` owns the retained memory and registered transient runs.
The DTOs remain target independent, but invoking the allocation operations
requires a canonically prepared `wasm32-unknown-unknown` artifact.

Two ordinary 1 GiB allocations with 1 GiB alignment land at 1 GiB and 2 GiB.
A Nyxus byte vector then reserves 1 GiB minus 64 KiB at 3 GiB, ending exactly at
4 GiB minus 64 KiB. Each allocation is smaller than `isize::MAX`. Vector length
stays zero, and the owner initializes/reads only separate 64-byte head and tail
windows. No oversized Rust slice, whole-heap export, bulk fill or arbitrary
persisted pointer is used. The initial retained claim grows new Wasm pages;
later reuse transfers the run to the uninitialized transient allocator, avoiding
a GiB-wide retained re-zero operation.

The harness verifies these addresses and exact logical memory high-water, tiny
window reads and bounds rejection, allocation-capacity failure, rejected growth
beyond the module maximum, high-address release/reallocate/write trap rollback,
same-artifact KEEP with retained pointers, registered transient teardown, exact
high-run reuse across both allocators, and fresh writes after restoration.
The runtime callbacks use the standard generated lifecycle. This fixture does
not qualify cross-profile KEEP, changed schemas or all allocation sizes.

The Runtime capacity negative invokes the SDK's `GlobalAlloc` implementation
directly and returns its attempted address, which must be zero. Rust permits
unused ordinary allocation/deallocation pairs to be optimized away, including
assuming an infallible result; such a pair cannot establish allocator failure.
Positive transient runs still use ordinary `std::alloc` and retain their owning
handles across calls until explicit retirement or registered KEEP teardown.

Use one leased Cargo target and the pinned environment, following
[building](https://github.com/Neutrinomic/cdk-rsx/blob/65ea04622ab5eff96363deb167dad74b20bcdf95/docs/building.md) and [testing](https://github.com/Neutrinomic/cdk-rsx/blob/65ea04622ab5eff96363deb167dad74b20bcdf95/docs/testing.md):

```sh
source tools/env.sh
python3 cdk-rsx/ver1/tools/build-app.py \
  --manifest-path tests/canisters/memory-limit-probe/Cargo.toml \
  --wasm-target wasm32-unknown-unknown \
  --out-dir "$PWD/tests/tmp/memory-limit-artifacts" --name memory-limit \
  --offline --locked
node tests/pocketic/memory-limit-lifecycle.mjs \
  --source-root="$PWD" \
  --artifact="$PWD/tests/tmp/memory-limit-artifacts/memory-limit" \
  --pocket-ic="$POCKET_IC_BIN" --output="$PWD/tests/tmp/memory-limit-results"
```

The runner verifies the complete build receipt and memory profile, uses the
existing pinned PocketIC client and typed Wire client, and writes a result with
artifact/server hashes and bounded snapshots. It configures and reads back the
canister's `wasm_memory_limit = 4 GiB`; PocketIC's ordinary 3 GiB default would
prevent this test. The pinned JS convenience settings helper lacks this field,
so that one fixed management call uses Candid through its existing typed client.

Only 384 application payload bytes are initialized by initial allocation.
Provider controls and ordinary startup/endpoint pages add their own accesses.
The 4 GiB logical size includes untouched zero pages and must not be reported as
resident/touched payload. Sparse host files can have a large apparent length;
retain only the small result and normal builder artifacts, and let the harness
shut down its own PocketIC instance. Exact charged work and physical disk use
must be measured by the execution owner rather than inferred from logical size.
