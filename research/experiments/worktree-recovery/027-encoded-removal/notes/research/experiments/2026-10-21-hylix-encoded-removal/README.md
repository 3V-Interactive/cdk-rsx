# Hylix encoded Map/Set removal

Isolated candidate based on encoded insertion commit
`b5b4cf05429f1b37ae68bd365d70934df2b8582a`. Only Map/Set mutation and its tests
change. No public API, node layout, capacity, ownership contract, allocator,
Store boundary, application behavior or Nyxus implementation changes. This is
native qualification; central exact-artifact IC workload and lifecycle gates
remain pending.

The recorded control turn attributes 33,738,615 instructions to Map
`decode_node` functions and 4,167,580 to `write_node` functions. Its trace is
truncated and has no dynamic caller attribution, so those totals include other
operations and do not estimate a removal-only saving. The source still decoded
every live key/value for removal and rewrote unchanged codecs, then decoded the
root again to check collapse. That makes removing whole-node materialization a
worthwhile candidate to measure; it does not establish an IC improvement.

Removal, predecessor/successor extraction, sibling borrowing and merging now
operate on initialized encoded node prefixes. Growth moves children, values,
then keys; shrinking moves keys, values, then children. Branch identities are
validated as in the previous decoded removal before a node can move. Unchanged
key/value/child encodings transfer exactly, including padding, without ownership
hooks. Comparisons decode only probed keys; the actual returned row decodes once.
An internal leaf visitor moves replacement separators without materializing
another owner. Root collapse uses the updated root workspace. Siblings checked
for borrowing are reused for a merge instead of reread.

The B-tree keeps the same predecessor, successor, left/right borrowing and
left/right merge preference, including restructuring on an unsuccessful remove.
Workspace remains bounded by the tree spine and participating sibling nodes,
independent of map length. Each scoped provider loan ends before comparisons
that read stable key payloads, structural writes or retirement. Normal observing
provider methods remain in use; no fast path bypasses wrapper hooks. Public
mutation errors trap, including a provider error after partial writes. The IC
supplies rollback; native tests restore the complete provider and dependent
carrier/ownership ledger. There is no local undo journal or decoded mutation
fallback. Retirement still decodes consumed owners; typed bulk construction
still encodes converted rows.

Focused native evidence:

- Three uneven codec geometries (19/37, 53/9 and 17/1537 bytes) run 24,000
  modeled mixed operations with reopen, root-key deletion, replacement and
  first/last/interior removal. The largest geometry has a three-key minimum and
  crosses segments. A removal decodes only its returned value, encodes no values
  and performs no structural retain/retire events.
- Eleven adversarial trees force both leaf and branch rotations, both merge
  directions, predecessor/successor replacement and absent-key root collapse.
- 1,024 variable String-key rows own shared Blob payloads of 0..8192 bytes.
  Deletion verifies exact allocation identity, remaining shared counts and final
  complete reclamation. A Set model runs another 10,000 mixed operations,
  exercising its zero-size value plane.
- Injected errors after the first, second and third structural writes trap;
  complete image rollback restores every row, count and allocation. Stale
  generations, short allocations, invalid live children and malformed returned
  values retain their checked failure paths.
- A five-row leaf removal uses one 88-byte transient allocation, one scoped
  provider visit, one value decode, zero value encodes and a 72-byte publication.
  This is operation-count evidence, not an instruction or latency benchmark.

Native builds source `ver1/tools/env.sh` (rustc `7df81381d`), enable checksum and
content freshness, and use MAIN's native target under the native-b lease.
SDK Hylix/Collections/Store with `working-set-profile`: 201 tests pass, including
27 doctests, no failures or ignored tests (build 11.93 seconds).
RRts Common/Reactor/Rechain/Takt: 139 tests pass, including five doctests, no
failures or ignored tests (build 28.06 seconds).
Full locked offline SDK and RRts metadata resolution passed without `--no-deps`.
Logs and metadata are outside the checkout under
`rrt/tmp/hylix-round2-20261021/encoded-removal/`.

This candidate still copies and publishes live node prefixes, so byte movement,
workspace allocation and dirty-page charges remain. The full linked workload
must determine whether eliminating codecs and redundant root/sibling reads is
worth those costs. No single collection probe qualifies or rejects Heavy16.
