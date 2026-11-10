# Minimal input preparation comparison

[CONTRACT.md](CONTRACT.md) defines the input paths, full-copy proof and exact
measurement scope. This fixture compares Wire with Tripwire through the normal
SDK endpoint lifecycle. It has an empty root and performs no storage operations.

`compute` prepares the entire body and runs a minimal consumer returning length
and first/middle/last bytes. It does not scan, hash or algorithmically consume all
bytes. Tripwire uses `BytesView::read_in(std::alloc::Global)` for one final body
Vec. IC and slice sources initialize it directly; custom sources can use the
zero-initializing default. Earlier zeroed results retain their frozen source
archives and are a separate baseline. Wire uses
ordinary typed decoding with a byte adapter. Its encoded argument input uses SDK
stack scratch through 128 encoded bytes and an owned buffer above that boundary;
its decoded body has ordinary ownership. `reject` and `prefix16` are supplementary
header rejection and selected-prefix profiles.

The build owner prepares separate `wire` and `tripwire` feature images through
the canonical SDK builder, runs native tests for both features, and captures the
Tripwire native layout helper. No SDK source is copied into this fixture.

```sh
node benches/protocols/tripwire-path/run.mjs \
  --wire /absolute/artifacts/wire \
  --tripwire /absolute/artifacts/tripwire \
  --layout /absolute/artifacts/layout.json \
  --pocket-ic /absolute/pinned/pocket-ic \
  --out /absolute/fresh/results
```

Artifact arguments accept a canonical directory, manifest or prepared Wasm path.
The runner verifies canonical hashes and frozen archived source receipts, then
uses the Wire runtime exported by the selected artifact. Tripwire host framing
is bound to actual native descriptors and schema hashes. It owns and closes one
pinned 6a9a75 PocketIC server using short RAM temporary storage. One warmup per
codec is excluded; each profile/size cohort then has eight physical updates per
codec in rotating order. Every response field is checked.

Results retain complete replicated instructions, actual page fees, encoded
payload sizes/hashes, recipes, raw traces and exact source/build receipts. Whole
call costs include reply framing and cleanup. Host tests and SourceSpy full-byte
comparisons run outside timed canister calls. No observer queries, extra profile
warmups or a body-counter substitution enter the measurements.

`node --test benches/protocols/tripwire-path/oracles.test.mjs` checks host oracles.
`node benches/protocols/tripwire-path/run.mjs --self-test --layout layout.json`
checks generated native layouts without building or starting a server. Rust
native tests are run by the sole Cargo owner. A failed benchmark preserves rows
and its failure receipt before closing its own server.
