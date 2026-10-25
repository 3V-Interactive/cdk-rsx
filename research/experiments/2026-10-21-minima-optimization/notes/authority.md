# Minima storage authority experiment, 2026-10-21

Four incremental candidates and one required ABI fix are committed in the
isolated authority worktree. The cumulative tip is `1b88b756`.
Original changes were restricted to storage.rs and tests/authority.rs. The
parent later authorized the minimal engine dependency/feature, affected lock
updates and actual owner-memory ABI test needed to admit the inline carrier.
Main and other crate implementation sources were untouched.

| Candidate | Commit | Change |
| --- | --- | --- |
| A | `8bf15119` | Remove the redundant physical Slot lookup on Block reads/writes |
| B | `3cda4c14` | Halve physical Slot records and embed free-list links in retired records |
| C | `dae3b46b` | Keep the first 32 owner records inside Root; direct-index overflow remains |
| D | `d58ebb16` | Keep the first owned Block inside Collection; later blocks use a retained Vec |
| E | `1b88b756` | Replace D's unsupported implicit Option with a supported explicit tagged carrier and actual owner-memory ABI regression |

Commits are incremental, and each earlier commit remains a complete independent
source point. D alone is not ABI-admittable and must include E to build an owner.
Exact source snapshots, hashes and incremental patches are in
`receipt.json`, `sources/`, `candidate-{A,B,C,D}.patch` and `combined.patch`.
The parent owns canonical wasm64 builds, actual lifecycle checks and complete
IC instruction profiling. Native results below establish behavior and byte
traffic, not IC instruction savings or charged-page counts.

## Contracts and accounting sources

Read repository AGENTS.md and the docs index, Minima, conventions, upgrades,
kernel, engines, runtime memory, testing, building, status and profiling guides.
Also read the retained 2026-10-21 stable-first-read experiment. Current source is
authoritative. No local undo journal, schema migration, compatibility adapter,
new runtime scan or additional unsafe access path is introduced.

Physical 64-KiB stable blocks remain exclusive and absolutely aligned. Metadata
stays retained and separate from payload. Allocation/reclamation remains whole
block. All external domain, owner, generation, foreign-root and byte-bound
checks remain; nonowning decoded CollectionIds grant no owning capabilities.

The profiling guide and first-read report distinguish 64-KiB growth pages,
4-KiB logical stable eligibility and aligned 64-KiB tracked regions on the
checked Linux IC. First access and first write are separate charges. A wholly
untouched source range can use the direct first-read copy without mapping the
stable source, while still copying and touching its heap destination. Earlier
committed calls do not warm tracking for later physical executions. Native
traffic or compact metadata alone cannot establish complete IC cost.

The independent IC source reviewer reports that the earlier core fixture put
Owner and Slot in separate charged regions, while the paper fixture already
colocated them. Thus a region saving is workload/artifact dependent. That
reviewer also passed the read-only A/B/C/D ownership and bounds proofs.

## A: remove the provably redundant Slot access

Every Block owns exactly one private Page. Only Arena::allocate constructs a
Block; its owning fields are private, it has no Clone/owning decoder, and only
its Drop releases the page. A live shared Block borrow therefore proves that
its physical slot and generation have not been freed or reused. Re-reading the
slot during every access cannot discover an additional valid state change.
Slot retirement assertions and reuse generations still exist.

Owner authority remains essential: a caller can allocate a raw Block for a
Collection, then retire that Collection while the Block stays owned. Every
access still checks root identity, the exact block owner, domain, owner bounds,
owner liveness/generation and byte bounds before provider I/O. New regressions
cover that lifetime, owner reuse, old-ID rejection, new-ID/old-Block rejection,
physical reuse only after Block Drop, changed generation and zeroed reused
bytes. Decoded altered domain/owner/generation and overflowed ranges reject
without touching the provider.

Hypothesis: avoiding a separate retained Slot-vector read reduces metadata work
and can remove a tracked region in a layout where that vector was separate.

## B: intrusive free chains and compact physical slots

A Slot now contains generation and live/free-list state: two u64 words, 16 bytes
instead of 32. Its duplicate owner identity was unnecessary because the private
move-only Block supplies that proof at release. Owner records stay 16 bytes and
keep the entire u64 generation range.

The live/retired word holds an intrusive link while retired. u64::MAX marks live;
zero ends each free chain. Physical addresses are one-based; owner links use
index plus one. Stable address multiplication bounds physical indices below the
sentinel, and owner creation explicitly reserves the sentinel. Pop/push remains
O(1) direct indexing. Two retained free-index Vecs become two u64 heads, reducing
Authority's native64 inline layout from 120 to 88 bytes and eliminating their
backing allocations. Retirement cannot need to grow a free-index vector.

Exhausted generations retire permanently. Private-state tests jump directly to
the last incarnations, then verify that neither owner nor physical slot wraps
or reappears in the free chain. Stable growth and reuse zeroing are unchanged.

## C: inline owner prefix

Owners stores 32 records inside Root's retained allocation, plus a retained
overflow Vec and total length. External bounds are checked before selecting
either region. The prefix is not an owner capacity limit. All access/reuse is
still direct indexing, with complete generations and no scans.

A new test constructs 131 owners, retires every third owner, recreates them in
reverse order, reopens the provider and verifies all live and stale identities.
It crosses the prefix and multiple overflow Vec capacities. Owner validation
uses no provider metadata I/O beyond the single 16-byte startup marker read.

RootInner's native64 layout is expected to grow from 112 to 632 bytes. A full
prefix avoids a 512-byte Vec backing while adding 520 inline bytes; unused
prefix capacity is a fixed cost for smaller domains. This trades placement and
one allocation for a larger Root. Exact allocator/charged-page effects need
artifact profiling; it is not a universal improvement claim.

## D: inline first Block

Private Blocks contains an inline Option<Block> and a retained Vec of subsequent
Blocks. Its constructor and mutators preserve first == None => rest.is_empty().
Index zero borrows the inline Block; index n > 0 borrows rest[n-1]. The existing
whole-range validation still precedes repeated read_at/write_at access. No fake
or borrowed owning Block is manufactured. Real Blocks retain unique ownership
and normal Drop release.

Collection's native64 layout is expected to grow from 56 to 104 bytes. A
populated one-block collection avoids the previous initial 4 x 48 = 192-byte
directory backing. Empty and large descriptors pay the additional 48 bytes.
A collection that once used later blocks can retain empty Vec capacity after
truncation, following normal Vec behavior; its first block remains inline.
Placement and capacity effects need actual IC measurement.

New coverage moves a seven-block descriptor, reads every block, truncates to one
then zero, regrows one then two and reads across the block edge. Truncation and
Drop perform no stable provider I/O; reuse zeros admitted bytes.

## Native validation and traffic

Used the pinned compiler from ver1/tools/env.sh, locked offline dependencies,
jobs <= 8, and the exclusively flock-leased main-native target. Exact commands
and paths are in receipt.json. No Wasm build, PocketIC measurement or claim was
made by this agent.

| Candidate | Native gate |
| --- | --- |
| A | 10 engine integration tests and 1 doctest pass |
| B | 2 engine unit tests, 10 integration tests and 1 doctest pass |
| C | 218 collection unit tests, 20 collection integration tests, 13 engine tests and 15 doctests pass; 1 existing opt-in screen ignored |
| D | 14 engine tests and 1 doctest pass; full output saved in native-D.log |
| E | 15 engine tests and 1 doctest pass, including actual Store Memory/catalog compile and evaluation; output in tagged-fix-native.log |

The passing native access-ledger assertions establish these unchanged spans:

| Request | Provider traffic |
| --- | --- |
| Narrow 32-byte span | 1 read, 32 bytes |
| 32 bytes crossing a physical block | 2 reads, 8 + 24 bytes |
| Two collection nodes, one shared workspace | 2 reads, 4096 bytes each |
| Collection retirement/Drop | No stable reads or writes |
| Rejected external identity, authority or bounds | No stable reads or writes |
| 131-owner reopen and retained checks | 1 startup read of 16 bytes; no subsequent metadata stable reads |

These observations establish neither direct first-read-helper selection nor
heap-region charges. Actual complete-call instruction, latency, capacity,
rollback and KEEP comparisons remain with the parent.

## Required ABI fix after D

The combined canonical build rejected D before Wasm because Option<Block>'s
implicit native enum representation is outside the ABI checker's supported
null-pointer recipe. Behavioral native tests did not exercise an actual owner
memory declaration and therefore missed that separate compile-time boundary.

Commit E uses a private `#[repr(C, u8)]` FirstBlock with explicit Empty=0 and
Owned(Block)=1 cases, derived through the ABI library's supported Tagged recipe.
The payload still owns the real move-only Block; replacing Owned with Empty
runs its normal Drop. The empty-first/empty-rest invariant and all owner,
generation and byte-range checks remain. There is no hand-written unsafe tag
recipe, checker waiver, compatibility adapter or fake owning handle.

The derive requires the ABI dependency and its raw-receiver feature in the
engine. An added Store dev-dependency supports tests/owner_contract.rs, which
declares a real owner Data containing Root and Collection, builds its const
root catalog and evaluates its digest, then exercises empty/one/multiple block
transitions through an installed Store owner. All three affected Cargo.lock
files add only the required dependency edges; no version changes occur.

The explicit carrier grows the expected native64 Collection from D's 104 to
112 bytes. The extra tag/padding and resulting allocation placement must earn
their cost in actual matched trials. A through C remain alternatives if D+E
does not improve the complete workload. Final source and expanded scope are
frozen in receipt.json and candidate-E-tagged-fix.patch.
