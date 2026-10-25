# Persistent hash collections

Status: isolated implementation and tests. Native integration passed before the final API consistency change; that change awaits native requalification. Canonical integration and actual wasm64/PocketIC qualification remain pending. Files target the public Store author API at `d8635bf`. No Store privilege or ordered-Map wrapper is involved.

## Choice

`HashMap<K, V>` routes a stable 64-bit key hash through a sixteen-way directory. Leaves hold at most sixteen distinct full-hash groups. A group owns a chain of equality-tested entries with that exact hash. A split redistributes at most seventeen group links (sixteen existing plus one incoming), with at most sixteen hash-nibble levels. It never rehashes all entries or copies values during growth. Exact-hash chains remain linear in the number of colliding keys; this is not a worst-case constant-time or collision-resistant dictionary.

The design follows the hash-trie principle in [Bagwell, Ideal Hash Trees](https://lampwww.epfl.ch/papers/idealhashtrees.pdf): consume successive hash bits to grow local structure instead of replacing one monolithic table. Our fixed small buckets, separate entry payloads and finite-hash collision chains are specific choices for Store; they are not a reproduction of the paper's full layout or performance claims.

[Abseil's Swiss Tables design](https://abseil.io/about/design/swisstables) motivates checking compact hash information before decoding keys. Its dense control-byte probes could improve a later bucket design. A conventional flat-table resize, however, would need an explicit incremental rehash protocol here. We chose local bounded splits for this first implementation. This is a measured starting architecture, not a claim that hash tries beat segmented linear hashing on the IC.

IC review recommended one complete bounded node read per level, full hashes next to entry references and separate value bytes. Sixteen-way branches trade dependent reads against copied bytes and sparse occupancy; larger branches could reduce cold-region accesses. The first qualification measures this design rather than adding an unmeasured fanout configuration matrix.

## Format and ownership

- Resource kind 40; recursive schema includes key/value codecs and `K::HASH_SCHEMA`.
- Every structural node has a 392-byte initialized extent. The root is an ordinary checked allocation; descendants use the shared private-slot author interface.
- A leaf group is `(hash: u64, entry: 16 bytes)`. Branches use sixteen private addresses. Unused bytes are zeroed.
- Entry headers contain a next link, actual key/value byte lengths and reference-ledger count. Fixed-width key lookup reads its header and key in one initialized window; variable-width keys read the header and exact key extent. Keys precede values; reference ledgers follow values. Misses with a distinct full hash never decode entry keys or values.
- Small entries occupy shared private slots rounded to powers of two. A scalar `u64/u64` entry occupies a 64-byte slot. Large entries use ordinary allocations. The private/ordinary identity distinction stays internal.
- Reference occurrences from keys and values are retained before publication and released after unlinking. The entry header records its initialized capacity in an existing four-byte field. Replacements that fit reuse the entry and retain its capacity after shrinking; growth beyond that capacity allocates a replacement and frees the old entry. Reference ledgers are captured before an in-place write, with new occurrences retained before old ones are released. Eq-equivalent replacement preserves the original stored key, matching ordinary Rust hash-map expectations.
- Removing the last group prunes empty directory nodes; removing the last entry frees the root. `clear_step(budget)` removes at most that many entries and releases their references. Colliding-key comparisons still cost linear chain traversal.
- `HashSet<K>` uses the same machinery with unit values. A duplicate insertion preserves its stored representative and performs no persistent writes.

`StableHash` is an explicit compiled contract: Eq-equivalent keys must hash equally, and hash results must remain stable across platforms and executable upgrades. Built-in implementations use the separately versioned shared hash implementation. There is no implicit Rust `Hash` stream or `DefaultHasher`. Changing the projection or algorithm requires rebuilding the stored collection.

## Access and API

Raw construction APIs take a Store scope; ordinary app methods use generated scoped views. The map exposes get/get_key_value/contains, put/insert/swap/replace/edit/upsert, take/remove, len/is_empty, bounded clear and unordered fallible iteration. `insert` returns whether the key is new without decoding the old value; `swap` returns the previous value. Writes retain their located position instead of walking the directory twice. HashSet exposes corresponding membership operations. Update callbacks run before writes and must be pure.

Cursors contain private traversal links but are transient and cannot be decoded. Every step admits the live typed resource and checks Store identity and resource revision before following saved links. A mutation invalidates a cursor; the first error or exhaustion permanently fuses it. Cursors do not pin persistence. Unrelated resource mutation does not invalidate them. Collection upgrades persist an owned logical key and reconstruct the next cursor from its checked hash path while the source stays unchanged. They do not persist private addresses or restart an ordinal scan from the beginning. Exact-hash collisions still require locating the saved key in its chain, so adversarial collision-heavy conversion can degrade quadratically across the whole chain.

## Qualification

The isolated test suite covers independent-model churn and reopen on retained and stable backings, exact-hash collision chains, Eq-equivalent differently encoded representatives, deep common hash prefixes, variable-size values across pooled and ordinary allocations, in-place identity/headroom reuse, reference multiplicity/reclamation, cursor authority and bounded clear. Scoped tests and benchmark canisters are maintained by the integration lane. The integration lane ran the pre-consistency native implementation: both unit tests, all thirteen raw integration tests and four scoped hash tests passed ([log](../integration/native-collections.log)). No performance claim is accepted until actual wasm64/PocketIC measurement completes.

Remaining performance questions include dependent directory reads, remaining key/value reads on stable memory, sparse node density, full-node copies, temporary leaf-vector allocations, bounded clear's per-entry descent. They are visible algorithm costs, not reasons to add Store-specific privileged paths.

`split-fixture.py` independently selects an insertion workload for the current built-in u64 hash. After keys `[0, 100000)`, key `100123` lands in a sixteen-group leaf after three directory levels and triggers a split. It is an algorithm-specific workload selector, not a correctness oracle; the benchmark lane independently confirmed this hash against pinned upstream XXH64 v0.8.3. Populations 100 and 10000 have no full leaf in this fixture.

The final API alignment removes the provisional old-value `insert` and `update` names: `insert` returns a new-key boolean, `swap` returns the old value, and `upsert` computes a new value from an optional old value. Fourteen raw tests now include a counted-value codec proving that insert/put avoid old-value decoding and swap/upsert decode it exactly once. The captured vacant position also avoids a second directory traversal for new entries.
