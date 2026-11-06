# Production packed-node movement, batch 11

B11-D begins at factory `c95e4ec5`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This scope is a qualification
plan until actual result identities are recorded below. No SDK change is made.

The runner selects the unchanged actual Map declarations, capacity/degree/node
geometry and fifteen encoded-node methods. Map<u8,u8> has capacity31, degree16,
582-byte allocation and a 600-byte temporary overflow branch. The actual
EncodedNode owns std Vec<u8>; no authored finite vector or capacity-three
representation replaces it. Actual Codec/HylixValue traits, byte codecs, scalar
macro instantiated for u64 and Block declarations/codecs are selected as well.
Storage is projected to the allocate/write operations these methods use; its
successful supplied recorder owns ordinary Vec bytes and checks its allocation
and write identities. The unused CODEC_POLICY hash is supplied zero.

The callers construct arbitrary initialized images with valid header/count/leaf
geometry, then check independent row/child/byte sequence relations through open,
close, truncate, copy and merge. Inputs use real reserved600-byte Vec workspaces;
only the exact live prefix is initialized. Source allocator growth is not proved.
Symbolic observers range over every permitted
position; headers and the initialized-prefix length are checked separately.
Opened entry/right-child gaps are not live owners and their contents remain
unspecified until filled. Removed/truncated bytes are no longer interpreted.
Source positions are conserved by the specified sequence mappings; arbitrary
encoded child bytes need not be valid admitted Block identities to establish
these pure movement laws. Their interpretation and a valid initial tree remain
caller obligations.

The owning split caller consumes a real 32-entry overflow Vec, captures actual
right allocation/write and left write, checks both output sequences and promoted
separator, removes row0/child0, then uses actual helpers to merge the surviving31
entries. It checks the resulting sequences before ordinary native Vec cleanup.
This is encoded-byte conservation, not a nested Hylix owner-retirement theorem.

The allocator/provider, general B-tree histories/order, nested resource Drop,
stable cache/copy refinement, Store, Wasm/IC and compiler/verifier semantics are
outside this component. Ordinary standard-library Vec/slice behavior remains a
tool/model premise. No protocol branch, codec callback or source algorithm is
assumed to establish its own postcondition.

Independent authored inventories cover proof and supplied-storage assertions
and named covers. Every positive must be reachable. Three semantic controls
reject an unshifted row, wrong value origin and duplicated child; a resealed
actual-body destination mutation must fail canonical staging. Tool/source/stage
identities, actual child exits and report inventories are rechecked and sealed.
No successful report determines the expected assertion population.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/packed_nodes.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_packed_nodes
python3 verification/tools/packed_nodes.py audit --output ORIGINAL_OUTPUT --seal-sha256 ORIGINAL_SEAL
```

Run from clean committed source using existing isolated pinned Kani. Normal
90-second caps and all default safety/unwind checks remain enabled. Bounds are
8 for non-growing operations,20 for opening at most18 bytes,560 for a general
merge growing at most558 bytes,300 for the fixed split/rejoin and40 for its
small child-negative merge. Generated
source/reports/logs/receipts remain ignored for integration review and cleanup.
The runtime-fix counter remains2; proof and admission repairs are separate.
