# Toolchain and backend opportunities

This preserves the toolchain alternatives considered for Draft 2 on 15 October
2026. Its original schema-compiler and backend recommendations are historical;
they are not a description of missing current functionality. Read the
[current whitepaper](../../archive/docs/ver1/design/kernel.md), [SDK guide](../../../ver1/crates/cdk-rsx/README.md),
[fork provenance](../../../ver1/crates/cdk-rsx/UPSTREAM.md) and
[verification record](../../archive/docs/ver1/docs/verification.md) for the implemented system.

Current cdk-rsx is a local CDK source fork with typed endpoints, executor,
callbacks, timers and management helpers. Store remains independent of that
async engine. It is the SDK's only persistence system, over retained main memory
and stable64 arenas on wasm64. The pinned workspace toolchain, Rust derives/root
macros and `cdk-rsx-wasm` transformation implement the chosen path. There is no
separate legacy host or supported wasm32 profile. The
[current backend contract](../../../ver1/docs/backends.md) records the memory bounds.
The historical decision not to design a new async protocol does not mean the
upstream SDK remained untouched.

The [generated root hooks](../../../ver1/crates/cdk-rsx-macros/src/root.rs) own fresh
initialization, runtime quiescence checks, typed conversion and binding. KEEP
preserves durable bytes; checked startup rebuilds transient state. Native Rust
allocation layouts, futures and pointer-bearing heap objects are not persisted.
See the
[backend contract](../../../ver1/docs/backends.md) and
[root implementation](../../archive/background/root-as-actor-body.md).

## Original generation alternatives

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

The proposed canonical IR would hold stable owner/schema/field/variant IDs,
codec/layout profiles, key ordering, bounds and durable edge kinds. Generate
ordinary Rust codecs,
accessors and manifests from it; keep a handwritten runtime API underneath.
Compile-time trait checking can validate supported field types. Rust paths,
TypeId, field order and compiler-generated names do not replace stored IDs.

Normal assignment is a [Rust place operation](https://doc.rust-lang.org/reference/expressions/operator-expr.html#assignment-expressions).
A derive cannot turn all assignments into persistent writes. A scoped `edit`
wrapper can deliberately provide a bounded snapshot and write back on successful
synchronous completion. A generated field projection can avoid whole-record
encoding when the physical layout supports it. No durability relies on Drop.
Native Vec/String can be temporary snapshots; their native allocator representation
is not a durable contract. [Rust layout rules](https://doc.rust-lang.org/reference/type-layout.html)
and [Vec guarantees](https://doc.rust-lang.org/std/vec/struct.Vec.html#guarantees)
explain why repr(C) on an outer struct is insufficient.

[mo:fast's plugin generator](../../../../motoko_experiments/plugins/plugins/mutable-map/compiler/generator.ml)
receives concrete types, managed/opaque representations and comparator modes.
Those frontend facts enable specialization. Rust
[monomorphization](https://rustc-dev-guide.rust-lang.org/backend/monomorph.html)
already supplies concrete typed code, so measure before introducing a custom
Wasm generator. Shared tree mechanics plus specialized comparisons/codecs may
control code size better than duplicating every structural function per type.
The [plugin authoring guide](../../../../motoko_experiments/plugins/docs/adding-a-plugin.md)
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

## Retained-arena evidence behind the implementation

The IC can keep main-memory bytes across upgrades using `keep` and the private
`enhanced-orthogonal-persistence` section. The pinned
[upgrade checks](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/execution_environment/src/execution/upgrade.rs#L911)
and [execution-state replacement](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/execution_environment/src/hypervisor.rs#L267)
confirm the capability. It applies to wasm32 too. It does not preserve old globals,
function-table meanings, native futures or arbitrary Rust object validity.

A generated arena can persist fixed scalars, checked tags, records, bounded arrays,
typed handles and blob references. The same schema frontend can generate stable64
access or direct checked loads into retained memory. Physical layouts need not be
identical; the backend profile identifies how bytes must be interpreted.

The required engineering is concrete:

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

Motoko's [linker](../../../../motoko_experiments/motoko_sha/src/linking/linkModule.ml)
converts RTS data segments and arranges startup explicitly. Its
[persistence metadata](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence.rs)
and [compatibility machinery](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence/compatibility.rs)
illustrate the additional runtime contract. Copying only the retention flag or
passive-segment conversion omits necessary work.

The pinned IC [validation](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/embedders/src/wasm_utils/validation.rs#L1757)
disables user multi-memory. A Wasm plugin cannot simply expose native stable
memory as a second directly loaded application memory. Hybrid access uses the
supported stable64 copy API. Rust's
[wasm64 target](https://doc.rust-lang.org/rustc/platform-support/wasm64-unknown-unknown.html)
requires a qualified toolchain. Draft 2 recommended starting in wasm32; the
first implementation instead qualified wasm64. A later wasm32 experiment was
measured and removed; its dated evidence does not change the current profile.

## Original hybrid and collector options

A strong experiment retains roots, descriptors, maps and small frequently updated
records in main memory, with exact large payloads and Rechain logs in stable64.
One synchronous execution can commit application changes in both. Each resource
has one authoritative backing location; a cache cannot silently become another
copy of authority. Source-profile and backend transitions need explicit protocols.

Tracing GC is not a prerequisite. Explicit scopes and owning-entry lifetimes can
manage the generated graph in either backend. If those restrictions impair real
apps, a collector for generated persistent types is narrower than arbitrary Rust
heap persistence. Generated reference visitors and root catalogs supply useful
input, but incremental tracing still needs barriers, borrowed-root rules, bounded
work and interruption/recovery proofs. That is an option to evaluate, not a free
feature already supplied by a schema generator.

The current hybrid is implemented. Its persisted handles and counted ownership
support bounded physical reclamation; persistent resource cycles are rejected.
There is no tracing collector or arbitrary Rust-heap persistence. The collector
alternative above remains historical design space, not a current feature or
required upgrade step.

## Original prototype gates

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

The proposed `cargo kernel check/schema/expand/inspect/upgrade-test/bench`
commands were sketches, not installed tools. Use the current
[SDK build workflow](../../../ver1/crates/cdk-rsx/README.md). The original goal remains
less repetitive application code with tested semantics and measured costs;
generation does not establish invisible or zero-cost persistence.
