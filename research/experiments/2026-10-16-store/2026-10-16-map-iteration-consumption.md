# Map iteration: collecting references versus consuming fields

16 October 2026. The first focused 100,000-entry cohort exposed a timing-boundary
difference between Motoko and Rust. Its [552 verified observations](../../archive/artifacts/2026-10-16-map-100k/results.json)
remain diagnostic evidence. The subsequent
[consumed-output cohort](../../archive/artifacts/2026-10-16-map-100k-consumed)
adds a shared checksum to make both implementations read the requested fields
before their measurement counters stop. Results from those cohorts must not be
mixed.

## What the first artifact did

Both mo:fast search branches called the same inclusive `Map.entriesFrom` cursor.
The Entries branch copied each returned tuple reference into its output array;
the Keys branch destructured the tuple to obtain its key. See the frozen first
[comparator](../../archive/artifacts/2026-10-16-map-100k/inputs/mo-fast-source/main.mo#L76)
and [Map cursor](../../archive/artifacts/2026-10-16-map-100k/inputs/mo-fast-source/inputs/fast/Map.mo#L160).
The cursor returns `node.entries[index]` directly at line 220, preserving the
stored tuple. It does not eagerly copy both fields into a new tuple.

This is not a specialized iterator plugin versus a generic fallback. Both
branches use the same Motoko cursor. The mutable-map compiler plugin registers
only `Get`, `Get_entry`, `Contains`, `Add`, `Insert`, `Swap`, `Replace`, `Remove`,
`Delete`, and `Take`; see the frozen
[registration source](../next/matched-mofast/sources/plugin-source/mutable-map/compiler/register.ml#L21).
The source `Map.find` implementation is also ordinary Motoko traversal, separate
from those generated point operations.

## Compiler mechanism

The local compiler source matches the installed artifact's provenance:
revision `9f6ebeedc547e389a0529b4c91442e46b88fcbe0`, with `compile.ml` SHA-256
`bcc433801a346e283900e241de781660620cff7b2d2554641891cf4f0a5f51f6`.
The plugin's recorded compiler hash and source hashes are preserved in
[its build manifest](../../archive/artifacts/2026-10-16-map-100k/inputs/mo-fast-source/inputs/mutable-map/build.json).

Relevant read-only local compiler locations:

- [Tuple.load_n](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:4707)
  follows the tuple forwarding pointer and loads a field.
- [Tuple pattern compilation](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:13732)
  invokes that field projection.
- [Pattern locals](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:13771)
  use `SR.Vanilla`, as does
  [array assignment](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:11917).
- [Array indexing](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:12092)
  and [tabulation](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:4608)
  can preserve those tagged values or pointers.

Consequently, projecting a key requires reading its tuple object, whereas
collecting a tuple reference can defer that read. The source trace does **not**
establish per-key Nat64 unboxing and reboxing in the original Keys branch; it
preserves the vanilla representation. Tuple and scalar payload conversion during
Candid serialization occurs after the measured counters in this harness.

## Evidence and its limit

At the 75%-rank seek in the original mo:fast artifact, collecting 128 entries
cost 2,141,335 body instructions and collecting 128 keys cost 9,741,967. Their
difference is exactly `95 * 80,000 + 632`. For 32 returned rows the difference is
`25 * 80,000 + 152`. Across all twelve matched entry/key seek cases the difference
has the form `N * 80,000 + 5 * returned_rows - 8`, including empty results.

The extra tuple dereferences are directly supported by the source. The large
multiples of 80,000 are consistent with the separately measured IC first-access
[region behavior](../../archive/artifacts/2026-10-16-store-implementation/region-probe/README.md).
Attributing each multiple to a particular tuple region remains an inference:
this cohort did not trace addresses or individual region faults. It is neither
evidence of disk I/O nor a universal per-load price.

The original result is valid for **collecting references inside that interval**.
It does not establish that reading entry key/value payloads costs less than
reading keys, or that the complete message is cheaper. RSX's returned scalar
tuples are already decoded; Motoko could postpone the corresponding materialization
until excluded reply encoding. Presenting the original entry result as a fully
consumed iterator comparison would obscure this difference.

## Matched consumption rule

The current [neutral protocol](../../../bench/protocol/src/search.rs) and
[mo:fast comparator](../../../bench/reference/mo-fast/map-search-100k/main.mo)
return an observable checksum calculated inside the timed operation:

```text
step(hash, value) = (hash wrapping_mul 1099511628211) XOR value
initial hash = 0
Entries: fold each key, then its value
Keys:    fold each key
Find:    fold only the matched key and value; a miss returns zero
```

Each implementation still returns and verifies the full requested output and
examined-row count. Cursor construction, lazy first advance, checksum work and
result allocation remain inside timing; Candid decoding and reply encoding
remain outside. The checksum is intentional workload overhead, identical in
meaning across implementations. The corrected cohort still measures different
actual B-tree/B+ tree algorithms and layouts, and still must not be described
as whole-message billing.
