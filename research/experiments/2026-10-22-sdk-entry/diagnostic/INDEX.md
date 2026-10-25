# Portable capture images

All rows use diagnostic PocketIC48c. Each artifact has its own100k seeded/frozen
population. The one-item get is at15855 with six request and fifteen reply bytes.
All read/delta images have matching JSON; data masks describe net boundary bytes,
while read masks describe logical reads and page ledgers track access/dirty fees.

| Artifact / get | Read mask | Data delta | Instructions | Heap fees | Packet scope |
|---|---|---|---:|---:|---|
| Main7c FixedVec |[reads](context/main7c/fixed-vec-get/reads.png)|[delta](context/main7c/fixed-vec-get/delta.png)|574222|560000|Images/context|
| Main7c SortedMap |[reads](context/main7c/sorted-map-get/reads.png)|[delta](context/main7c/sorted-map-get/delta.png)|668135|640000|Images/context|
| packed32 FixedVec |[reads](context/packed32/fixed-vec-get/reads.png)|[delta](context/packed32/fixed-vec-get/delta.png)|574386|560000|Images/context|
| packed32 SortedMap |[reads](context/packed32/sorted-map-get/reads.png)|[delta](context/packed32/sorted-map-get/delta.png)|668299|640000|Images/context|
| Main5c FixedVec |[reads](captures/root-hot/main/fixed-vec-get/reads.png)|[delta](captures/root-hot/main/fixed-vec-get/delta.png)|574698|560000|Full trace/source|
| Main5c SortedMap |[reads](captures/root-hot/main/sorted-map-get/reads.png)|[delta](captures/root-hot/main/sorted-map-get/delta.png)|668611|640000|Full trace/source|
| Mainc865 FixedVec |[reads](captures/census/main/fixed-vec-get/reads.png)|[delta](captures/census/main/fixed-vec-get/delta.png)|414722|400000|Full trace/source|
| Mainc865 SortedMap |[reads](captures/census/main/sorted-map-get/reads.png)|[delta](captures/census/main/sorted-map-get/delta.png)|508635|480000|Full trace/source|

The full rows additionally contain individual before/after images for every
touched heap/stable block, complete raw bounded traces, mapped fault sources and
explicit truncation flags. `artifacts/5c` and `artifacts/c865` hold exact canonical
bundles. `native/census` preserves the454-check receipt and independent source peer
review. `source/identity.json` records scoped Git snapshots and replay patches.

The last recorded live viewer is <http://127.0.0.1:38337/>; its collection is stopped.
The disk exports above remain authoritative after that viewer expires.
