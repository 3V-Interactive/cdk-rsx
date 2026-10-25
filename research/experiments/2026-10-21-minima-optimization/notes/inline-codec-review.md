# Inline endpoint codec and actual query fence review

Read-only source review of `40f40c5665f0a4b25e1bd89207244c9c51585aa8`
and `ed4fed8e882a6b6bcba3983d07d989b1a49dcd0d` passes. This review did not
build artifacts, launch PocketIC, invoke a canister, or edit product sources.

The typed reply path performs one serialization traversal with the existing
bounded serializer. It checks byte growth before mutating the local output,
keeps the first 256 bytes in a local array, and copies that prefix once if a
fallible heap reservation is needed. The reservation target is at least the
needed length and at most the configured byte limit. Encode, traversal, depth,
allocation and serializer failures return before the consumer executes, so no
partial reply is sent. The consumed value drops before the synchronous reply
callback; the borrowed output cannot escape through the generic return type.
The old owned reply path already dropped the value before sending. No encoded
schema or bytes change.

The typed argument path checks its byte limit before copying. Small arguments
use an initialized local array; larger ones reserve fallibly, copy exactly into
spare capacity, and set the length only after the system copy succeeds.
`DeserializeOwned` prevents either temporary argument buffer from escaping into
the handler or across an await. The generated typed export preserves the
existing handler, limit validation and raw/manual/lifecycle behavior.

The added focused tests compare exact upstream bytes across both local-buffer
and spill boundaries, require a single serialization visit, verify drop order,
and assert that bounded and serializer failures never call the consumer. The
buffer-escape example is a compile-fail documentation test. Actual lifecycle,
large payload and asynchronous runtime qualification remain separate gates
owned by the parent; this note does not claim to have executed those gates.

The query fence fixture enters through an actual generated query endpoint and
attempts an ordinary retained write frame. Its lifecycle runner requires the
specific `query cannot enter retained write frame` failure, then checks all
counters exactly. It repeats both checks after KEEP. Merely discarding query
writes cannot satisfy that error assertion, and a different failure cannot be
counted as the expected fence rejection. The existing update-trap rollback and
native callback assertions remain exercised by the same runner.
