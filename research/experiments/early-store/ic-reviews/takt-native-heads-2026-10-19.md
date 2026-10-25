# Private Takt heads: independent IC review, 19 October 2026

Frozen runtime `87e836c4` has no source-review blocker. This is read-only review;
no build or benchmark is repeated. The [receipt](takt-native-heads-2026-10-19.json)
pins the three reviewed Takt files and the full-eight observer audit.

Execution and Node heads are private values. No public ticket, snapshot or saved
carrier exposes their former Cell locations. Execution setters capture a logical
execution ID; Node setters capture the typed owning node map and original key.
They replace only an existing entry. Missing entries remain absent. This relies
on checked monotonic IDs and the sole-owner boundary; NativeMap is not an alias-
preserving replacement for arbitrary public Cell identities.

The engine has no await. Handler preparation lifts owned input before returning
its future. Replies re-resolve execution/node/visit/version/attempt; physical
handler ledgers and durable addresses remain separate. Saved-execution progress
publication still skips unchanged Running heads. Admission and child creation
insert intentionally; completed child/root paths retain the removed flag that
suppresses obsolete setters. Definition transition still checks physical calls
and unresolved addresses, then builds the converted graph through ordinary typed
collections. No raw slots, Store views or private addresses escape into workflow
methods or across await.

Data/Error fields stay in immutable ValueSlot 384/64 wrappers. Their representation
contains bounded bytes or a Cell handle, not the generic T::Slot itself. Thus the
private Node/Execution head widths remain bounded independently of million-byte
fixed Data/Error slots; the external Cell payload path retains its existing full
allocation bound. The native large-contract test exercises that instantiation,
while separate actual IC primitive tests exercise two-megabyte dynamic bodies.
Neither test alone substitutes for the engine's checked upgrade/async lifecycle.

Terminal trim runs only after root completion removed the root node and its map
is empty. Replacing that backing releases the old owner through normal scope
finalization and bounded retirement. Nonempty/addressed maps remain owned, and
active maps keep ordinary slab reuse. This does not newly claim Motoko parity
for every existing nonempty terminal/cancellation path. Forget/expiry still
remove an execution's independent node-map ownership without a global scan.
The unrelated result-retention fix is inactive in this workload: even the total
2,400 workflows per canister are below each typed engine's 4,096-result limit.

Full-eight complete-entry instructions fall from 1,196,059,712,206 to
1,093,159,110,917 (−8.6033%). Entries fall 31,710→30,645, feed-plus-drain rounds
217→212 and batches 4,610→4,264. All 19,200 workflows/594,000 visits/180,000
logical deliveries/27,600 blocks/360,000 frames/202,800 attempts match, with zero
workflow, transport, physical, callback and scheduler tails or errors. Counter
sums and peer/continuation/timer callback closure independently verify. Ordinary
and observer placement/latencies match; ordinary raw is hash-verified from the
previously archived 8565 packet. Cycles are a separate metric. Existing 512 block
samples and retained certificate-prefix checks are preserved; all final hashes
are not claimed to be flushed.

This modest drain gain does not establish twofold Motoko throughput or an
isolated capacity limit. Canonical fresh-interface equality and the retargeted 16-case Takt KEEP/async
lifecycle gate now pass. Their [independent audit](takt-native-heads-lifecycle-2026-10-19.json)
verifies 502 source hashes, all 24 canonical output hashes, the unchanged native
runner and all 16 assertions. The actual IC run takes 9.167 seconds; build wall
time is separate. This qualifies the newly compiled representation, without
claiming implicit adoption of an old prototype's Cell-head layout. The tiny primitive SDK gate's explicit
+6/+10 retained instructions remain recorded, separate from root's judgment that
those changes are not material. Descriptor-cache candidates are excluded.


The [independent Chat audit](takt-native-heads-chat-2026-10-19.json) also passes.
It verifies 295 source hashes, 14 unchanged diagnostic harness files, six fresh
canonical outputs, complete endpoint sums and callback closure. Whole returning-
entry instructions fall from 1,614,564,245,103 to 1,602,790,089,653 (−0.72925%).
Ordinary cycle charges fall 0.47331%, reported separately. Fixed-offer rounds
remain 129. Exact totals are 79,920 unique commits, 323,676 visits, 83,916 attempts,
157,352 wire frames and 9,037 evictions, with all errors and tails zero. The
corrected run uses the pinned diagnostic entrypoint; an earlier wrong-entrypoint
attempt is excluded. These results do not establish higher Chat capacity.
