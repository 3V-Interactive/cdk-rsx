# Append logs with durable positions

`collections::log::AppendLog<T>` stores bounded records at absolute `u64`
positions. `append(tx, value)` returns the assigned position. Positions never
wrap or restart, including after the log becomes empty. Copying the handle
shares the same log; applications need no memory slot or private page allocator.

The log uses the sequence engine's 32-entry chunks and lazy radix directory.
`get(read, position)` seeks directly to a chunk; `read_page(read, from, count)`
seeks once and scans linked chunks. A page returns `start`, `entries`, `next` and
the observed `end`. Append does not invalidate a saved absolute position.
Pruning can: a page starting before `first_position` returns `Bounds`.

`prune_before(tx, boundary, count)` removes at most `count` entries before the
exclusive boundary and returns `{ removed, first, done }`. Repeat with the same
boundary until `done`. A partially retained chunk keeps its surviving records;
empty chunks and index paths return to the shared allocator. Physical backing
memory need not shrink, but other collections can reuse the freed blocks.

Page/prune batches accept `1..=256` entries. Each value obeys the sequence codec
limit of 16 KiB. These are finite ceilings, not an IC instruction or reply-byte
budget: choose a smaller count for large values and reference-heavy records.
Large immutable payloads can live behind Blob handles, including a Blob shared
by several log entries. Removing an entry releases its pins; disposal remains
an explicit lifetime policy.

AppendLog implements `Codec` and `FixedCodec`, can live inside a module record,
and inherits its constructor's retained/stable placement. Store transactions
cover entry bytes, positions, retention edges and pruning together. Whole-log
retirement uses bounded kernel reclamation without decoding application values.

This supplies a reusable persistent append/prefix-prune abstraction. It is not
yet Rechain's complete canonical block store, hash chain, certificates, archive
protocol or byte-position API. Those remain consumers of the memory primitives.
