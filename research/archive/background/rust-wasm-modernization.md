# Rust, Wasm and IC modernization opportunities

Research date: **16 October 2026**. Three independent read-only audits covered
Rust releases, IC/Wasm execution and our implementation. The audit below records
its starting observations and proposals. The subsequent implementation is now
qualified: see the follow-up at the end and the canonical whitepaper for the
current authoring model and executed qualification.

Everything before “Implementation follow-up” is the historical audit and its
proposals, including the old root syntax, mutable query access and handwritten
Candid descriptions. Those are not current instructions. Use
[convention](../docs/convention.md), the [whitepaper](../docs/ver1/design/kernel.md) and
[verification](../docs/ver1/docs/verification.md) for the current system.

## Baseline and recommendation

The stable Rust release verified for that audit was **1.99.1**, released 15 October 2026.
At the start of this audit our [Wasm build](../../../ver1/tools/wasm-retain/env.sh) pinned
`nightly-2025-11-07`. The [workspace](../../../ver1/Cargo.toml) defaulted to edition 2021
and resolver 2, while the forked CDK crates explicitly use edition 2024.
[Official release](https://blog.rust-lang.org/2026/10/15/Rust-1.99.1/).

Adopt one current, qualified compiler baseline, edition 2024 throughout, an
explicit resolver 3 and a declared language/library minimum. Pin the actual
nightly separately: `rust-version` does not encode nightly features. Resolver 3
belongs in the virtual workspace itself. This improves consistency and compiler
diagnostics; it does not establish a storage performance improvement.
[Cargo edition guide](https://doc.rust-lang.org/edition-guide/rust-2024/cargo-resolver.html).

Wasm64 remains Tier 3 without distributed precompiled standard-library artifacts.
The `core::arch::wasm64` intrinsics remain nightly-only under `simd_wasm64`.
Therefore this project still needs a pinned nightly and `build-std`; upgrading
stable Rust alone does not replace that pipeline. Keep abort/trap behavior.
[Target contract](https://doc.rust-lang.org/rustc/platform-support/wasm64-unknown-unknown.html),
[intrinsics](https://doc.rust-lang.org/core/arch/wasm64/index.html).

Recommended order: compiler/edition and final-Wasm validation, then application
authoring and compile-time diagnostics, then measured allocation/SIMD work.
The prototype does not need an old-compiler or old-API compatibility path.

## Authoring and build-time correctness

### Mark a file-based root module

Rust 1.99 stabilizes attribute macros on outlined modules. This permits a future
root declaration with this general shape:

```rust
// Proposed syntax, not an implemented cdk-rsx API.
#[cdk_rsx::root(/* typed initialization and access configuration */)]
mod root;
```

Keep `root/memory/v1.rs`, `v2.rs` and the current-version reexport. The attribute
could generate lifecycle and access wiring beside the module and replace the
separate `root!` invocation. An attribute on `mod root;` is not arbitrary
cross-file reflection: generated paths and traits still establish the concrete
memory contract, initializer and converter.
[Rust 1.99 language changes](https://doc.rust-lang.org/releases.html#version-1990-2026-10-01).

### Derive Candid from the endpoint types

Our [build script](../../../ver1/tools/wasm-retain/build-apps.sh) embeds handwritten
`.did` files. The former `check-candid.py` metadata check
verifies those bytes and absence of the removed interface query; it does not
prove agreement with the Rust endpoint signatures.

Generate the service description from typed declarations and embed it during
the build. A service/module macro or compiler-side generator could emit a
type-only descriptor. Current endpoint macros omit function bodies from native
builds, so a native extractor requires deliberate descriptor generation with the
same feature configuration. Signature drift should fail the build. No Candid
discovery query is necessary.

Also replace string-valued guard/codec paths in
[the endpoint macro](../../../ver1/crates/cdk-rsx-macros/src/export.rs) with Rust paths:

```rust
// Proposed syntax; remove the old string form when implemented.
#[update(guard = cdk_rsx::guards::controller)]
```

These functions are already type-checked after expansion. Direct syntax improves
spans, readability and tooling rather than supplying a previously absent proof.

### Read-only access and suspension diagnostics

Generated `root::with` currently supplies mutable Store access even to queries.
Add `root::read` backed by the existing read capability, so code cannot mutate
through the supplied query view. Scope the guarantee accurately: a caller that
separately reaches for a low-level mutable API is outside that capability.
See [root access generation](../../../ver1/crates/cdk-rsx/src/memory.rs).

Experiment with nightly `#[must_not_suspend]` on the hosted lease and relevant
mutation guards, denying the lint in our controlled build. It catches common
Store-across-await mistakes but has incomplete nested-type propagation. Keep
synchronous scoped access and actual call-boundary protection; this lint is an
additional diagnostic, not a complete effect system.
[Tracking issue](https://github.com/rust-lang/rust/issues/83310).

Static schema descriptors could also replace the vectors allocated by
`Record::schema()`. This is lower priority: inspection found no production
internal caller of that reflection API. Our field identities, recursive contract
hashes, codec bounds and map geometry already use compile-time evaluation.

## Useful recent Rust library features

| Feature | Availability | Application here |
| --- | --- | --- |
| `slice::as_chunks::<N>()` | 1.88 | Fixed-width record decoding with array types |
| `MaybeUninit` slice initialization/conversion methods | 1.93 | Carefully audited output buffers initialized by system calls |
| `slice::array_windows::<N>()` | 1.94 | Adjacent fixed-size key/reference inspection |
| `Box::into_non_null/from_non_null`, `Vec::into_parts/from_parts` | 1.99 | Explicit callback/allocation ownership at unsafe boundaries |
| Raw-pointer size/alignment/Layout APIs | 1.99 | Layout inspection without manufacturing references |
| Strict/exposed provenance operations | 1.84 | Make pointer/address conversions explicit in allocator and callback code |

Sources: [1.88](https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/),
[1.93](https://blog.rust-lang.org/2026/01/22/Rust-1.93.0/),
[1.94](https://blog.rust-lang.org/2026/03/05/Rust-1.94.0/),
[1.99](https://blog.rust-lang.org/2026/10/01/Rust-1.99.0/),
[provenance introduction](https://blog.rust-lang.org/2025/01/09/Rust-1.84.0/).

These APIs can simplify code and expose invariants to the compiler. Measure
instructions and memory traffic before claiming faster maps. In particular,
uninitialized storage cannot be passed to an existing safe `&mut [u8]` interface
as though it contained initialized bytes. Our
[system bindings](../../../ver1/crates/cdk-rsx-sys/src/lib.rs) already provide
`msg_arg_data_copy_uninit`, `msg_caller_copy_uninit` and related initialization
wrappers: reuse and audit those for system API reads. Store's memory interface
would need its own corresponding initialization boundary. Small principal reads
can use bounded stack buffers without this complexity. Larger message and map
buffers are candidates for avoiding redundant zeroing. See
[system API buffers](../../../ver1/crates/cdk-rsx/src/api.rs) and
[map reads](../../../ver1/crates/cdk-rsx-collections/src/map.rs).

Apply edition-2024 unsafe discipline to
[the platform allocator](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs): explicit
unsafe extern declarations, local documented unsafe blocks, and
`unsafe_op_in_unsafe_fn` enforcement. A provenance API does not automatically
prove the custom linear-memory arena sound. Persistent handles remain encoded
offsets and identities; native Rust pointer/container layouts do not become
upgrade-stable.

Async closures and `AsyncFnMut` are already used by serial timers. Let chains
already appear in call handling. Neither is missing modernization work.
Heterogeneous future registries still need type erasure; modern syntax does not
automatically remove their boxing.

Custom `Allocator`, const traits and generic const expressions remain
experimental. A custom allocator could improve bounded transient scratch
collections, but does not make `Vec<T>` a persistent upgradable collection.
Extend our existing associated constants and derives before depending on those
unstable type-system features.
[Allocator](https://doc.rust-lang.org/std/alloc/trait.Allocator.html),
[const traits](https://doc.rust-lang.org/unstable-book/language-features/const-trait-impl.html),
[generic const expressions](https://doc.rust-lang.org/nightly/unstable-book/language-features/generic-const-exprs.html).

## A modern IC-specific build tool

Replace the handwritten Wasm parser/encoder in
the former `prepare.py` with a Rust build tool using
`wasmparser` and `wasm-encoder`. Preserve controlled startup, data replay and
retained/transient separation. Validate complete instruction bodies against an
explicit feature profile; verify exact `ic0` import signatures, exports, memory
layout and metadata on the final artifact. Generic Wasm validity alone does not
prove our Store startup contract.
[Validator feature selection](https://docs.rs/wasmparser/latest/wasmparser/struct.Validator.html),
[reencoding support](https://docs.rs/wasm-encoder/latest/wasm_encoder/reencode/trait.Reencode.html).

Rust 1.96 removed the blanket Wasm `--allow-undefined` behavior. Preserve the
stricter linker behavior when updating; intentional system imports must be
explicit. Our existing `wasm_import_module = "ic0"` declarations fit that model.
[Rust Wasm linker change](https://blog.rust-lang.org/2026/04/04/changes-to-webassembly-targets-and-handling-undefined-symbols/).

The remote IC source inspected for this note is
`661a9806c9eef7106475c396e6348fba63e74066`, committed 15 October 2026. It is newer
than our local checkout; it does not establish the deployed version on any subnet.
[Pinned validation configuration](https://github.com/dfinity/ic/blob/661a9806c9eef7106475c396e6348fba63e74066/rs/embedders/src/wasm_utils/validation.rs#L1750).

| Wasm feature | Evidence / proposed policy |
| --- | --- |
| memory64, bulk memory | Accepted by inspected IC source; required by our current build |
| ordinary SIMD128 | Publicly supported; qualify and benchmark selected operations |
| tail calls, reference types | Enabled by inspected validator; qualify emitted artifacts before use |
| user multi-memory | Rejected; stable memory is not a second directly addressable application memory |
| relaxed SIMD | Disabled for determinism |
| exceptions, GC, function references, extended const | Disabled by inspected validator |

The public interface independently permits at most one declared user memory.
Wasm components, WASI and threads are not the canister execution contract.
[Canister module requirements](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#webassembly-module-requirements).

SIMD candidates include packed integer-key scans, byte comparisons and control
bytes for a future hash map. It does not eliminate tree navigation or stable64
copying. Compare IC instruction counts and pages touched on actual Store
workloads; native timing is insufficient.
[Official SIMD guidance](https://docs.internetcomputer.org/guides/canister-management/optimization/#webassembly-simd-rust-only).

Metering also matters: the inspected instrumentation charges wasm64 scalar and
SIMD loads/stores two instructions, and `i8x16.eq` one. Bulk copies additionally
incur length-dependent charges. Tail-call costs differ by instruction, so neither
bulk copying nor tail calls imply universally cheap execution. These are source
observations, not measurements of our collections.
[Pinned instruction costs](https://github.com/dfinity/ic/blob/661a9806c9eef7106475c396e6348fba63e74066/rs/embedders/src/wasm_utils/instrumentation.rs#L461).

Page locality remains central: Wasm growth units are 64 KiB, while replica memory
tracks stable source access in OS pages, 4 KiB on Linux, while its deterministic
tracker maps/meters 64-KiB regions. These are separate from requested copy sizes;
a lookup does not necessarily read 64 KiB. Keep keys compact and measure the
actual working set rather than assuming allocation grouping improves locality;
new compiler syntax does not substitute for these layouts. See the existing
[paging investigation](ic-execution.md).

## Qualification before adoption

First qualify the compiler, standard library and transformer together on every
example and the actual IC probes: sparse addresses above 4 GiB, nested retained
and stable graphs, root conversion, late failure rollback, DTS visibility,
callback trap cleanup, drain enforcement and timer restoration. Keep artifact
manifests tied to exact sources and tools.

Then add negative build cases for typed endpoint metadata, root declarations and
access diagnostics. Benchmark allocation and SIMD changes separately so their
effects remain attributable. Remove superseded APIs and build paths when a
replacement is adopted; do not keep compatibility modes for this prototype.

## Implementation follow-up

All local library and tool crates now follow the `cdk-rsx` package convention:
`cdk-rsx-store`, `cdk-rsx-store-derive`, `cdk-rsx-platform`, `cdk-rsx-bench`,
and `cdk-rsx-wasm`, alongside the six SDK fork packages. The generic
[`tools/build-app.py`](../../../ver1/tools/build-app.py) now generates Candid through
each selected application's native `root::candid()` descriptor function; there
is no fixed-package Candid-generator crate. See the
[independent-app build workflow](../../../docs/building.md).
Canisters import `cdk_rsx_store` directly. Generated macro paths, native contract
fixtures, lockfiles and CLI executable names use those package identities; no old
dependency aliases remain. Crate naming is separate from existing codec hash
domains and profile identifiers, so this packaging change needs no memory
conversion. Historical benchmark fingerprints retain their original source names.

The build policy separately checks package naming and the six forks' provenance
and removed runtime APIs. Applying fork-only rules to every `cdk-rsx-*` package
would incorrectly reject the Store's storage module and native build tools.
The four ordinary examples already used the current root/read/update model;
their refresh updates package references and documentation. Qualification fixtures
now explicitly document their raw lifecycle and deliberately invalid async tests.

The implementation now pins `nightly-2026-10-15` (Rust 1.101.0-nightly), uses
edition 2024/resolver 3 and a Rust 1.99 language/library minimum. The new root
attribute marks `pub mod memory;` inside `root/mod.rs`, preserving normal module
loading and inferring `memory::current`. This deliberately refines the earlier
illustrative `#[root] mod root;` shape: outlined modules do not supply file
contents to procedural macros, and the chosen form requires no source-file I/O.
The old `root!` API is removed.

Native-only typed descriptors generate revision-specific Candid, including root
arguments. The Rust `cdk-rsx-wasm` tool replaces the Python parser/transformer and
checks complete modules, exact IC signatures, metadata and method/mode agreement.
The exact private timer self-call is checked separately from the public service;
unknown reserved SDK exports and public declarations are rejected.
Application guard paths are ordinary Rust syntax. Query closures receive an
immutable Store. The controlled compiler enables the experimental suspension
lint; negative compilation cases establish its intended common-case diagnostic,
while existing runtime lease checks remain.

Principal reads now use stack storage. Variable-length system reads use existing
uninitialized-buffer copy helpers with an audited initialization boundary;
ordinary Store reads retain their initialized-slice contract. The compiler SIMD
experiment uses fresh PocketIC installations of identical Store workloads in
both placements; it compares the whole compiled module, including standard
library code, rather than isolating a vectorized map algorithm.

All ten application artifacts and three memory fixtures were rebuilt with the
new compiler and default SIMD128 profile and executed successfully in PocketIC
16.0.0. Tests cover actual V1→V2 conversion, retained/stable preservation and
rollback, sparse addresses above 4 GiB, three-round IC installation, queued-call
isolation, 64 callback-trap recoveries, stop/drain and timer restoration. The
updated native workspace passes 401 tests; invalid native and wasm64 authoring
fixtures fail during compilation. Source/artifact manifests and complete harness
hashes tie the reports to those runs.

The final matched SIMD experiment improves every measured operation in both
placements: hot reads use 5.25–5.29% fewer sampled instructions, varied reads
3.79–3.84%, replacements 0.83–0.90% and insertion 0.76–0.81%. The SIMD artifacts
are byte-identical to the default memory fixtures qualified above. SIMD128 is
therefore enabled in the one supported application profile. These are whole-module
instruction samples, not page-fault latency or universal collection speedups.
The [methodology](../benchmarks/native-guides/simd.md) and
[raw report](../benchmarks/native-results/ic-modern-simd.json) preserve exact flags,
source/artifact identity and three fresh-canister repetitions per configuration.

Final evidence and performance decisions are recorded in
[verification](../docs/ver1/docs/verification.md) and
[the whitepaper](../docs/ver1/design/kernel.md). Generated field projections are now
implemented by `MemoryContract` and typed service views. Custom Allocator use and
more extensive borrow diagnostics remain proposals, not consequences of the
compiler upgrade. Test counts and SIMD results above belong to that historical
compiler-adoption campaign; verification records current qualification.
