# Hylix single-search encoded Map insertion

Isolated candidate based on `b5b4cf05429f1b37ae68bd365d70934df2b8582a`, on
`experiment/hylix-single-search-map-20261021`. This is a native algorithm screen;
no canonical Wasm build, lifecycle result or Heavy16 benefit is claimed.

The source has a duplicate descent. `insert_in` first searches for replacement,
then `insert_nonfull` searches the missing-key path again. A root's bytes are
reused, but its binary search repeats; descendant nodes are read and searched
twice. The candidate removes that insertion implementation completely.

One read-only recursive descent searches each node once. A hit decodes its old
value into one caller-owned slot; no node/path allocation occurs. A miss copies
the leaf while its immutable view is valid, then keeps only consecutive full
ancestors and the first nonfull ancestor that will absorb a split. Higher
ancestors need no encoded copy. All provider loans end before any mutation.
The recorded insertion indices drive bottom-up updates without another search.
A transient workspace can hold capacity+1 entries, but it is split before any
write; persisted layout, maximum capacity, codec and carrier are unchanged.
Promoted key/value encodings move as bytes without decoding or ownership hooks.
New codec spans are zeroed; existing-key replacement remains a value-only write
and retires the incoming duplicate key. Occupancy can differ from the control.

The native operation probe uses the same deterministic insertion streams in
both arms and compares each insertion with a lookup of its exact pre-insertion
tree. Across the 2,048-key scrambled stream, the control performs 39,574 key
comparisons versus 19,787 for its lookups; the candidate performs 19,727 for both
insertions and lookups. That is 50.15% fewer insertion comparisons across arms;
the small lookup difference reflects different valid tree occupancy.
Across 1,024 missing odd keys inserted into a populated tree, node visits fall
from 5,120 to 3,072 (40%); lookup visits are 3,072 in both arms. These counters
measure removed search/read work, not IC instructions or elapsed runtime.

The final candidate passes the complete SDK Hylix/Collections/Store suite with
`cdk-rsx-engine-hylix/working-set-profile`: **199 tests**, including **30
doctests**, with no failures, ignored or filtered tests. Existing random/model,
ownership, rollback, edits and conversion tests remain in that suite. Added
checks cover:

- Ascending, descending and scrambled inserts, removals, replacement, reopen
  and ordered drain against BTreeMap at node capacities 31, 27, 7 and 3.
- A full-leaf replacement with zero heap allocations/reallocations, one value
  decode/encode and exactly one value-span write; allocation is forbidden by
  the checked provider.
- Single-search comparator/node-visit counts and rejection of writes or
  allocation while any ancestor provider view remains borrowed, using a
  one-slot 512-byte segment cache.
- 768 owning non-Copy String keys and Blob values across splits, duplicate-key
  retirement, replacement without a node allocation, immutable query snapshots
  and final allocation-ledger exhaustion.

Raw native logs, source guards, metadata, exact commands and control/candidate
Map sources live outside the checkout at
`/srv/shared/code/icrustmem/rrt/tmp/hylix-round2-20261021/single-search-map/`.
The initial paired screen is retained there; `final/` contains the final SDK
screen and repeated candidate counter probe after making the displaced-value
slot caller-owned. Both complete locked offline metadata resolutions passed;
each arm has matching before/after source hashes. All native builds use the
pinned compiler, checksum/content freshness and a short exclusive NativeA lease.

The remaining screen is matched complete Heavy16 plus actual IC lifecycle
qualification. Recursive descent keeps immutable ancestor views alive until it
knows whether a split is needed; this can increase transient pin/buffer residency
relative to the control's loop. Existing checked-provider fallback remains in
use. Neither that tradeoff nor the changed occupancy can be evaluated from the
operation counters alone.
