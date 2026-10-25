# Compact immutable allocation cache candidate

Isolated against `d8635bfe951e98561d0b25703155a030d6e7054d`, the accepted `005041`
measurement. This experiment has not changed live production and has not yet
passed native or IC qualification. Keep it separate from the frozen inline-four
candidate until each result can be attributed.

## Change and authority

Immutable `Read` cached the complete admitted `Block` (136 native bytes), although
its consumers use only payload length and flags. Cache `(len, flags)` instead,
matching the existing `Write` cache. The ordinary admission miss still reads and
validates the complete header; cold stable bounded admission does the same fused
preflight as before. Both project the checked result only after admission.

The exact `(ResourceId, BlockId)` key, 128-entry limit, first-entry/spill eviction,
immutable scope lifetime and descriptor admission are unchanged. No allocator
links, placement policy or data format changes. Object admission retains flags:
a group control allocation may be read as an allocation but cannot serve as an
object payload. Nested callbacks retain no cache borrow. Write scopes and Store's
cross-message immutable-location caches are unchanged.

`compact-read.patch` is the exact source diff against the baseline.
`compact-read-tests.patch` independently adds a focused internal regression test:
ordinary and cold bounded admission followed by cached block/object operations,
valid payload reads, length rejection, and a malformed descriptor pointing at a
real group-control block. Both storage tiers are exercised; decoder callbacks
must never receive invalid objects. Existing `bounded_preflight`, `object_access`
and `storage_access` suites provide copying-backend, nesting, identity and
invalidation coverage. The separately frozen `cache_pressure` tests exercise
cache eviction pressure if that candidate is deliberately combined.

Independent source review approved both patch hashes in `candidate.json`; the
reviewer also verified these hunks compose with frozen inline-four. Compilation
and measurement remain the coordinated measurement agent's responsibility.

## Native footprint probe

The permitted tiny standalone probe copies exact type fields and runs the pinned
compiler without Cargo/shared targets. Inputs and compiler are recorded in
`footprint-inputs.json`; the ignored executable was removed after hashing.
These are native `size_of` values, not measured Wasm stack frames or IC page costs.

| Native type | Baseline | Compact Read | Inline four | Both |
|---|---:|---:|---:|---:|
| ReadCache | 648 | 536 | 2,376 | 1,928 |
| Read<VecMemory> | 704 | 592 | 2,432 | 1,984 |
| Write<VecMemory> | 704 | 704 | 2,216 | 2,216 |
| Store<VecMemory> | 184 | 184 | 328 | 328 |

The logical cached value shrinks from 136 to 16 bytes. The baseline inline
container shrinks by 112 bytes rather than 120 because Rust option layout differs;
the four-slot combination saves 448 bytes. Spill entries also stop retaining
unused allocator fields, but actual BTreeMap allocation and Wasm code generation
must be measured. No performance improvement is claimed from these sizes alone.
