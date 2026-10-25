# Entry trace after Runtime recovery

Two actual Main gets on product source `c5c905dc`, installed artifact
`8cf05dfc…`, and diagnostic PocketIC `48c5543e…`. Independently populated
100,000-entry collections receive key 15,855; each profiled call has an adjacent
identical unprofiled call with zero instruction difference. These are individual
calls, not the varied-key means from the qualification server.

| Complete endpoint | Instructions | Heap-page fees | Stable API/copy | Stable-page fees |
| --- | ---: | ---: | ---: | ---: |
| FixedVec get | 414,681 | 400,000 | 28 | 0 |
| FrozenSortedMap get | 508,594 | 480,000 | 12,348 | 0 |

All eleven first-fault instructions map through official canonical origins and
DWARF. The instruction ledger, page sets and logical read coverage are complete.
Physical-stack details and runtime-origin dictionaries remain explicitly partial;
zero stable-page fees do not mean zero copying or zero heap costs.

[packet.json](packet.json) lists and verifies every original member of the
[bounded capture archive](entry-two-gets-2026-10-22.tar.xz): raw traces, source
attribution, image coordinates, before/after/read/delta images and receipts.
Canonical Wasm, debug artifacts and complete source capsules are pinned by those
receipts but are not embedded here. This is not a portable artifact-rebuild kit.
Its file hashes and source identities must not be relabeled for another build.

The original captures remain in `playground/segments/bulk-recovery/`; their owned
server and snapshots were released. The separate user viewer was left running.
The [maintained call path](../../../../../docs/initpath.md) explains each charge.
Matched collection means and Heavy16 qualification use the separately pinned
`2e1dae35…` server; these two diagnostic calls do not replace those measurements.
