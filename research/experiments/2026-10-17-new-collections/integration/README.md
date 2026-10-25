# Four collections: public integration

This lane owns shared stable hashing, crate exports, scoped field projections,
the public private-slot alignment contract, author documentation and the
root/module composition fixture. Hash, Radix and Bloom authors own their
algorithms and specialized scoped methods. All implementations use Store's
public collection-author API.

`overlay/` originated against `d8635bf`. `freeze.py` composes the narrow author
diffs onto the accepted optimization commit `3c6aacb`, preserving its changes.
`combined-qualified.patch` and its manifest contain all 38 source/test/document
files used for the initial native qualification. **Apply the patch; never copy
an entire baseline Store file over the selected optimization.** The private-slot
layout remains unchanged; its public alignment constant exposes an existing
compiled author contract. Earlier `integration.patch` and `upgrades.patch` are
historical partial review snapshots, superseded by the combined manifest.

`combined.patch` is the final 38-file composition on `3c6aacb`.
`api-followup.patch` applies only after the qualified snapshot: it aligns Hash
method names and return values with Map/Set, adds a no-old-value-decode insertion
path and updates its tests. The other delta is hashing documentation precision.
`combined-manifest.json` identifies the exact source and composed result hashes;
`finalize.py` reproduces this combination in the ignored shadow directory.

`assemble.py` creates the ignored `native/` workspace from exact baseline Git
inputs and all author overlays, and records their hashes in `native-inputs.json`.
This is disposable qualification material, not another product implementation.
The central measurement owner grants shared-target build windows. Authors do
not edit canonical sources or race native/Wasm builds independently.

Shared `StableHash` has explicit deterministic projection/schema semantics.
Builtin scalars and bounded bytes/text use XXH64 seed zero without temporary
encoding allocation. Custom equality requires a compatible hash projection.
Options and tuples compose child projections. This contract is not Rust's
unspecified `Hash` stream and makes no adversarial collision-resistance claim.

The small hash reference harness was authorized independently: extracted Rust
`hash_bytes` matched the official XXH64 v0.8.3 C implementation for all 8,193
lengths from zero through 8,192 bytes. Source/compiler/output hashes and boundary
vectors are in `hash-reference/receipt.json`. Disposable binaries and downloaded
reference header were removed. The permanent unit tests cover stripe/tail
boundaries and nested custom equality projections.

The application fixture uses a private Catalog module with HashMap, HashSet,
RadixMap and BloomFilter. Catalog owns opaque Note handles, moves a Note between
HashMap and RadixMap inside one access scope, calls its public methods while
temporarily detached and verifies retirement after final removal. Root contains
only attachment construction and transient service wiring.

Native discovery passed: 48 Store unit tests, 364 Collections tests across 59
test binaries, 26 all-feature doctests and eight explicit compiled-contract
probes. Five probes failed with their intended `E0080` bounds/overflow diagnostic;
three valid cursor sizes compiled. `native-receipt.json` records exact inputs,
commands and logs, including the pruned isolated lockfile. Initial discovery
failed only two test constructors' type inference; the corrected complete suites
passed and the original transcript remains available.

The later scoped Hash API consistency pass is a separate source delta and needs
canonical requalification. Actual wasm64/PocketIC qualification and benchmark
results belong to the coordinated canonical phase. These native results do not
replace that phase or prove equivalence with the previous optimization baseline.
