# Radix value traversal without discarded result keys

This focused candidate is against `c2ae4faafac5f7b7628dd02a4d23709540953718`
and the complete benchmark baseline `032600`. Its manifest pins the isolated
three-file patch and source/test hashes. Exact patch
`c5cb01e25e2837eec3bd2c1022efddd48c8ab0b2e5d6bde3fc912847c8d21bdf`
passed independent source review. Its manifest records the earlier freeze;
native/IC qualification and performance measurement are still pending.

Previously, `RadixValues::try_next` requested an entry, then discarded its key.
The terminal cursor step cloned the complete working key before returning the
entry's payload reference. A non-empty key therefore needed an owned result
buffer even when the caller requested only its value. An empty key clone does
not require that allocation.

The internal terminal step now returns only `ValueRef`. The working key stays
in the cursor and continues to control byte ordering, lower/upper bounds,
prefix traversal and pruning. Entry and key streams clone it when their result
requires an owned key. Value streams decode the selected terminal payload
directly, through the existing value reader.

The scoped adapter chooses the same two access paths as before. Immutable
streams use their sealed lifetime admission; mutable streams check the Store
identity, current typed resource and revision before advancing. End-of-stream
and errors still fuse the wrapper. Each step releases its Store borrow before
the caller receives the value, allowing callbacks to operate on other modules.
No public API, persistent format, allocation, reference ledger or bound policy
changes. No storage reference escapes from a read callback.

Two additional scoped tests check ordered values for empty and binary keys,
300-byte common prefixes, all-`0xff` prefix bounds, inclusive/exclusive ranges,
mixed entry/key-to-value continuation, excluded unreadable values, unrelated
mutations, alias invalidation and exhaustion followed by mutation. They run
in both placements and include reopen. Existing tests exercise decoder failure
fusion in query and update scopes, payload widths, reference-bearing values and
conversion. Source inspection establishes the removed clone; the tests verify
observable traversal behavior rather than counting allocator calls.

Expected cost reduction is the discarded result-key allocation/copy/drop for
value streams. Persistent requests and selected payload decoding are unchanged.
The magnitude is unmeasured. Transient Wasm heap placement and access history
can change even if committed memory counters do not, so compare whole-body
and inner instructions across sizes and both placements. The planned screen
uses the unchanged complete six-cohort, 306-case Radix catalog against `032600`.

The independent inline-value candidate changes how `Node.value` and `value()`
represent/decode a terminal. This patch continues to consume their existing
`Option<ValueRef>` interface; it does not infer presence from nonzero payload
bytes. It can therefore compose with zero-width or all-zero inline values,
subject to a reviewed combined source and tests if both candidates are chosen.

Cursor frames still own decoded prefix and child vectors. Loading a node and
constructing those vectors remains a separate possible cost. Changing that
representation would affect every traversal and require a broader experiment;
this candidate only removes materialization of a result the caller discards.
