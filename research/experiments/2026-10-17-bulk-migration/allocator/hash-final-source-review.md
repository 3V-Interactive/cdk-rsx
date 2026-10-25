# Independent lean Hash construction review

The reviewed `0a702c8` private grouping candidate was subsequently **rejected**
by its actual IC later-operation gate. The ordinary-target follow-up `1c4f90a`
is reviewed in the final section below. The earlier source review remains
historical evidence; it did not constitute performance acceptance.

Read-only review of frozen source
`0a702c82528271f94a37b33d529ee835f4c9560e` against baseline `1eadee2`,
including the exact simplification from rejected `d135ec5`. All eight changed
SDK/test files match their pinned Git bytes. No SDK edits or builds were made
by this reviewer. Exact source and receipt hashes are in
[hash-final-source-review.json](evidence/hash-final-source-review.json).

No blocking source correctness issue was found. This is source/native-receipt
review, not IC performance acceptance. The predecessor's public grouping/static
profile was rejected; its measured regressions must remain recorded separately.

## Public arrays and ordinary paths

Every public `HashMap::extend_batch` and `HashSet::extend_batch` array now calls
the existing `insert` method sequentially, in original input order, under one
bound writer borrow. The array is owned before borrowing storage, so constructing
input from another bound collection cannot reenter that live writer. The
64-entry bound is a code-generating const assertion. Existing methods preserve
the stored key representative, last Map value and duplicate-only Set revision
semantics. The outer mutation boundary adds no local rollback protocol.

This public API is a bounded batch primitive; it does not amortize directory
work through grouping. Arbitrary streaming `extend` retains its callback/borrow
contract. Public duplicate replacement machinery and profile-selection flags
from the rejected variants are gone. Ordinary point methods, persistent layout,
private-pool geometry and access checks have no new runtime branch or metadata.
That source fact does not prove identical compiled IC instruction counts.

## Private source and target sessions

`FrozenScan` admits the source at resume and retains its existing private
directory/group/chain frontier for the turn. Each fresh entry supplies its saved
group hash and exact source-owned inline pair or external entry/header. Raw
value reads therefore do not locate a just-visited key a second time. The source
remains frozen and attached; target-only writes cannot free its entry payload.
Persisted progress is still an owned logical key, never a private address.

The resumed cursor starts after an active entry; that entry replays separately.
A selected fresh hash is consumed at insert. Lookahead at budget exhaustion is
discarded with its session. Active replay has no selected hash and computes its
insertion hash from the cursor; cursor resume and fallback source `get` may
also hash, so this is not a claim of one hash for an entire replay. Reconstructing
a collision-chain prefix at successive bounded turns can still make complete
conversion quadratic.

`GroupedWriter` holds at most 64 pending entries, partitions them by existing
hash nibbles and uses the existing split/allocation helpers. Its only caller is
the fresh key-preserving conversion adapter. Every frozen key is emitted once,
including correctly resumed active entries, so omitting duplicate equality
lookups and incrementing length by the accepted batch size are valid here.
Unequal keys sharing a hash prepend ordinary external entries. Inline-to-chain
promotion copies the old inline pair through the established external encoder.
No private slot transfers between owners occur.

Before a durable frame/cursor is saved, `RebuildCollection::copy` invokes the
session's `finish`; the remaining batch is published, then completion cardinality
is validated or the frame is saved. `finish` moves the final vector directly
instead of allocating an unnecessary successor buffer. Full-batch flushes still
allocate a bounded successor vector. Eager initial capacity and temporary buffers
remain actual IC transient-heap costs, not native footprint claims.

## Initialization and reference ownership

Private leaf publication preserves existing group positions. It initializes the
hash for appended groups, writes each changed pair/head, and changes count/inline
mask on append or promotion. The compiled 32-group limit bounds the bitmask and
range array. Larger transient leaves take the existing split path, so an out-of-
range dirty bit is never needed. Root writes use the admitted BlockId; child
writes use its already initialized, live private-node capability. No callback
can invalidate that allocation while the writer is held.

Reference retention is deferred until each buffered entry is encoded/allocated.
That is safe in the current engine ordering: no reclamation runs between enqueue
and finish; `free_operations` releases bookkeeping blocks, not graph pins;
`MigrationWrite` captures births after the collection finish; constructor
`BirthWrite` rejects reclaim and recursive dispose. Existing adopted resources
remain pinned by the source. Any future change that permits reclamation in this
interval would require reviewing this proof again.

The read native receipt passes 50 tests: 26 library, six bulk, 11 inline, two
new-collection upgrade and five scoped-Hash tests. The separate 65-entry
compile-fail doc test passes. They cover both placements, growth/replacement,
collisions and stored representatives, exact reference-bearing duplicate keys,
duplicate-only cursor validity, rollback of a late encoder failure, bounded
reopen and source aliases/adoption. A nested grouped-parent test checks 49 shared
new child targets remain callable and aliased after cleanup under budgets 1 and
256. It does not directly assert their exact inbound count of two or zero after
parent clearing; that optional strengthening was sent to the peer without
requesting mutation during frozen IC builds. No source-level retention defect
was found.

The separate Map follow-up `63959132aabb057df02aa9112d40dedf82a73b1b` remains
covered by [the Map writer review](map-writer-review.md): ordinary-history
allocation, sorted unique copy/Set output, borrowed-input lifetime, exact child
references and left-equal representatives have no unresolved source finding.
Its actual IC helper gate and the Hash candidate's final gate remain separate.

## Ordinary-target fallback

Independently reviewed
`1c4f90aae6c602d7cf6060ce4b9767a3b799ab2b`, a four-file delta from `0a702c8`.
The 123-runtime-file component inventory is
`f2a72f91b543cb575bd2a104a82a6f9836195377e1c0c300e682aed82d46cfad`;
it is not the combined main SDK inventory. Source and receipt hashes are in
[hash-ordinary-target-source-review.json](evidence/hash-ordinary-target-source-review.json).
No source correctness blocker was found; its own actual IC gate is separate.

The private grouped writer, its buffers, publication helper and saved-hash hint
are deleted. `HashMapConversion` retains the frozen source scan and located
entry reads, but its session holds an ordinary target map. Each accepted result
calls that map's existing `put` immediately, in the original source cursor order.
Reference retention and metadata publication therefore finish before the engine
advances that entry's completed cursor. `finish` has no buffered state to flush
and correctly becomes a no-op. The frame publication and active-entry replay
ordering are unchanged. Omitting a redundant destination membership lookup is
justified by the fresh, key-preserving target and unique frozen source keys;
completion still checks cardinality.

The source scan no longer carries a group hash because ordinary insertion hashes
its key normally. Source cursor admission, private entry/header lifetime, direct
payload decode and logical-key reopen behavior remain as reviewed. Public owned
arrays still use sequential existing insertion under one writer. There is now
**no specialized grouped Hash loader**, public or private, in this follow-up.
It retains source-read optimization and the bounded public batch primitive.

Read the frozen `native-ordinary-target.log` (50 passes) and
`const-ordinary-target.log` (65-entry compile-fail pass). No build or SDK edit was
performed by this reviewer. The prior deferred-reference complexity disappears;
the existing ordinary insertion path owns each target entry's references.

## Final isolated IC report cross-check

The selected `1c4f90a` report and all 480 compressed raw rows were independently
recounted by [audit_hash_final.py](audit_hash_final.py). Its result and 229 input
hashes are in [hash-final-independent-audit.json](evidence/hash-final-independent-audit.json).
The six actual final/control Wasms match their receipts. All 123 frozen runtime
files match the selected Git bytes; baseline bytes, common fixture sources,
generated DID, native/Wasm root builds and 177 lossless archive records verify.
All eight shard drivers were reaped, their servers stopped and owned temporary
state removed. No build, source edit or peer-report rewrite was performed.

The 120 source cohorts give 240 baseline/candidate path pairs and 6,552 measured
comparisons. All 2,352 query and update-executed reads are equal. Ordinary
mutations have 1,200 equal and 240 numeric Set results higher by exactly six
instructions. Public batches have 2,040 lower, 216 equal and 144 higher results,
with a maximum increase of 0.0390178%. Fresh builds have 94 lower, eight equal
and 18 higher results, with a maximum increase of 0.0351979%. All 4,080 compared
committed-memory snapshots are equal. The reported conservative percentage
bounds preserve every positive result.

All 120 measured binding instruction prefixes are lower; raw complete-install
cycle charges are 110 lower and ten higher, including a 125.451% increase. The
report correctly excludes compilation and the lifecycle tail from its prefix,
does not convert cycles into instructions, and does not attribute individual
cycle outliers to unobserved cache/checkpoint state. The pinned replica's
full/reduced compilation path is a possible contributor, not a correction to
the samples. Set conversion is adoption, not a HashSet rebuild optimization.

The report also preserves the relevant limits: full-collision cursor resume can
rescan prefixes; actual IC trap tests occur after complete conversion/cleanup,
not early or midway through conversion; variable IC values use length/checksum
oracles while native variable and maximum fixed IC controls compare full bytes.
No source, attribution or interpretation blocker remains in this isolated gate.
