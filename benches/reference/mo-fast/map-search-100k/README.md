# Persistent mo:fast Map comparator at 100,000 entries

This comparator implements the same `fill`, `measure`, `verify`, `state` and
`search` Candid workload as the rooted RSX retained/stable Map benchmarks. One
persistent actor root owns one `Map<Nat64, Nat64>`. Population is committed before
point operations; no timed operation constructs or repopulates its Map.

The runner starts from the shared shuffled full-width `key_of` sequence and
doubles each key's distance from the start of its unsigned half: `2*k` below
`2^63`, otherwise `2^63 + 2*(k - 2^63)`. This preserves the shuffled insertion
order and both unsigned halves while leaving odd gaps for absent interior
insertions and misses. Values use the existing `ordinal(key)` function on the
transformed key; they are not the original shuffle positions. Single absent-key
insertions reuse `measure(#InsertNew, [key])` against a restored 100,000-entry
snapshot. They are distinct from bulk construction or replacing an existing key.

`search` uses the neutral request/result records in `benches/protocol/src/search.rs`:

- `Entries`: inclusive `Map.entriesFrom`, then consume up to `limit` entries.
- `Keys`: the same inclusive cursor, retaining only keys from its stored tuples.
  The library has no `keysFrom`; this does not copy value payloads.
- `Find`: native `Map.find` scans ascending and counts each predicate invocation.
  `Some(key)` finds that exact key by predicate; `None` is an always-false
  predicate and exhausts the map. No indexed lookup substitutes for this scan.

Seek creation and the first `next()` are timed together because mo:fast performs
its seek lazily. Collection of output arrays, including conversion of the bounded
mutable staging array to an immutable result, is inside the timed interval.
`examined` counts yielded entries or predicate calls, excluding terminal `null`.
Each returned row also contributes to a checksum inside the timed loop, forcing
the requested payload to be read before the counters stop. With
`step(h, x) = (h *% 1099511628211) XOR x`, starting at zero, Entries folds each
key then value; Keys folds each key. Find folds its matched key and value, or
returns zero on a miss. This is the same wrapping unsigned-64-bit calculation
as RSX. Collecting tuple references alone can defer payload reads to Candid
encoding; the [diagnosis](../../../../research/experiments/2026-10-16-store/2026-10-16-map-iteration-consumption.md)
explains why the checksum is required for this comparison.
Bounds checks and request decoding happen before timing; reply encoding follows
it. Counter 0 body/loop deltas are not complete IC message instruction counts.
The surrounding Motoko runtime may touch regions before those counters.

This benchmark retains each implementation's actual algorithms: mo:fast's
managed B-tree and native recursive `find` versus RSX's byte-backed B+ tree and
scoped cursors. The search results and workload are matched; node layout,
iteration implementation and output allocation strategy are not made identical.

Build from the repository root:

```sh
python3 benches/reference/mo-fast/map-search-100k/build.py
```

The script uses the tracked matching core/Map sources under `inputs/core` and
`inputs/fast`, and stages the installed mutable-map compiler plugin under ignored
`tmp/mutable-map`. The library inputs are byte-identical to the original frozen
comparator sources. It asserts that the plugin's compiler and binary hashes
match, uses enhanced orthogonal persistence (memory64), and records exact
source/compiler/RTS/plugin/Wasm hashes in ignored `tmp/build.json`. All output stays in
this directory; neighboring Motoko repositories and the installed compiler bundle
remain read-only. PocketIC execution and outcome verification belong to the shared
`map-search` runner. Source relocation requires fresh artifacts before making
performance claims.
