# Map optimization findings after removing Store journaling

The measured Store stage retains the Map algorithm and its representation. At
100,000 entries its retained construction cost fell from 265,341.5 to 212,272.4
body instructions per entry; a 32-hit batch remains about 217,791 instructions
per hit. Removing the journal addresses mutation overhead, not the expensive
lookup path. Source archives and the complete comparison are saved with the
2026-10-16-123128 benchmark results. These measurements include new scoped
metadata caches and narrow revision writes, so they do not isolate journaling.

The current Map uses a B+ tree, keeps searchable keys in index nodes and values
in separate leaf slabs. Its generic read path copies each node and decodes keys
while scanning. Mutation loads also construct decoded keys, and replacing one
scalar rewrites its leaf payload slab. This provides concrete opportunities
without changing the public Map/module model or immediately changing its format.

The mo:fast implementation inspected in the neighboring experiments repository
uses bounded nodes, binary search and top-down split/borrow/merge operations.
The useful idea to transfer first is bounded encoded-key search and avoiding
unnecessary ancestor materialization. A literal tree replacement is not required
to use those ideas. Archived Motoko measurements use a different PocketIC version
and setup; they are not a matched fresh-canister comparison.

## Next implementation candidate — not yet applied to Map

Use one encoded-node search helper for lookup and mutation traversal. The
existing index layout permits direct indexing for fixed-width keys:

| Node | Entry start | Stride | Key within entry |
| --- | ---: | ---: | ---: |
| Leaf | 48 | 12 + key width | 12 |
| Branch | 64 | 18 + key width | 2 |

Variable-width keys can first scan framing into a small stack offset directory,
then binary-search encoded keys. Branches choose upper bound, so equality selects
the right child. Leaves choose lower bound and exact equality. Compare integer
encodings through their numeric codec, not lexicographically as little-endian
bytes. Validate used length, framing, count and the selected payload range.

Store now exposes checked callback byte views: retained memory can lend a slice
for the callback, while stable memory can reuse a scratch buffer. No borrowed
slice escapes the read scope. A Map traversal can reuse one scratch buffer for
all nodes and decode only its selected value, preserving the rule that key-only
operations never read value slabs. Those primitives are present; Map has not yet
been changed to use them.

For insertion, search the encoded branch, recurse, and materialize the parent
only when its child splits. Do not add a preliminary complete lookup followed by
the old insertion traversal on every miss: that doubles construction work.

A fixed-width scalar replacement can patch the selected value and key encoding
without repacking its whole leaf. Eligibility requires fixed key/value widths,
zero reference depth and zero stored reference count. New encodings must match
the declared widths. Custom keys can compare equal while encoding differently,
so preserve the existing key-replacement semantics too. Keep cursor revision
invalidation even for zero-width values.

Before trusting the new `Codec::FIXED_SIZE` hints, enforce their bounds during
profile compilation and check encoded lengths on writes. `Map::entry` encodes
directly, so validating only a shared `to_bytes` helper would miss that path.
Keep handles and variable-width values on the reference-accounted generic path.

Measure these changes as a separate stage, keeping 1,024 keys per message,
64 keys per write scope, 32 point probes and the single-lookup probe. Increasing
scope size is a separate experiment because it changes metadata-cache reuse and
scope overhead. A fresh Motoko canister on the same PocketIC should replace
cross-runtime archived ratios before claiming proximity to mo:fast.
