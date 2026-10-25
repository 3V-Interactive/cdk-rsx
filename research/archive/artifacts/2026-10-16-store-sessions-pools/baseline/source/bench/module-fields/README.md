# Rooted module fields

This canister measures the normal application path: a marked actor root attaches
one opaque child memory, startup wiring gives two transient clients the same
`Rc<Fields>`, and endpoint scopes call those clients sequentially. Neither client
knows the child's position in the persistent graph. Root contains only its
attachment and startup wiring.

The private child record owns two `u64` fields, a `BoundedString<64>`, a `Cell<u64>`
and a `Deque<u64>`. The `stable` build feature chooses the child and collection
placement; its constructor verifies actual persisted placement. The parent root
uses the ordinary retained attachment machinery in both builds.

`measure` runs scalar reads, scalar writes, Cell reads, Deque reads or Deque pushes
in batches of 1, 32 or 1,024 **client pairs**. Each pair invokes both injected
clients, so these correspond to 2, 64 or 2,048 field operations. Collection cases
fetch their current collection handle through the generated memory field on every
operation. Scalar writes assign values without an extra timed readback.

The body counter is IC `performance_counter(0)` around the complete
`root::read`/`root::with` scope, including acquisition and finalization. A second
counter covers the client loop. Candid preparation and complete post-call
verification are outside those intervals. Reads run in update endpoints to use
the same IC execution mode as writes, but acquire the immutable root capability.

Build both wasm64 placements with:

```sh
bash bench/module-fields/build.sh
```

The measured before/after harness and its frozen baseline application live in
`research/artifacts/2026-10-16-typed-rooted-production/module-fields/`. Each trial
freshly installs the canister; every measured call restores the same initialized
snapshot, with no warmup. Verification checks every persisted field and every
Deque value after each call. The baseline application uses the previous ordinary
whole-record `edit` operation for scalar assignment; the new application uses
the generated field setter. This intentional API change is recorded with both
complete app sources, rather than retaining a compatibility branch in the
production benchmark.
