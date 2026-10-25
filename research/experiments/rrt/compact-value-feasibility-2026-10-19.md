# Exact-sized ValueSlot: compiler feasibility, 19 October 2026

The pinned compiler can select storage of exactly `size_of::<T::Slot>()` for a
fitting native value and 32 bytes for a Cell fallback, without additional bounds
on a generic `T: Native` consumer. However, this implementation requires every
consumer crate to enable `generic_const_exprs`. An ordinary cross-crate consumer
hits an internal compiler error; selecting the older trait solver alone gives a
normalization overflow. This is an unselected compiler mechanism, with no SDK or
Takt production source change and no performance result.

## Motivation and scope

The selected static SDK `ValueSlot<T, INLINE>` avoids a runtime tag and chooses
only the reachable reference graph. Its union still reserves at least INLINE
bytes. Takt therefore reserves 384 bytes for every Data occurrence and 64 for
every Error occurrence, including an 8-byte scalar or a fallback Cell. In this
source the Cell handle is 32 bytes: a 16-byte Store ID and two 64-bit fields.
It is not 24 bytes. The current exact Takt native head sizes with Error u32 are
Task 1032, Node 1632, Execution 968 and StoredOutcome 392 bytes, as recorded by the
[earlier layout probe](qualification/takt-embedded-payloads/head-layout.csv).

Motoko workflow records refer to immutable application objects. This does not
imply copying a 304-byte Rust native slot into every record. The Rust
representation can preserve immutable-value semantics while removing unused
inline capacity; the unanswered question here is whether Rust can express the
selected size behind the existing generic authoring interface cleanly.

This probe uses the combined source at `38a2a499` and an exclusive research tree
based on degree-evidence commit `4399d007`. It uses rustc
1.101.0-nightly, commit `7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3,
on x86_64. Both content-freshness environment flags are recorded even though this
probe invokes rustc directly and does not reuse Cargo package artifacts.

## Mechanism tested

The [small probe](experiments/compact-value-feasibility) defines a private storage
trait with a Copy byte-buffer associated type. A specialized implementation
selects an array length using the native slot size and inline threshold. A default
associated type lets `Compact<T, N>` be declared with only `T: Native`; consumers
do not spell array well-formedness bounds or implement a new storage trait.

The initial single-crate check passes. The separate library exports generic
construction, copying and head-size functions. Its consumer declares ordinary
generic functions with only `T: Native` and exercises both selected
representations. A non-Copy application Data type has a Copy native slot, matching
the relevant Native distinction. No assumption that Data itself is Copy is added.

The library enables `generic_const_exprs` and full `specialization`. The consumer
source has no unstable feature attributes. Three builds of that identical source
give the following results:

|Consumer compiler settings|Result|
|---|---|
|Default pinned settings|Compiler exit 101; internal error while computing drop-check obligations for `Compact<T, N>`|
|`-Znext-solver=coherence`|Exit 1; E0275 overflow normalizing the specialized array bound|
|`-Zcrate-attr=feature(generic_const_exprs)`|Compiles and all size/roundtrip assertions pass|

The feature-enabled compiler warns that `generic_const_exprs` is unsupported by
its default next-generation trait solver and reverts that crate to the older
solver. Thus the feature is not confined to an SDK implementation crate. A
centrally injected feature flag could hide source annotations, but would still
change compiler requirements for dependent application crates. That tradeoff has
not been accepted or tested against the SDK's derives and contract machinery.

## Selected sizes and retained limits

The successful cross-crate compiler-only check gives:

|Native slot|Slot bytes|Compact bytes|Compact alignment|Generic head bytes, with u64 counter|
|---|---:|---:|---:|---:|
|u64|8|8|1|16|
|Non-Copy Data, 38-word slot|304|304|1|312|
|128-word slot, fallback|1024|32|1|40|
|Maximum old Cell slot, fallback|1,048,512|32|1|40|
|Over-aligned slot, fallback|524,288|32|1|40|
|Empty slot|0|0|1|8|

Generic constructors and roundtrips pass for tiny, 304-byte and empty inline
slots, both ordinary and maximum-sized fallback types, and the over-aligned type.
The consumer also tests different thresholds: a 304-byte slot falls back at 64,
and a 1024-byte slot fits at 2048. A fallback stores only its stand-in handle;
the probe does not construct or allocate the large payload. These results
establish selected layout and generic copying, not the full old maximum's runtime
acceptance. The unchanged production ValueSlot's existing large-value tests are
separate evidence.

The byte buffer has alignment 1 and the marker does not inherit the payload
alignment. This is compatible in principle with Retained's existing unaligned
I/O contract, but this probe does not implement Retained. Its simplified raw slot
roundtrip must not replace Retained writes, which initialize padding and visit
exact owning references. No actual new Takt head sizes have been measured.

## Decision and remaining work

Stop at compiler feasibility. This approach has no generic bound boilerplate in
the successful consumer, but it is not a transparent library implementation under
the current compiler settings. Do not use the single-crate success as evidence
that ordinary downstream applications can compile it.

If the compiler-feature tradeoff is deliberately accepted later, a real candidate
still needs the production Retained implementation, exact selected ABI and child
graphs, unaligned initialized I/O, alias multiplicity and deferred disposal tests,
actual maximum fallback allocation, and generic Native/MemoryContract derives.
Only then should actual Takt head sizes, a small matched cost screen, and selected
Wasm lifecycle/performance qualification follow. No fallback capacity, ownership
guarantee, payload immutability or observable workflow behavior is relaxed here.

The [receipt](qualification/compact-value-feasibility-2026-10-19/receipt.json)
records the compiler, flags, exact source and output hashes and all seven
subprocess results. The archived [successful size output](qualification/compact-value-feasibility-2026-10-19/consumer-feature-layout.stdout),
[older-solver error](qualification/compact-value-feasibility-2026-10-19/consumer-legacy.stderr)
and compressed default-consumer failure preserve the result. The replay script
expects both negative compiler outcomes; it does not suppress them or treat them
as a passing SDK gate. No broad SDK tests, application builds or actual IC runs
were performed for this investigation.
