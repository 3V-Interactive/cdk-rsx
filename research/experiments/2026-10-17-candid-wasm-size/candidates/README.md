# Shared codec implementation and measured candidates

The active experiment uses the local runtime and derive described in
[provenance](../vendor/PROVENANCE.md). These are source changes to Candid
0.10.38. Production SDK dependencies are unchanged.

## Current implementation

The derive emits compact static record/variant descriptors and compiled field
ids. Shared runtime code constructs the type graph in the original field order,
including recursive memoization. Immutable `SharedLabel` values preserve spelling
and id-based equality/order/hash while avoiding repeated label hashing.
Pointer-identical type comparisons return equality immediately; primitive types
skip an irrelevant compound-type table lookup during header construction.

The decoder shares record/map/sequence/variant preparation across typed Serde
visitors. Selected entrypoints and seed boundaries remain out of line; the scalar
quota and type-unwrapping helpers remain inline. Named identifiers use Serde's
`visit_str` contract, and typed variant dispatch reuses its immutable label.
A single primitive-element deserializer avoids the eleven-way multiplication of
whole collection visitors. Matching scalar methods read directly. A shared
fallback reader preserves custom numeric visitors, newtypes and non-human-readable
behavior; error formatting is shared without changing Candid's diagnosis.
This fallback can be hot for custom/dynamic visitors, whose IC costs are outside
the ordinary typed endpoint measurements.

Typed argument tuples retain a completed encoded header keyed by the compiled
Rust tuple identity. Values are serialized afresh. Misses preserve the existing
fresh-type-environment ordering; publication follows successful output, with no
cache borrow held across user callbacks. Hits skip schema construction and leave
expected-type memoization intact. Tuple schemas, including nested manual
`CandidType` implementations, must be independent of mutable runtime state.
Dynamic `IDLBuilder::new` and custom `ArgumentEncoder` implementations keep their
uncached behavior unless explicitly opting into the static-schema contract.

The decoder retains one eligible, fully validated wire header: at most 4 KiB of
wire bytes and 256 original type-table entries. Those are admission caps, not new
protocol limits or a 4 KiB heap bound. An exact prefix match and compatible current
limits allow reuse of immutable wire metadata. Values, subtype state and quotas
are checked for every call. Header quota charges are unchanged; stricter limits
use the original parser and its diagnostics. Oversized headers remain decodable
and leave the prior entry unchanged. Alternating eligible schemas replace the
slot. A valid header can be retained before a later quota/value failure; no value
success is cached, and IC traps roll back heap writes.

Query misses do not populate future query state. Queries can reuse caches already
committed by a matching update, installation or lifecycle code. The measured
query protocol checks both fresh installation state and a matching committed
update. A same-header warm speedup does not establish a similar gain under
alternating schema traffic.

## Reproducible source variants

Apply patches to fresh writable copies of the published crates, never the registry
cache or an already patched copy. Complete runtime/derive pairs are:

- `structural-candid.patch` and `structural-candid_derive.patch`: compiled type
  metadata, label/comparison improvements and shared decoder entrypoints.
- `cached-candid.patch` and `cached-candid_derive.patch`: the measured predecessor
  with shared seed boundaries and both header caches.
- `optimized-candid.patch` and `optimized-candid_derive.patch`: the active source,
  including shared primitive fallback reads/errors and initial type reuse.

The historical map-only patch is `outline-map-state.patch`; applying
`outline-decoder-core.patch` afterward reproduces the rejected quota/type-helper
outlining experiment. `composite-preparation.patch` applies to map-only and was
rejected because executable code grew. The measured structural-to-compact-to-element
sequence uses `structural-composite-preparation.patch`, `primitive-typed-loops.patch`,
`primitive-read-inline.patch`, then `primitive-element.patch`. The whole-vector
specialization improved vector speed but duplicated visitor loops; the single
primitive-element representation removed that size penalty.

[Function attribution](attribution.md), [primitive dispatch analysis](primitive-dispatch.md)
and the [IC review](structural-ic-review.md) distinguish code movement from net
savings. Source/artifact receipts and raw counts are retained in `../evidence/`.
The main [results](../README.md) identify accepted and rejected measurements.

## Qualification

The differential contracts preserve exact successful wire bytes, error behavior,
quota snapshots, field/subtype matching, optional recovery, map paths, recursive
schemas, variant labels, all fixed primitive widths and cursor behavior after
partial/failed visitors. Separate [native probes](../native-probes/README.md)
cover dynamic values, cache publication/reentrancy and bounded header reuse.
[Actual query measurements](../query-measurement.md) use the same timed SDK
helpers as updates, with metrics returned in the measured query's reply.

This remains focused qualification. It does not prove the whole Candid protocol,
all custom visitor costs, every feature combination, persistent mutations,
upgrades, rollback or asynchronous application behavior. Wire compatibility and
quota preservation are requirements; smaller code alone is not evidence of faster
execution.
