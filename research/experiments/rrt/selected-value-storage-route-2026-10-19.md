# Selected ValueSlot buffers: a new cross-crate proof

19 October 2026. A tiny compiler proof **passes with an ordinary feature-free
consumer**: one associated byte-buffer type on Retained lets concrete generated
slots select exact inline storage up to one 384-byte policy, otherwise 32 bytes
for a Cell. Generic/custom slots can keep fixed 384-byte storage. No
generic_const_exprs, specialization, solver override or added application generic
bounds are used. This is not yet an SDK implementation or ownership/performance
qualification. Parent authorized an isolated product prototype after this proof.

The [source layout review](exact-valueslot-layout-2026-10-19.md) motivates the
mechanism. The older [generic-const experiment](compact-value-feasibility-2026-10-19.md)
remains rejected; this proof avoids its dependent size expression in generic
type signatures rather than rerunning it.

## Mechanism and API

Native already exposes `type Slot: Retained`. Retained gains one associated
buffer with a fixed-storage default. A nongeneric Native/Retained derive selects
the buffer using a fully concrete generated slot type:

```rust,ignore
unsafe trait Retained: Copy + 'static {
    type ValueBuffer: SlotBuffer = Fixed384;
    // Existing Retained items remain.
}
// Inside the Retained impl for a concrete generated Foo slot:
type ValueBuffer = Bytes<{
    selected_bytes(size_of::<__RsxNativeSlot_Foo>())
}>;
// selected_bytes(n) = n when n <= 384, otherwise 32.
struct ValueSlot<T: Native> {
    buffer: <T::Slot as Retained>::ValueBuffer,
    marker: PhantomData<fn() -> T>,
}
```

Bytes<N> is initialized alignment-1 storage; generic code only projects an
ordinary associated type. The [Rust const-generic rules](https://doc.rust-lang.org/reference/items/generics.html#const-generics)
distinguish concrete const arguments from expressions over generic parameters.
The Store library enables
[associated_type_defaults](https://doc.rust-lang.org/unstable-book/language-features/associated-type-defaults.html);
the actual consumer compiles without that feature. This new library-only
unstable feature is an explicit compiler requirement, not a measured build gain.

Native's public trait remains unchanged, including its blanket implementation
for Retained. Primitive implementations can select known exact buffers. Concrete
Native derives emit the selection on their public generated slot; generic derives
and manual Retained implementations use the conservative default. A custom
Native implementation reusing u64's slot inherits its exact buffer without
adding an item. One ValueSlot algorithm handles both backings; the fixed backing
does not introduce a separate ownership implementation or compatibility reader.

Ordinary workflow authors retain derive(Native), their JSON and
MemoryHandle<Progress, Error>. Takt's private fields become ValueSlot<D/E>.
Arbitrary threshold arguments disappear from the unreleased ValueSlot API.
Current production uses are private Takt fields; threshold variations are in
tests/research. Authoring needs no new attribute or service/memory bound.

| Choice | Type/API cost | Coverage and generic tradeoff |
|---|---|---|
| One associated buffer, one 384 policy | One Retained item; one ValueSlot<T>; one concrete size const | Common Data/Error compact; generic/custom default fixed384 |
| Two 64/384 buffer associations | Two Retained items plus policy/alias selection | Preserves old Error threshold; duplicates a policy with no required behavioral meaning |
| Exact arbitrary threshold through generic const expressions | Prior cross-crate feature/solver problem | Rejected existing experiment, not needed for the current application |

One policy is the cleaner prototype. Error slots from 65 through 384 bytes now
inline rather than owning a separate Error Cell. Immutable returned values and
business errors stay the same; ownership/layout contracts and performance must
be requalified. This is a real storage-policy change. If both Data and Error use
the generic fixed384 default, source arithmetic predicts Task/Node/Execution/
Outcome 1040/1640/976/400 bytes, versus old 1032/1632/968/392. Generic Error no
longer has a fixed64 cap, so universal shrinking is not claimed. Typical concrete
unit-case Errors remain four-byte buffers. Arrays/Option/custom generic slots do
not automatically become exact; they retain their fixed default initially.

## Actual small proof

[Library](experiments/selected-value-storage/library.rs),
[consumer](experiments/selected-value-storage/consumer.rs), and
[replay](experiments/selected-value-storage/replay.py) are standalone compiler
models. On pinned rustc 1.101.0-nightly `7df81381d027710708209f36b98d11b1c88f8d2e`,
library compilation takes 0.0437 seconds, consumer 0.1159 seconds and execution
0.0011 seconds. All three return zero; source hashes remain unchanged. The
[receipt](experiments/selected-value-storage/evidence/receipt.json) records exact
commands, compiler, flags, source/output/artifact hashes and timings.

| Case | Native slot bytes | Selected buffer bytes / alignment |
|---|---:|---:|
| Scalar u64 | 8 | 8 / 1 |
| Concrete non-Copy Data | 304 | 304 / 1 |
| Maximum former Cell slot | 1,048,512 | 32 / 1 |
| Over-aligned fallback | 524,288 | 32 / 1 |
| Zero-sized value | 0 | 0 / 1 |
| Generic record | 16 | 384 / 8 |
| Custom Native reusing scalar slot | 8 | 8 / 1 |
| Custom manual Retained, default unchanged | 8 | 384 / 8 |
| Recursive Cell shape | 32 | 32 / 1 |
| Generic array | 304 | 384 / 8 |

Generic functions and a generic two-payload head compile without extra bounds;
all inline/Cell-image roundtrips and size/alignment assertions pass. The consumer
has one harmless unused-field warning, preserved in raw stderr. This proves the
new associated-type/default projection shape. It does not allocate the maximum
payload, implement real Retained writing/validation, visit owning references,
exercise Store disposal or prove actual Takt/SDK compilation. The pointer copy
in the standalone model is explicitly not a persistence implementation.

## Product boundary and next gate

Use one current physical ValueSlot contract containing actual buffer width,
alignment and static inline/Cell choice plus its selected child graph. Reject
old fixed-layout contracts before interpreting bytes; no legacy reader or
kernel-layout migration adapter. Keep full fallback allocation acceptance,
unaligned real Retained I/O, initialized padding, byte validators, exact alias
multiplicity, same_references, pending disposal and bounded reclaim. A sealed
buffer interface with compile-time extent checks must not become an admission
or authority bypass.

The likely source surface is Retained/ValueSlot, the two derives, scalar buffer
declarations and private Takt fields/migration signatures. No ByteSlot/dynamic.rs
change is needed for the first implementation. Only the public generated slot
needs a new size selection; generating it for every enum payload record would
add unused const/type work. Actual root compilation cost remains unmeasured.

Next: isolated selected-main compact-only prototype, focused ownership/boundary
checks and matched native real-engine work plus cleanup. Keep unselected result
pooling, TinyVec and other candidates out. Test concrete/custom/generic choices
and the Error policy transition explicitly. Source review and material native
benefit precede any heavy application build. No runtime or throughput win follows
from this compiler proof.
