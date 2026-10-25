# Root-bound mutation/allocation gates

This is a qualification fixture, not a new application or public storage API.
An opaque Workload module owns a Map and a Deque; both are attached to one actor
root. Services use generated memory field access and normal scoped collection
methods. The root contains attachments and startup binding only.

The **same fixture source** builds against frozen baseline SDK/Store and final
SDK/Store, for retained and stable placement. Queue currently aliases Deque;
FIFO `push_back`/`pop_front` behavior is measured once, with that shared engine
name. The fixture does not claim to cover deque push-front/pop-back operations.

## Workload and boundary discovery

Each of four binaries starts with 100,000 sequential Map keys and a 256-item
sequence, both attached simultaneously. Values are `key * 17 + 3` with wrapping
u64 arithmetic. Construction is outside measurement. All Map rows and sequence
contents are verified after prefill.

A bounded 128-operation discovery walk finds the first prefixes where committed
live allocated bytes grow, shrink, or remain unchanged, plus high-water growth
where observed. Map discovery inserts ascending absent keys. Sequence discovery
examines push-back and pop-front separately. The measured case set is the **union
of discovered logical prefixes across all four binaries**. Every binary executes
every case, even where its own storage boundary occurs at a different prefix.
Actual Map cardinality is 100,000 plus the recorded prefix, rather than claiming
every boundary case starts at exactly 100,000. No private node/chunk-size constants
or block addresses are used.

Two fixed sequence cases cover a 32-item pop-and-push rotation at constant length
and a single push after draining all 256 initial entries. Setup may group a prefix
into one root scope; therefore each measured sample records its own actual live
allocation and capacity deltas rather than assuming its discovery classification.

The `live-*` category discriminates `allocated_block_bytes`; block counts are
recorded separately and may change even when the byte total does not.

**Unchanged live allocation is not proof of no allocator work.** An operation can
allocate and free equal amounts, and future pools may allocate slots without
changing committed block totals. A growth category is not proof of a B-tree leaf
split. The report distinguishes observed public storage changes from private
structural causes. Single insertion paths that do not occur within this bounded
horizon remain unqualified.

## Timing and verification

Each case takes a prepared snapshot and restores it before all three timed calls.
Body counters include normal root scope acquisition and finalization; inner
counters include the scoped service operation and returned-value construction.
Candid decode/encode, setup, statistics and verification lie outside these
intervals. These are source-level performance-counter intervals, not complete IC
execution totals or latency. Measurements run on pinned PocketIC 16.

Single Map insertion checks new key/value, cardinality and eight unchanged baseline
sentinels. It does not reread every existing key after each insertion. Sequence
cases check every remaining value and one out-of-bounds index against an independent
host model. Physical capacities are committed post-call status values, **not
transient peak memory**. Both arenas remain attached in every operation.

## Reproduce

Run from this repository, serially with other heavy builds:

```sh
bash research/artifacts/2026-10-16-store-sessions-pools/mutation-gates/build.sh baseline /absolute/path/to/frozen/source
bash research/artifacts/2026-10-16-store-sessions-pools/mutation-gates/build.sh final /srv/shared/code/icrustmem
bash research/artifacts/2026-10-16-store-sessions-pools/mutation-gates/run.sh /absolute/path/to/pocket-ic-server
```

Prepared builds, runner, source manifests, compiler setup, transformer, Candid,
Wasm inspection and hashes are archived locally. The build pins and checks source
inputs before/after compilation; the runner checks input hashes, installed module
hashes, exact server hash, and final inputs again. Existing build/result paths are
not overwritten. Final result interpretation belongs in the parent dated report.
