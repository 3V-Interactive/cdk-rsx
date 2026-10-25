# Map lookup, predicate find and iteration

Read-only source review for the request to measure map find and iteration with
100,000 records. This note describes API semantics and the benchmark contract;
it contains no new performance measurements.

## Three different operations

| Intent | mo:fast mutable Map | Current RSX raw Map | Work performed |
| --- | --- | --- | --- |
| Find an exact key | `get`, or specialized `getNat64` | `get` | Ordered tree descent; values only needed for the match. |
| Seek a key and iterate following entries | `entriesFrom(key)`, then `next()` | `cursor(Bound::Included(&key))`, then `next` | One ordered descent, then forward traversal. The seek includes missing lower bounds. |
| Find the first entry satisfying a predicate | `find(map, predicate)` | Cursor loop with early exit | Ascending scan from the minimum; arbitrary predicates cannot use the key index. |

There is no `findIter` function in the current mutable `mo:fast/Map` source or
mutable-map plugin. “Find iter” can reasonably mean seeking and then iterating,
or applying a predicate to an iterator; benchmark both under explicit names.

`mo:fast`'s `find` returns the first matching `(key, value)` in ascending order.
Its implementation walks the tree recursively and passes existing tuple members
to the predicate. It returns the stored tuple, avoiding one new pair per visited
entry. This is a linear scan in the worst case, even when the predicate happens
to compare a key to a threshold.

Source: [Map point operations](/srv/shared/code/motoko_experiments/plugins/packages/fast/src/Map.mo:54),
[cursor and inclusive seek](/srv/shared/code/motoko_experiments/plugins/packages/fast/src/Map.mo:160),
[predicate find](/srv/shared/code/motoko_experiments/plugins/packages/fast/src/Map.mo:337),
[traversal allocation regression test](/srv/shared/code/motoko_experiments/plugins/plugins/mutable-map/tests/run-drun/mutable-map-traversal-allocation.mo:13).

## Cursor behavior and the current application API gap

The Motoko cursor keeps a growable stack of tree nodes and positions. It performs
the initial descent, including seek comparisons, on its first `next()` call.
Creating the cursor alone does not measure a completed seek. It returns existing
entry tuples without copying payloads. Mutation of the same map invalidates
iterators by API contract; there is no runtime revision check.

RSX performs descent when `cursor` is called, decodes the initial leaf's keys,
keeps entries in a transient `VecDeque`, and follows linked leaves. `next()`
decodes the selected value; `next_key()` does not request value or reference
ledger bytes. Every advancement checks the map revision and rejects mutation
with `StaleCursor`. This safety difference belongs in interpretation of results.
RSX `range` and `keys` additionally collect results into a new `Vec`.

At the time of this source review, the scoped `Collection<Map<...>>` application
facade exposes `get`, `contains_key`, `len`, storage placement and mutations, but
does not expose raw Map's cursor/range/key traversal. A benchmark should exercise
a scoped application cursor rather than force business methods to obtain a raw
Store or repeatedly issue one-entry ranges. The facade can preserve short access
borrows and the existing revision checks while forwarding cursor advancement.

Source: [RSX cursor construction](../../../ver1/crates/cdk-rsx-store/src/collections/map.rs:547),
[RSX range/keys](../../../ver1/crates/cdk-rsx-store/src/collections/map.rs:588),
[RSX cursor advancement](../../../ver1/crates/cdk-rsx-store/src/collections/map.rs:1366),
[scoped Map facade](../../../ver1/crates/cdk-rsx-store/src/binding/collections.rs:11).

## Scoped access implemented for this benchmark

The application gap identified above is now closed: scoped Map views expose
`range`, `keys` and `cursor`; a scoped cursor provides `next` and `next_key`.
The Store layout and Map algorithm are unchanged. Native tests cover both
placements, interleaved unrelated writes and stale cursors; actual-build fixtures
reject escaping the cursor from a read/update scope or capturing it across
suspension. The new benchmark uses this application interface.

The executed cohort uses 100,000 full-width keys with gaps: double each key's
offset within its original unsigned half. This keeps deterministic insertion
order while enabling absent interior insertions. Every implementation receives
the same new trace. It is not an identical trace to the earlier dense-key cohort.
The focused measurements use single point operations, seek-and-consume 32/128,
and first/middle/last/missing predicate matches; the broader matrix below remains
additional useful coverage, not a claim that every proposed case was executed.

## What the applications actually need

- Takt's inspector seeks to a caller's continuation key and scans at most 127
  candidates to return at most 64 authorized summaries. It resumes by key on the
  next request.
- Reactor's inbox seeks a peer and, within its priority lanes, an incoming
  sequence. Its continuation skips the previously returned entry and caps output
  at 128 entries.
- Rechain archive lookup first finds the predecessor of a requested block index,
  then scans forward through overlapping archive ranges. This additionally needs
  reverse seek/predecessor behavior; RSX's current forward cursor alone does not
  supply that API.

Sources: [Takt inspector](/srv/shared/code/takt/src/Inspector.mo:91),
[Reactor inbox](/srv/shared/code/reactor/src/Transport.mo:461),
[Rechain archive range lookup](/srv/shared/code/rechain/src/internal/ArchiveManager.mo:363).

## Recommended matched benchmark matrix

Start with the existing deterministic shuffled insertion fixture and 100,000
records, plus 10,000 as a scaling control. Preserve exact same keys, values,
checksum, insertion order, compiler/plugin artifacts and PocketIC configuration
for the two implementations. Report retained and stable RSX separately.

1. **Exact lookup:** independent-message hit and miss; 32 distinct spread hits
   and misses; repeated same-key lookup as a separate locality diagnostic.
2. **Seek and consume:** seek near the beginning, middle and end, including an
   absent lower bound between adjacent keys; consume 16, 64 and 1,024 entries.
   The counter encloses cursor construction and consumption in both systems.
3. **Streaming scan:** consume all 100,000 entries with one cursor and a bounded,
   order-sensitive checksum. Report total instructions and instructions per
   visited entry; do not construct a 100,000-entry result array.
4. **Key-only scan:** same seek and full-scan cases but consume keys only. Keep
   this separate from entry scans, including when values are small integers.
5. **Predicate find:** first, middle, last and absent match, validating the exact
   number of predicate calls. Include a predicate that actually reads the value
   when measuring key/value traversal. Report total cost and entries visited;
   a 100,000-entry scan must not be presented as one logarithmic key lookup.
6. **Pagination:** seek once per returned page of 64 entries, with continuation
   by the last key. This is a separate workload from one continuous cursor:
   each page pays another root-to-leaf seek, and separate canister requests also
   have their own memory access behavior.

For memory-locality diagnostics, compare small scalar values with larger values
or handles, while keeping key-only and value-consuming semantics explicit.
Value bytes legitimately need reading when the caller requests full values;
keys-only and exact key misses should not pay for unrelated value decoding.

Capture both the first operation interval and a repeated interval in the same
call when investigating page mapping. Do not infer physical disk faults from
Store byte counters or compare previously warmed Motoko measurements with a
fresh RSX message without identifying that difference. Retain body counters and
inner loop counters separately; neither is the entire canister execution cost.

The existing Motoko benchmark generator already distinguishes these API families
and validates predicate call counts. Its first/middle/last/missing find scenarios
and seek-and-consume-16 scenarios are useful workload definitions, but historical
numbers should not replace a same-PocketIC matched run.

Source: [mutable Map workload generator](/srv/shared/code/motoko_experiments/plugins/benchmarks/generate-mutable-map-functions.py:17),
[find and seek execution](/srv/shared/code/motoko_experiments/plugins/benchmarks/generate-mutable-map-functions.py:120),
[methodology](/srv/shared/code/motoko_experiments/plugins/benchmarks/generate-mutable-map-functions.py:444).
