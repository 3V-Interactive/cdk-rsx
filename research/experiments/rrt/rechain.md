# Rechain port: contracts, changes and coverage

Source read-only checkout: `/srv/shared/code/rechain`, HEAD
`e3e0f24e2f01f6b0239591fc093d134037c5d9ff`, inspected 2026-10-18.
Actual working-tree files are the authority; HEAD alone does not imply a clean
checkout. Source `LICENSE` is MIT (preserved in the crate); `mops.toml` says
Apache-2.0. The port follows the actual license rather than copying that metadata.

The sibling CandidX Rust implementation at HEAD
`94c2868988d98e8f660a9aa569a0ebc36fcda8ea` supplies the actual `cx` canonicalizer,
direct typed encoder and complete shared vector corpus. Its four source files
are copied unchanged into `cdk-rsx-candidx`; its MIT license is preserved.
Package/import names and workspace build metadata change. Canonical blocks use
this encoder; peer RPC continues to use ordinary Candid.

## Durable ownership and synchronous dispatch

The source `src/lib.mo` has one Runtime for all chains, and a typed Chain per
stream. A reducer validates its action against its own state and returns a commit
closure. Every reducer validates before encoding/storage; only then does Rechain
append, invoke all commits, advance the stream ID and call the one listener.
Business rejections leave all these unchanged. IC execution rollback owns traps.
Unrecorded cleanup streams still advance their own IDs but save no blocks.

RSX has one opaque Runtime memory module attached to the actor root. App reducers
have independent opaque memory modules; runtime services do not know attachment
paths. `Prepare<Action>` on a service view bounded only by `Access` returns an
owned plan; `Commit<Action>` is separately implemented under `MutAccess` and
requires a library-issued `CommitToken`. Tuples prepare completely before any
commit. The application's composition service binds the reducer tuple and
listener semantics, and exposes dispatch plus read-only selectors. The token is
not a sandbox against deliberately malicious implementation code; purity and
own-state validation remain reviewed conventions, as in the Motoko version.

A `Chain` marker gives the stream a compile-time action type and constant ID.
`ChainConfig::of::<Main>` registers the ID at installation; duplicate IDs/names
are rejected there. Dispatch does not compare runtime `TypeId` or schemas.
A maintenance stream uses a distinct action enum with no business cases. Unlike
Motoko's Chain object, no second per-chain listener registry is constructed on
each request. Hosts must bind one composition service at startup.

Permanent history uses native retained `AppendLog<StoredBlockSlot>` with owning
immutable `Bytes` handles, under the same Store allocator as every other module.
Native chain-head Cells separate hot counters/hash/deadline fields from cold
name/description Cells. Replay uses native HashMap receipts and ordered Map expiry
keys; archive maps hold native slots. Public constructors no longer take Storage.
The port does not recreate Motoko's RegionLog/Arena/free-page allocator or cache
in parallel to Store. Absolute log positions survive bounded prefix pruning.
Only acknowledged archive prefixes may be removed. Ordinary heap values are
transport buffers, prepared plans and transient certificate caches, never the
authoritative ledger/replay/cursor state.

## Exact bytes and replay evidence

Block hashing is unchanged: SHA-256 of `"rc"`, one parent-presence byte, optional
32-byte parent, then original canonical payload bytes. Typed local encoding is
canonical by construction; it does not run a second parser. Incoming archive and
reader blocks are canonicalized and compared before any application mutation.
Hash tests use independently frozen SHA-256 vectors; canonicalizer tests contain
the cross-language shared corpus. Hash compatibility requires identical action
Candid types, values and names, not merely similar Rust field meanings.

Idempotency preserves `rechain:idempotency:v3`: domain tag; u64 big-endian framed
caller; memo marker and bytes; creation marker/value; expiry marker/value; framed
selected identity bytes. Receipt time is excluded. Duplicate lookup precedes
admission expiry and business revalidation. Creation age is checked before both.
Recognition expires exactly 24 hours after creation, with no future drift.
Expired or uncertain effects do not become permission for a replacement.

The RSX expiration index is an ordered `(expiry, fingerprint)` map instead of an
expiry-to-List map. This removes mutable nested list buckets and gives direct
bounded pruning. Validation counts only records that the same at-most-1,000
commit can reclaim, and never mutates. The record index and expiration index
change only under dispatch authority. No metadata means only bounded cleanup;
a memo without creation time is rejected. Exact identity normalization remains
an application adapter contract preserved across retries/upgrades.

## Reader, archive and certification mechanics

Reader memory freezes its source Principal, chain, next index and last accepted
hash. Verified batches bind that source/chain/cursor; a reply from another source
or a stale response cannot advance it. Sorting retains only a contiguous prefix;
conflicting duplicate IDs, invalid canonical bytes and broken links reject before
application code. The application may acknowledge a strict leading prefix and
return an application error. Only that prefix's position/hash becomes durable.
The shared-Reactor poll driver follows archive redirects to depth eight, launches
parallel owned calls, and drains every launched call before releasing weighted
callback permits. A 120-second generation lock excludes stale replies; timeout
does not free their physical permit. `new_last` lazily resolves the source tip.
The earlier encoded-layout PocketIC qualification passed asynchronous source
and archive reads, projection replay and cursor restoration across KEEP. The
new native representation requires fresh artifact qualification.

The archive receiver has its own opaque root-attached memory, fixed owner and
fixed capacity. It validates the complete request, including the suffix that may
not fit, before appending any prefix. Only the owner may append. Exact overlaps
are idempotent, divergent overlaps reject, gaps reject, and non-genesis chains
retain their external parent link. Each destination can host many chain ranges.

Source Runtime memory contains the shared registry (maximum 64 destinations),
range directory and one pending transfer. Preparing freezes destination and exact
source interval before await. Failures and reopen retain that identity and keep
source blocks. An acknowledgement validates destination, chain, interval,
accepted prefix, total records and archive range before source release. Partial
capacity leaves the remaining source intact. Native state-machine tests do not
replace actual cross-canister rollback/upgrade tests.

The adaptive `Publisher` reconstructs from durable chain tips, never log replay.
Its transient latest/dirty/published maps and IC hash tree preserve published
snapshots under load: each successful record adds 250 ms credit, hot mode enters
at 750 ms, leaves at 250 ms, and publication has one fixed 1 s deadline. Registering
another chain does not publish someone else's deferred tip. Proofs use the same
`rechain/chains/<one-byte ID>/{state,last_block_index,last_block_hash}` paths and
ULEB128 indices. `rechain_canister!` wires the IC `certified_data_set` hook, certified public
queries and shared Reactor deadlines. Published witnesses remain snapshot-bound.
Native hash-tree tests passed, as did BLS certificate/witness checks for the
earlier encoded-layout PocketIC artifact.

## Explicit differences and remaining work

- Internal IDs/times remain bounded `u64`. Public get-blocks, archive callbacks,
  chain-info and certified-tip counters use source Candid `nat`; action DTOs use
  `Nat`/`Int` when canonical parity requires them. The private RSX archive append
  protocol differs from Motoko's archive storage-stat protocol and is not wire
  interchangeable. Compare actual request/reply lengths in benchmarks.
- Record and payload-byte caps are explicit and enforced before mutation.
  Motoko's independent Region page caps and cache settings are not copied; RSX
  owns placement and physical allocation. Payload-byte caps exclude allocator
  overhead. Chain-info settings expose these RSX-specific policies rather than
  claiming the old physical-page fields have the same meaning.
- Local get-blocks preserves order/overlaps and caps at 1,000 blocks / conservative
  1.45 MB, with source-style function-reference archive redirects.
- Automatic fleet creation, staged installation, funding, KEEP upgrades and
  coalesced record/byte/age retention are implemented on the shared scheduler.
  A selection freezes its target before await, and verified acknowledgements
  release only exact accepted prefixes. Destination creation persists an intent
  and then a known principal; an unknown create outcome blocks for explicit
  reconciliation instead of inventing a replacement identity. Physical Store
  page pressure is not separately reimplemented.
- The reader and archive host macros open fresh short root scopes. Owned request
  bytes and permits cross await; no Store view does. The recorded ledger fixture
  exercises the composition, but it is not a substitute for the original heavy
  four-canister workload.
- No whole-log rehash occurs during ordinary reads or startup. An unchanged
  memory handle is adopted by RSX lifecycle; changed application contracts use
  their module's explicit successor converter. The recorded ledger fixture
  qualifies actual ledger/fleet KEEP and post-dispatch IC trap rollback.

## Source-to-port tests

The last completed pre-conversion native run passed 23 Rechain tests (12 core, six archive,
three certification, one reader-range and one public-settings wire test), one compile-fail token authority
test, and the archive canister's native compilation. The copied CandidX suite
passed all 27 tests. The ledger fixture passed native dispatch/reader/reopen and
lazy `last` initialization tests. This regression run includes the current shared
scheduler changes. The fourcans crate passed six tests including three ledger
tests. Two actual
Motoko Action payloads and rc hashes match exactly after Rust decode/re-encode;
provenance is `qualification/fourcans-canonical.json`. The archive passed the
canonical Wasm/Candid pipeline. The ledger compiled its actual Wasm host glue but
initially exceeded the immutable static-data zone; deterministic build-time gzip
addresses that without weakening the validator. The final archive is 1,436,740
bytes and its deterministic install gzip is 413,459 bytes; the ledger is
3,765,362 bytes. Actual PocketIC qualification passed creation of three archives,
partial rollover, complete hash-chain retrieval, BLS certificate verification,
post-dispatch trap rollback, ledger and fleet KEEP, and reader recovery. Each
archive's canister version increased once across the upgrade; management status
reported the exact supplied gzip hash. The reader and ledger both reached 91
after block 13. Those artifact hashes predate the subsequent public-settings DTO
and canonical-codec allocation-scope updates; native tests cover the updates,
while new matched IC builds are tracked separately. Evidence: `qualification/rechain-ic.json` and
`qualification/rechain-archive-artifact.json`.

| Source behavior/tests | Port coverage | Status |
|---|---|---|
| reducers, listeners, creation_thunk, example_reducers | two-phase tuples, listener after commits, rejection-before-write | native core and original-example tests plus guarded native example PIC pass |
| multichain, runtime_binding | constructor duplicate config and typed stream IDs, independent history | per-chain native core passes; exhaustive binding/roles pending |
| blocks, phash, idempotency_fingerprint | actual cx encoder/corpus, hash links, frozen fingerprint vectors | native pass; independent frozen block vectors pass |
| idempotency, idempotency_fuzz | age/future/deadline/duplicate/capacity, bounded commit cleanup | deterministic native pass; fuzz corpus not fully ported |
| storage, collections, tiers, arena/store fuzz, storage_growth | Native AppendLog/Bytes replaces Region allocator | semantic caps tested; source physical allocator cases require adapted RSX qualification |
| reader_ack, reader_partial, reader_fuzz | canonical/hash contiguous prefix, partial acknowledgement, stale cursor | native deterministic pass; async transport cases pending |
| reader_permits/send_failure/delayed/archive_calls/noarchive | physical permits, generations, redirects | actual source/archive polling and KEEP pass; source adversarial delayed/send-failure suite remains incomplete |
| archive_reply/storage/recovery_fuzz/upgrade | owner/auth, complete prevalidation, exact retry, pending and verified prune | six native tests and actual fleet rollover/KEEP pass; full source recovery-fuzz corpus pending |
| adaptive_cert, cert, certification benchmarks | transient adaptive Publisher and typed IC witnesses | three native tests, actual BLS/witness and source burst/deferred/idle-timer cases pass |
| basic and multi-chain examples | faithful source reducers, selectors, DCID thunks and policies | both source-example native tests and guarded native PIC pass; counter/reader fixture is separate |

The complete upstream test inventory is preserved separately in
`rechain-test-inventory.json`; missing cases remain explicit rather than treating
one representative test as a full suite port.

The source **basic** example combines counter and object reducers on chain 0,
prepares a DCID from that chain's next block before dispatch, and registers the
same creation thunk as a typed Reactor endpoint. Its tests include rejected
creation without ID consumption, selector privacy, deferred certificates, no
idle timer and restoration with an unpublished tip. The **multi-chain** example
uses unrelated object/audit action types, independent numbering, one shared
archive fleet and an audit-only age deadline that survives upgrade. These are
distinct from the recorded-counter/reader qualification fixture. The sibling
`cdk-rsx-dcid` crate reuses the matching sibling Rust codec and property tests
for both example ports and chat.


### Original basic and multiple-chain examples

`examples/rechain-basic` and `examples/rechain-multichain` now port the original
applications rather than treating the archive/reader fixture as their substitute.
Both have native source-derived behavior tests that pass. They preserve typed
public Nat/DCID records, synchronous creation thunks, separate reducer memories,
readonly selectors, ordinary-Candid Reactor creation routes and standard Rechain
queries. Basic retains an arbitrary-size Nat counter. Multi-chain uses unrelated
Object/Audit action types, independent IDs and the source audit age policy.
Private object keys reserve all 131 bits needed by a u64 block index plus the full
canister number and DCID framing. Public larger IDs remain Nat and miss normally;
the library's history address ceiling remains u64.

The actual-IC runner source is `tests/rechain-ic/src/bin/rechain-examples.rs`.
Its guarded native artifact builds and actual PocketIC execution pass; evidence
is `qualification/rechain-native-examples-ic.json`. The independently qualified
archive/reader fixture remains separate evidence. Scheduler diagnostics
report measured RSX counters; they do not fabricate source-specific driver counts.

`TypedReader<Action>` now reuses the raw reader memory/cursor and decodes the
complete verified batch before application callbacks. It tracks the last
accepted action timestamp transiently, resetting on reconstructed bindings.
`rechain_reader!` accepts error/cycle callback expressions and delivers errors
outside the Store scope; application observers can open their own scope. The
optional cycle callback uses the IC call-context instruction counter across the
async poll. Native typed/stale/partial/zero tests pass. The expanded ledger IC fixture also
passes on separately guarded artifacts: `qualification/rechain-typed-ic.json`.
It checks application errors opening a fresh root scope, partial/zero prefixes,
accepted timestamps, async poll instructions and timestamp reset/resume on KEEP.

Shared `cleanup::Cleanup` now replaces Fourcans' local helper. It runs at source
Control priority, bounds pruning through the private unrecorded dispatch, and
backs off known rejection from one to 60 seconds. `changed(next_expiry)` marks
readiness without opening a root scope; nonempty unrelated updates preserve
backoff, empty expiry resets it. Four native tests cover this behavior and
propagation of storage failure. It adds no timer, index or persistent runtime.

### Native retained representation and qualification

The current prototype uses specialized native retained collections throughout
Rechain and the four owned examples. Native HashMap stores replay receipts;
native Map indexes expiry and chain/archive directories; hot chain Cells refer
to cold descriptive Cells and native AppendLog descriptors; immutable Bytes
hold exact canonical payloads. Module envelopes remain root-attached opaque
memory. There is no encoded-on-retained collection fallback. The complete
layout and ownership audit is [rechain-native-retained.md](rechain-native-retained.md).

The final descriptor-domain suite passes all 33 behavior/wire tests plus the
compile-fail private commit-token test. It includes typed Reader, native opaque
parent-Map ownership and all six cleanup scheduler tests. Canonical vectors, archive recovery, partial acknowledgement,
retention metadata searches and source reader/replay semantics pass. The new
same-deadline test covers 1,003 receipts, reopen, distant duplicate lookups and
bounded 1,000 + 3 expiry cleanup. Log: `rrt/tmp/rechain-native-retained-tests.log`.
The source basic and multichain each pass a native behavior test, ledger passes
two reader/reopen tests, and archive root compiles; log
`rrt/tmp/rechain-native-app-tests.log`. Eight shared dynamic-byte tests also pass.

The actual native archive/ledger PocketIC suite passes on final unchanged-source
artifacts, including business rejection and IC rollback, automatic three-archive
fleet/partial rollover, canonical hash chain, asynchronous reader projection,
BLS certificate/witness, ledger/fleet KEEP and resumed block 13/value 91.
Evidence: `qualification/rechain-native-ic.json`. The separate basic/multichain
suite passes arbitrary Nat/DCID, rejection, independent streams, deferred
certification, idle scheduling, canonical KEEP and quiet age-based archival
restored across KEEP: `qualification/rechain-native-examples-ic.json`.
The external guard in `tests/rechain-ic/build.py` passed with unchanged inputs and
records exact archive provisioning artifacts. Earlier encoded-layout reports
remain historical evidence. Subsequent opaque-handle Retained composition work
is qualified separately from these immutable artifacts.

After those immutable artifacts, the four opaque library handles gained native
Retained support. A parent native Map test passes alias ownership, independent
service binding, reopening and final retirement of all four module graphs.
The final descriptor-domain parity gate passes 33 Rechain behavior tests, the
private-token authority doc-test and two typed-ledger tests; log
`rrt/tmp/rechain-final-domain-tests.log`.

The shared cleanup cache refinement passes six focused native tests, including
new earlier/later/empty deadlines, preserved retry deadlines and unchanged empty
expiry allowing inline Interactive work. It avoids a Control dirtiness side
effect on ordinary unchanged business commits. Evidence:
`rrt/tmp/rechain-cleanup-tests.log`. This is a scheduler-path correctness gate,
not a standalone throughput measurement.

The typed-reader artifact pair passes its unchanged-source guard and complete
actual PocketIC lifecycle suite against the final descriptor-domain fix. The
ledger is 3,604,477 bytes and archive 1,464,137 bytes; exact hashes and gzip/module
hash linkage are recorded in `qualification/rechain-typed-source-guard.json` and
`qualification/rechain-typed-ic.json`. The latter records 27 reader polls, two
intentional application errors, zero transport/validation errors and accepted
timestamp 13. Poll count is not IC cycle currency, and its last poll instruction
observation is correctness instrumentation rather than a matched benchmark.

One convenience difference remains explicit: TypedReader currently supplies
standard Candid decoding; the source accepts a custom decodePayload function.
The raw verified Reader still permits custom projection. A stateless optional
typed decoder constructor is staged for the next unfrozen source window; it
needs no new persisted state or transport.
