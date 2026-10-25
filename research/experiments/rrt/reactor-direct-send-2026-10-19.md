# Reactor direct send and workflow admission

This batch is based on main `456dbb4f`, including the current public Wire codec,
Store simplifications and final default traversal/allocation limits. It contains
four changes, without changing saved representation or network bytes:

- Workflow remote admission computes the exact persisted Request size:
  `173 + route.len() + args.len() + 8 * expires_at.is_some()`. This deletes a
  complete record serialization/allocation used only to count bytes. The 173
  fixed bytes are record/field framing, two fixed-width Principal codecs, u32,
  option tag and two unit enums; this is not native slot size or public Wire size.
- Starting a call edits its logical/physical counters and preference once,
  preserving the runtime start and physical-identity publication order.
- Outgoing selection walks one queue reader until its exact item/byte prefix
  ends; it does not allocate/decode the unselected page tail.
- Scoped send views encode saved routes, identities and bodies directly. Normal
  inline/contiguous payloads avoid the old String/Vec materialization and copies.
  Segmented payloads require one contiguous scratch buffer for Serde's byte
  interface. `Exchange` retains three original offered lane caps, epoch and
  permit; its encoded packet moves into the Call. No owned decoded Batch remains
  across await, and new traffic cannot extend an original acknowledgement cap.

`Bound::with_bytes` and `ByteSlot::with_bytes` are short immutable loans. Store
mutation, user callbacks and await do not intervene in send encoding. The
callback result cannot retain the byte slice. The ordinary bounded Wire encoder
still enforces the same request contract and limits.

Native qualification (pinned compiler, checksum freshness, locked/offline):

- RRT workspace, all targets: 207 tests across 51 targets, zero failed/ignored.
- Store byte-slot policy: five tests, including inline/external/segmented values
  after reopen. Three ByteSlot compile-fail doctests, including loan escape.
- The existing six-payload-case Wire test now compares the actual native queue
  send packet to the independent owned DTO encoder byte-for-byte, including a
  1.1 MB segmented body, lost acknowledgement, exact retry and final retirement.
- Thirty-six Request combinations compare projected size to the actual complete
  persisted codec, including maximum route/argument sizes and all enum cases.
- Existing partial ACK, invalid ACK cap, oversized owed delivery, reader gate,
  timeout, late reply, migration, recovery and rollback tests remain in the
  passing workspace suite.

Logs and resolved metadata are outside the sparse checkout at
`rrt/tmp/perf-round9/rrt-next-four/`. This is native behavior qualification, not
an instruction or throughput result. Matched actual Heavy16 qualification will
combine this send batch with the independently reviewed borrowed receive change.
