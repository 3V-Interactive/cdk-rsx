# Toolchain and backend opportunities

The implemented pipeline uses Rust derives and attributes, a pinned nightly
compiler and the `cdk-rsx-wasm` final-artifact transformer. wasm64 remains the
default; wasm32 selects the same runtime through `CDK_RSX_WASM_TARGET`, with
[target-specific contracts and qualification](../../experiments/2026-10-18-memory/2026-10-18-wasm-targets.md). Native
builds serve tests/tools. Store uses both a controlled retained
arena and stable64 storage. The SDK is the local cdk-rsx source fork; its
executor and callback semantics follow the pinned upstream design, with Store
lease, query and upgrade-quiescence integration.

Current contracts are in [convention](../docs/convention.md), the
[whitepaper](../docs/ver1/design/kernel.md), [build profile](../../../ver1/tools/wasm-retain/README.md)
and [verification](../docs/ver1/docs/verification.md). The alternatives below are
research opportunities, not additional installed frontends or runtime modes.

## Generation boundary

| Integration | Useful capabilities | Obligations and limits |
| --- | --- | --- |
| Derive/attribute macros | Explicit schemas, codecs, field projections, constructors, typed handles, visitors | Token-based; cannot inspect arbitrary resolved callees or intercept all writes |
| External schema generator | Whole-contract checks, frozen manifests, source mapping, multiple frontends | Deterministic build and understandable generated output |
| Cargo build wrapper | Reproducible generation and final artifact checks | Do not silently mutate published manifests; account for features and concrete module instances |
| rustc HIR/MIR plugin | Typed place/effect analysis, richer diagnostics or transformation | Unstable compiler internals; pinned compiler and semantic qualification |
| LLVM pass | Optimization of explicitly marked low-level operations | Domain/schema information must be supplied; LLVM/compiler coupling |
| Wasm pass | Feature/import validation, marked-intrinsic optimization, controlled startup | Cannot infer ownership or persistent schemas from numeric stores |
| Custom backend/compiler fork | Different persistent language model | Largest maintenance and correctness surface |

These distinctions follow the primary
[Rust macro reference](https://doc.rust-lang.org/stable/reference/procedural-macros.html),
[Cargo build-script contract](https://doc.rust-lang.org/cargo/reference/build-scripts.html),
[rustc driver guide](https://rustc-dev-guide.rust-lang.org/rustc-driver/intro.html),
[MIR guide](https://rustc-dev-guide.rust-lang.org/mir/index.html) and
[LLVM pass infrastructure](https://llvm.org/docs/WritingAnLLVMNewPMPass.html).

Current derives compute field/variant identities, codec/object contracts,
reference metadata and fixed geometry during compilation. `MemoryContract`
generates scoped field access; typed collection handles carry their own compiled
contracts. An external canonical schema IR remains an alternative, not another
source of runtime authority. Rust paths, `TypeId`, field order and
compiler-generated names do not replace stored identities.

Normal assignment is a [Rust place operation](https://doc.rust-lang.org/reference/expressions/operator-expr.html#assignment-expressions).
A derive cannot turn all assignments into persistent writes. A scoped `edit`
wrapper can deliberately provide a bounded snapshot and write back on successful
synchronous completion. A generated field projection can avoid whole-record
encoding when the physical layout supports it. No durability relies on Drop.
Native Vec/String can be temporary snapshots; their native allocator representation
is not a durable contract. [Rust layout rules](https://doc.rust-lang.org/reference/type-layout.html)
and [Vec guarantees](https://doc.rust-lang.org/std/vec/struct.Vec.html#guarantees)
explain why repr(C) on an outer struct is insufficient.

[mo:fast's plugin generator](../../motoko_experiments/plugins/plugins/mutable-map/compiler/generator.ml)
receives concrete types, managed/opaque representations and comparator modes.
Those frontend facts enable specialization. Rust
[monomorphization](https://rustc-dev-guide.rust-lang.org/backend/monomorph.html)
already supplies concrete typed code, so measure before introducing a custom
Wasm generator. Shared tree mechanics plus specialized comparisons/codecs may
control code size better than duplicating every structural function per type.
The [plugin authoring guide](../../motoko_experiments/plugins/docs/adding-a-plugin.md)
provides a useful local example of the frontend/backend contract.

Wasm transforms need a versioned intrinsic ABI and supplied semantics. A custom
section alone is not runtime authority: the
[Wasm specification](https://webassembly.github.io/spec/core/binary/modules.html#custom-section)
allows custom metadata without execution semantics, and tools can strip it.
Embed the runtime manifest in ordinary data/code and verify the final binary.
[wasm-tools](https://github.com/bytecodealliance/wasm-tools) and
[Walrus](https://github.com/wasm-bindgen/walrus) are possible infrastructure, not
persistence implementations. A compiler plugin could first enforce reducer effect
rules while production code remains generated stable Rust.

## The controlled retained arena is implemented

The IC can keep main-memory bytes across upgrades using `keep` and the private
`enhanced-orthogonal-persistence` section. The pinned
[upgrade checks](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/execution_environment/src/execution/upgrade.rs#L911)
and [execution-state replacement](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/execution_environment/src/hypervisor.rs#L267)
confirm the capability. Both current Wasm target profiles use it, with saved
physical contracts rejecting incompatible target widths. It does not preserve old globals,
function-table meanings, native futures or arbitrary Rust object validity.

A generated arena can persist fixed scalars, checked tags, records, bounded arrays,
typed handles and blob references. The same schema frontend can generate stable64
access or direct checked loads into retained memory. Physical layouts need not be
identical; the backend profile identifies how bytes must be interpreted.

The implemented profile includes:

- A bootstrap anchor independent of transient global initialization.
- Controlled stack/static placement and durable/transient allocator domains.
- Durable allocator free metadata, reuse and bounded ownership cleanup.
- New-binary startup handling data segments, BSS, constructors, allocator globals
  and IC runtime initialization without overwriting durable ranges.
- Checked byte/field access respecting Rust validity and aliasing rules.
- Versioned schema/layout validation and explicit conversion when needed.
- Whole-canister physical drain before ordinary native runtime replacement.

Transient allocations are not necessarily scratch: futures/callback environments
can outlive a message. Resetting all ordinary Rust allocation after each message
would be incorrect. A controlled common page manager or disjoint regions must
prevent either allocator from claiming the other's bytes. At upgrade, reset only
a domain whose outstanding physical obligations have actually drained.

Motoko's [linker](../../motoko_experiments/motoko_sha/src/linking/linkModule.ml)
converts RTS data segments and arranges startup explicitly. Its
[persistence metadata](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence.rs)
and [compatibility machinery](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence/compatibility.rs)
illustrate the additional runtime contract. Copying only the retention flag or
passive-segment conversion omits necessary work.

The inspected IC [validation](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/embedders/src/wasm_utils/validation.rs#L1757)
disables user multi-memory. A Wasm plugin cannot simply expose native stable
memory as a second directly loaded application memory. Hybrid access uses the
supported stable64 copy API. Rust's
[wasm64 target](https://doc.rust-lang.org/rustc/platform-support/wasm64-unknown-unknown.html)
uses the pinned nightly and `build-std` in our qualified pipeline. It remains
the only supported canister target; the temporary wasm32 profile was removed.

The retained byte arena starts at 1026 MiB; its fixed 64-byte bootstrap remains
at 16 MiB. Store-relative
addresses remain fixed as `memory.grow` extends backing; it is not a movable
`Vec`. Runtime allocation uses `[2 MiB, 1026 MiB)`, excluding the bootstrap.
Startup resets only the 2 MiB stack/static range and rebuilds allocator ownership,
leaving old runtime payload unreachable. Stable
payloads still depend on retained root/allocation metadata, so both placements
require KEEP. The final transformer handles startup/data replay and verifies
the memory and import/export contracts.
[Backend](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs),
[transformer](../../../ver1/crates/cdk-rsx-wasm/src/lib.rs).

## Hybrid and collector options

The current Store retains roots and descriptors and lets constructors select
retained or stable placement for payload resources. Placing small control data
in retained storage and large immutable payloads in stable storage is an
application choice, not a universal performance result.
One synchronous execution can commit application changes in both. Each resource
has one authoritative backing location; a cache cannot silently become another
copy of authority. Source-profile and backend transitions need explicit protocols.

Current lifetime management uses persistent reference accounting and bounded
resource retirement in either backend; it has no tracing collector for ordinary
Rust allocations. If those restrictions impair real
apps, a collector for generated persistent types is narrower than arbitrary Rust
heap persistence. Generated reference visitors and root catalogs supply useful
input, but incremental tracing still needs barriers, borrowed-root rules, bounded
work and interruption/recovery proofs. That is an option to evaluate, not a free
feature already supplied by a schema generator.

## Validation dimensions

1. One annotated contract produces inspectable manifests, nested handles, bounded
   read/edit paths and useful source diagnostics.
2. Stable and retained variants implement identical logical operations with
   different qualified accessors.
3. Two independently compiled retained binaries change statics/constructors while
   preserving nested maps and rejecting incompatible layouts or missing flags.
4. Mixed durable/transient allocation remains correct with outstanding callbacks;
   upgrade after drain reconstructs the native runtime without arena overwrite.
5. Whole-record, projected-field and handwritten operations are compared for
   instructions, bytes, code size and authoring complexity.
6. Feature combinations, generic concrete types, source renames, manifest stripping
   and unsupported imports fail or reproduce deterministically as intended.

Use the actual pinned build/check commands in
[verification](../docs/ver1/docs/verification.md) and
[the build profile](../../../ver1/tools/wasm-retain/README.md). The original proposed
`cargo kernel ...` command family was not implemented. Additional compiler or
backend experiments need their own evidence; the existing qualification is not
a claim of invisible or zero-cost persistence.
