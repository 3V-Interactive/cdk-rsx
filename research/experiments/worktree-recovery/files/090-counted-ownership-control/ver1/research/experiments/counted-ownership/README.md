# Counted ownership publication prototype

This isolated SDK prototype starts at exact main `dadc33aa`, without descriptor
cache, newer terminal layouts, Candid or compiler changes. It replaces repeated
per-occurrence Store graph publications with one checked nonzero-count operation.
It is not selected, IC-qualified or a throughput claim.

`StoreWrite::retain_count/release_count` take `NonZeroU64`. One-occurrence helpers
use the same implementation with count one. Native ReferenceChanges and encoded
Object deltas use counted calls; MigrationWrite and BirthWrite forward them with
unchanged constructor-source authority. Logical counts are visible immediately,
positive changes precede negative changes, and explicit operation revisions
advance by amount. Reclamation still removes an entire counted edge with its
existing one-unit revision effect. No lifetime boundary or reclaim budget changes.

An existing pair changes only leaf count, source revision, target inbound count
and target revision. These are coherently published as fixed fields; both
Store control copies and scope descriptor/object admissions follow the existing
full-save invalidation rules. The full pair/allocation/reverse-neighborhood
checks remain. No allocator or user callback intervenes between admitted facts
and these narrow writes. New-edge and last-edge structural paths still allocate,
refresh descriptors after allocation, maintain reverse links for unrestricted
graphs, and free the same nodes. Per-source edge evidence and rank/cycle guards
remain. No per-owner total substitutes for source ownership.

The focused tests compare counted publication with repeated one-occurrence
operations across counts 1/2/7/32, ranked/unrestricted resources and retained/stable
arenas. An independent pair-count model checks immediate inbound values; resource
metadata, revisions and allocator statistics agree after every operation. Before
any unlink, complete images also agree. After freeing a leaf, its unreachable
payload retains its former count: repeated releases leave one, counted removal
leaves the old multiplicity. Free bytes have no historical-value or zeroing
contract, so no extra writes are added to erase that difference. Tests also cover
last detach/reattach, finalization, exact budget-one cleanup, late simulated host
abort, over-release, overflow, wrong Store/owner, rank/cycles and stale serial
reuse. Constructor tests verify multiplicities and reject both counted operations
from an adopted source.

The first Store/Collections gate passes 888 tests across 125 result groups.
The final constructor case and stale-reuse focused rerun pass separately. Native
snapshot restoration is a test-host simulation, not a substitute for actual IC
rollback/KEEP qualification. A first test preflight used an unsupported array of
Option<Object>; it was replaced by the ordinary supported tuple before passing.
An earlier full-image assertion was corrected to distinguish unreachable free
payloads from live state; both failed development receipts are retained.

The matched raw-Store host probe includes one module root, population in an
earlier committed scope, per-update eight-unit maintenance, final detachment and
complete budget-one drain. Cases keep pair counts alive with two common anchors
or repeatedly create/remove the last pair; multiplicities include one. Whole
logical sequences and per-phase times/backend requested traffic are reported.
The unchanged-reference case preserves the compiled same-reference fast path.
Backend byte counts exclude direct native arena traffic and are not IC memory
tracking charges. Actual measured results and source receipts will follow.
