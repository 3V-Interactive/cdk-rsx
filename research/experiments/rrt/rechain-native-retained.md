# Rechain direct native retained conversion

18 October 2026. This records the representation audit, shared SDK boundary and
implemented replacement. Native tests and the native archive/ledger PocketIC
lifecycle suite pass, as do the source basic/multichain actual-IC suites. Final
builds with the compile-only ModuleRef constant-evaluation fix passed an explicit
unchanged-source guard.
Earlier encoded-layout artifacts are historical controls. This prototype needs
no encoded-to-native compatibility release or second persistent runtime.

## Ownership and representation

Rechain owns chain history, replay evidence, archive transfers and certification
inputs. Reducers own business state in separate opaque modules. Representation
changes preserve private commit authority, synchronous local dispatch, exact
canonical bytes and one root-owned graph. Runtime services bind once and do not
know their attachment path.

| Owner | Previous encoded representation | Native replacement |
|---|---|---|
| Runtime chains | Map values containing two bounded strings, limits, log and counters | Native Map of owning native chain Cells; cold name/description Cell separate from hot head/count/deadline fields |
| Local history | Encoded AppendLog records with Blob payloads | Native AppendLog of fixed descriptor slots with owning immutable Bytes handles |
| Replay receipts | Ordered Map of digest to block/expiry | Native HashMap with direct 32-byte digest hashing and two-u64 values |
| Replay expiry | Ordered `(expiry, digest)` index | Native ordered Map with an explicit repr(C) key and bounded prefix iteration |
| Archive registry | Encoded Map of Principal/caps/count/full flag | Native ordered Map of fixed native slots, maximum 64 destinations |
| Archived ranges | Encoded tuple key and range record | Native ordered Map with explicit `(chain,start)` key, predecessor and per-chain range scans |
| Pending transfer | Optional fixed runtime record | Same scalar module fields preserving exact destination/start/count/range identity |
| Archive destination chains | Encoded Map of start/log handle | Native Map of native slots and native descriptor logs |
| Reader | Source Principal, chain, next index, initialization and last hash | Existing fixed opaque module fields; no collection needed |
| Basic/multichain Objects | Encoded object Map and Blob names | Native Map of owning native object slots and immutable Bytes names |
| Basic arbitrary counter | Blob holding minimal little-endian Nat bytes | Native Bytes; public arbitrary Nat is not narrowed |
| Multichain Audit | Count and optional last entry with Blob message | Existing fixed module envelope with owning Bytes message |
| Fourcans work reducer | Owner Principal, five counters, total and last caller | Fixed scalar module fields; no collection to replace |

Private module envelopes still use ModuleRef and the root's inherited placement.
Their small attachment/scalar fields are separate from the native collection
representation. Public Rechain constructors no longer take a Storage selector;
native resources explicitly allocate in retained memory. Encoded collections
placed on retained memory are not an alternative native implementation.

## Shared SDK additions

Native Map now exposes first/last, predecessor/successor, lower/upper bounds and
allocation-free scoped ordered iterators. Reader borrows end before following
owning payload handles; callbacks must not reenter mutable Store access while a
raw arena borrow is live. Replay admission counts only the bounded prefix that
its matching commit can remove, without allocating a candidate Vec. Commit uses
one writer per index and skips both writers when it has no identity or expiry.

Native AppendLog is a thin semantic wrapper around the segmented native Deque.
It adds no resource or metadata. Positions are absolute and monotonically
advance; prefix pruning never resets the next position, including when empty.
Pruning is explicit and bounded. Owning removed slots release their child edges,
while physical segment capacity can be reused. This avoids a fake enormous
HistoryRing limit or a second log allocator.

Store-native dynamic fields use `Native` lowering/lifting to fixed owning slots.
`NativeSlice<T>` holds immutable native values in one contiguous allocation when
possible, otherwise in private segments under one resource. It writes payloads
directly into allocated retained blocks, without a payload-sized scratch Vec.
The small directory for segmented values is distinct from payload data. Native
Bytes wraps the same primitive; there is no parallel allocation implementation.
A 1,000,000-byte canonical block fits one contiguous allocation. `with_chunks`
exposes direct immutable slices; `to_vec`/`to_bytes` explicitly request a copy.
No direct API silently falls back to copying noncontiguous storage.

Bounded byte/text values use a 40-byte ByteSlot: length plus 32 inline bytes or a
native byte-resource identity. Empty and short values allocate nothing. Text
versus bytes and the declared bound belong to the contract. Public borrowed
`from_bytes` validates the bound and text UTF-8 before allocating; already-valid
bounded Native values do not repeat those input checks. Bounded native vectors
have an explicit empty branch with no resource or outgoing edge, not an invented
ResourceId sentinel. Nonempty vectors hold native element slots, including
nested owning values, without per-element value Codec work.

The shared PrincipalSlot stores length plus all 29 possible principal bytes;
comparisons use actual principal bytes, not padded bytes or a fixed 10-byte
assumption. Native object keys retain all 17 bytes needed by DCID's 131-bit framed
canister/block identity. Public Nat/Int DTOs remain source-compatible.

## Hot layout and exact canonical bytes

Old ChainState encoded a bounded name and 2,048-byte description together with
frequently updated head fields. Simply placing huge fixed text buffers inline
would remove decode work while retaining unnecessary copying and page pressure.
The new native head Cell references a separate cold information Cell. Dispatch
lifts only scalar fields and handles; saving the head does not re-lower strings.
Unchanged log/cold-info reference deltas cancel rather than rewriting ownership.

Each canonical block retains exactly the original CandidX payload bytes. The
native descriptor stores its Bytes handle, length, parent hash, timestamp and
cumulative byte offset. Retention uses metadata for age/byte target searches;
it never needs to scan payloads. Canonical serialization and SHA-256 semantics
are unchanged. Archive append validates the whole supplied batch, admits a
prefix, creates payload handles and appends prepared slots through one writer.

Remaining costs to profile include two small chain-directory lookups for a
normal load/save, another head read when archive scheduling is enabled, and one
Store resource per immutable canonical payload. Native lowering itself does not
copy dynamic payloads on those paths. Canonical serialization and cryptographic
hashing remain source-required work. Do not claim a speedup until current
artifacts run under the same IC workload as the frozen baseline.

## Safety and upgrade contract

A copied native handle is an owning graph edge only when published into live
stored state. Native collections accumulate ReferenceChanges during raw access
and apply them after the borrow. Replacement, pruning, clear and retirement visit
only live initialized values. Multiple aliases retain the same child until the
last owning edge disappears. Root detach and bounded retirement retain the same
Store lifecycle rules as other modules. There is no local rollback journal;
traps rely on IC execution rollback.

Signatures include native slot layout, offsets, alignment, active representation
semantics, bounds and descendant graphs. ResourceId/StoreId native field layout
uses the shared IDENTITY_ABI; equal size alone is insufficient. ByteSlot,
BoundedSlot and PrincipalSlot hash actual physical offsets and alignment. Cold
Codec boundaries reject invalid lengths/tags; ordinary native reads do not run
schema validation again. Raw ResourceId deliberately does not implement
Retained: typed handles carry the correct descendant contract and visitor.

Retained data shares the Wasm memory budget: with the 1 GiB ordinary-runtime
prefix the usable retained address space is roughly 5 GiB. Permanent history can
need explicitly stable placement in a future separate representation, but this
requested native workload must report its capacity honestly. The old stable
artifact and source snapshot remain a historical comparison; no hidden encoded
retained fallback is retained in this port.

## Qualification status

`cargo test -p cdk-rsx-rechain` now passes 33 behavior and wire tests: 13 core,
six archive/retention, three certification, eight library/cleanup tests, one
native parent-Map lifecycle test and two typed-reader tests, plus the compile-fail
commit-token authority test. The final rerun against the descriptor-domain fix
is recorded in `rrt/tmp/rechain-final-domain-tests.log`. Exact canonical block/hash and replay vectors pass,
as do archive partial acknowledgement/reopen, source-bound reader prefixes and
retention metadata searches. A new 1,003-receipt test verifies same-deadline
ordering, reopen, distant duplicate lookup and bounded 1,000 + 3 cleanup. Log:
`rrt/tmp/rechain-native-retained-tests.log`.

The native byte foundation passed eight tests covering contiguous/segmented
boundaries, alias retirement, nested native values with codecs that deliberately
panic, root-owned replacement, zero-size elements and all Principal lengths.
The final rerun includes the public-input boundary test and physical-offset
contract edits; all eight pass (`rrt/tmp/retained-bytes-final.log`). Native Map/Deque/AppendLog have their own
ownership, absolute-position, reuse and reopening tests.

The native application gate passes: source basic and multichain each have one
behavior test, ledger has two reader/reopen tests, and archive root compiles.
All four tests pass with the native representation; log
`rrt/tmp/rechain-native-app-tests.log`. The basic/multichain source-example IC
suite also passes separately on final guarded native artifacts. Historical encoded PocketIC reports do not
qualify this representation.

Actual PocketIC native lifecycle passes on the final guarded archive/ledger
artifacts. It checks business rejection, IC trap rollback after dispatch,
automatic three-destination fleet and partial rollover, complete canonical hash
chain, async source/archive reader projection, BLS certificate/witness,
ledger/fleet KEEP with archive version increments and resumed block 13/value 91.
Evidence: `qualification/rechain-native-ic.json`, including raw archive and exact
installed gzip hashes. The final archive/ledger Wasm bytes equal the separately
qualified pre-const-fix artifacts; the new receipt records current source inputs.

The original basic and multichain example suite also passes on actual PocketIC:
161-bit Nat, complete DCIDs, rejection without consuming IDs, deferred tip
publication, KEEP with an unpublished tip, idle scheduler, independent typed
chains and certified tips, and automatic quiet audit archival after the original
one-hour deadline survives a halfway-through KEEP. Evidence:
`qualification/rechain-native-examples-ic.json`.

The canonical builder itself assumes unchanged sources; it does not fingerprint
them. `rrt/tests/rechain-ic/build.py` adds an external guard over the SDK, tools,
Rechain/Reactor/codecs, the four examples, runner and pinned manifests/locks.
It builds the archive first and records the exact artifact supplied to the
ledger/multichain build scripts. A build spanning a source edit is rejected even
when host descriptors and Wasm independently compile. The first multichain build
spanned the ModuleRef constant-evaluation edit and is excluded from qualification.

After the guarded artifacts were finalized, Rechain, replay, archive and reader
opaque memory handles gained repr(C)+Retained for native parent Map composition.
The lifecycle test passes: a parent Map owns all four handles, public services
work independently of attachment location, aliases survive reopening, and every
child rejects a stale transient handle after its last stored alias is retired.
ModuleRef supplies the owning native graph; child fields remain private.

The final descriptor-domain source revision passes all 33 Rechain behavior tests plus the
private commit-token compile-fail test and two typed-ledger tests. Typed Reader
complete-batch decoding, partial/zero acknowledgements, transient timestamp
reset and shared Control cleanup/backoff/scope-deferral tests pass. Log:
`rrt/tmp/rechain-final-domain-tests.log`. The expanded typed Reader/cycle-observer
actual-IC gate passes on separate guarded artifacts
(`qualification/rechain-typed-source-guard.json`, `rechain-typed-ic.json`); the immutable final-native
baseline reports above remain valid for their exact source and Wasm bytes.

The shared cleanup cache refinement passes six focused native tests, including
new earlier/later/empty deadlines, preserved retry deadlines and unchanged empty
expiry allowing inline Interactive work. It avoids a Control dirtiness side
effect on ordinary unchanged business commits. Evidence:
`rrt/tmp/rechain-cleanup-tests.log`. This is a scheduler-path correctness gate,
not a standalone throughput measurement.
