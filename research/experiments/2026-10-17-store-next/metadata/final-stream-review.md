# Final streamed upgrade: independent source review

No source correctness blocker was found in the selected fallback
`788e7ba`, integrated on main as `00fd490426f612f3987d1d3580110691a30a2f5f`.
The review compared it with SDK baseline `28a1d8d`, including the retained
Session/Entry interface, frame batching and installation first-item allowance.
All 356 inputs in the [final SDK inventory](evidence/final-stream-sdk.sha256)
matched the frozen files. Its SHA256 is
`19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`;
paths are relative to `ver1/`.

This is the selected source-scan fallback. The SDK has no sorted builder,
payload-reservation variant or alternate target insertion policy. Earlier source
reviews did not override the failed IC gates for those rejected candidates.

Replay and cursor ordering were checked in
[tasks.rs](../../../../ver1/crates/cdk-rsx-store/src/module/upgrade/tasks.rs).
A fresh session resumes strictly after the saved cursor, or after the active
nested entry's cursor. The active entry is read separately by its durable key
and inserted only after its children finish. An entry discovered before a failed
budget admission remains transient: neither its value nor its cursor is
committed, and reopening encounters it again. Completed ordinary target writes,
the final session flush and the single frame save share the same Store write
scope. Completion validates cardinality before freeing the frame. A callback or
storage error traps through the existing operation/write boundary; IC rollback
restores the entire turn. Native hosts still need their test-host snapshot when
recovering. No journal or local transaction layer was introduced.

Aliasing and nested conversions retain the existing engine protocol. Reused
source identities share the recorded target, placement and declaration checks.
An active parent's cursor, child-operation records, saved converted bytes and
child index remain in the existing frame. Replayed values and declarations are
checked before completion. A completed child is not revisited after a successful
bounded return; a failed turn rolls back its writes and frame changes together.
The retained replay suites exercise nested reopen, alias reuse, declaration
drift, mapper failure, abort and discarded-target rejection.

[FrozenScan](../../../../ver1/crates/cdk-rsx-collections/src/map/upgrade_scan.rs)
holds only decoded leaf keys and an opaque payload location. It uses the source
Map's admitted cursor and linked leaves while the source graph remains pinned
and frozen. It does not decode or prefetch a value before charging the item's
static bound. `SourceEntry` stores the exact slab, offset and canonical value
length; `read_value` decodes that range. Its `refs: 0` suppresses reading the source
ledger, not decoding reference-bearing values. The target's ordinary `put`
re-encodes the key/value and performs normal reference accounting. A resumed
active entry uses the existing keyed lookup instead of persisting a raw payload
address. These guarantees rely on the existing trusted-adapter and deterministic
frozen-converter contracts; they do not add a runtime schema or mutation scan.

The Map conversion's removed membership lookup is redundant for valid execution:
the frozen source has unique keys, the session advances once per key, and a
successful target write advances its frame within the same rollback boundary.
The adapter preserves keys and validates source/target cardinality at completion.
HashMap and RadixMap retain their existing target membership checks. Their new
sessions cache only transient source cursors and target handles. Store remains
independent of concrete collection implementations.

Ordinary Map operation bodies, geometry, allocation policy and saved layout are
unchanged from the baseline. Its `map.rs` diff only declares/imports the private
upgrade-scan module. Target conversion calls the established `put`; `finish` is a
no-op because there is no buffered target state. No ordinary get, insert, remove,
scan or clear path gains a field, branch, check or scheduling layer. Actual
instruction equality remains a measured qualification claim, not a deduction
from unchanged source bodies.

Installation groups at most 128 charged entries. Its private first-item flag
allows one statically bounded item to exceed the 64 KiB logical grouping budget,
then saturates the remaining bytes to zero. A resumed active parent is not
charged again, allowing its nested child to make progress on a later turn.
Public `WorkBudget::new` remains strict. Cursor/value maxima and frame extent
checks remain compiled contracts. This grouping allowance is not a heap,
instruction or installation-limit guarantee. Existing large-Stack tests cover
the 80,052-byte static charge and the strict staged-budget control.

The peer's [fallback replay receipt](evidence/final-stream-replay-tests.txt)
records 31 passing tests: dynamic upgrades 10, module-reference upgrades 6, new
collections 2 and typed upgrades 13. It was inspected and copied without running
another build. [Review hashes](evidence/final-stream-review-qualification.json)
pin that receipt and the reviewed source files. Parent integration owns the
final native, Wasm and IC qualification. This review changed no SDK source and
ran no builds.
