# Public Wire SDK native qualification

Source handoff: `5b6e1152`, `a8d1e0b7`, `9c9a96c8`. This packet qualifies the
bounded public codec, generated metadata and native build boundary. Actual
canister calls, asynchronous ownership and KEEP use separate fresh-artifact
receipts; these native tests do not establish IC behavior or performance.

The local fork is based on the published `ic-wire 0.5.0` and exact
`ic-wire-derive 0.5.0`. Archive checksums, upstream commit and original source
hashes are in [UPSTREAM.json](../../../../ver1/crates/cdk-rsx-ic-wire/UPSTREAM.json).
The controlled decoder keeps resource/identity/full-consumption checks without
serializing decoded values again. Public endpoints use unframed native Wire;
internal framed methods keep their IDs and directions. Fixed management protocols
remain explicitly encoded by the management crate.

[qualification.json](qualification.json) records the overlapping test groups;
counts from repeated runs must not be added as unique tests. The final relevant
groups pass: 75 Rust tests/doctests before the optional-byte schema correction,
25 focused Rust cases including that correction, 40 Python build orchestration
cases, 101 positive/negative compile-contract checks, and three Principal
feature/authoring checks. Compressed logs retain the exact output.

The one-pass encoder tests verify a single Serialize visit, exact encoded bytes
against upstream, byte/traversal/allocation refusals, buffer ownership, cleared
partial output and successful reuse after errors. Existing nested and zero-size
sequence cases remain. Metadata tests verify declaration order, enum indices,
recursive references, constructor/resource rejection, and the Option tag around
serde_bytes fields, including aliases. Fallible growth caps requested output
capacity at the encoded byte allowance; the allocator may grant a larger physical
block. The budget is conservative visited-value accounting, not exact process
memory or a bound on arbitrary custom serializer work.

The selected-package, wasm64 dependency trees are preserved. The core SDK, Wire
facade and ordinary Quickstart target have no Candid, serde_json or inventory in
their normal/build dependency graph. Management alone keeps the required Candid
codec. Full-workspace Cargo metadata unifies features with native tooling and is
not a substitute for the selected-target graph. These graph receipts describe
main after the source handoff was integrated. [source-inputs.json](source-inputs.json)
pins the changed SDK/tool inputs: all match main except Cargo.lock, whose ordinary
application dependencies were removed by the separate examples lane.

Native commands used the pinned toolchain and a leased warm target:

```sh
source ver1/tools/env.sh
cargo test --manifest-path ver1/Cargo.toml --offline \
  -p cdk-rsx -p cdk-rsx-wire -p cdk-rsx-macros -p cdk-rsx-wasm \
  -p cdk-rsx-management --all-features --target x86_64-unknown-linux-gnu
python3 ver1/tools/test-build-app.py
python3 ver1/tools/check-codec-contracts.py
python3 ver1/tools/check-authoring.py
cargo tree --manifest-path ver1/Cargo.toml --locked --offline \
  --target wasm64-unknown-unknown -p cdk-rsx -e normal,build
```

The code checker used an explicit host `CARGO_BUILD_TARGET`; its fixed target path
was a symlink to the leased cache. All commands completed and that cache was
released. No canister server or guest build was started by this native gate.
