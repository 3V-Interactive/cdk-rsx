# Direct collection-store experiment

16 October 2026. This is a research adapter, not a second production Store or a
proposed drop-in implementation. No production source was changed.

The experiment keeps the **current production Map<u64, u64> and Deque<u64>
algorithms, codecs, node layouts and transient allocator** and substitutes their
StoreRead/StoreWrite implementation. One Wasm contains both the current Store
and the experimental Dense adapter. Separate fresh canisters select one engine
at installation. Both engines remain open across messages; the result therefore
does not include a production host reopen penalty.

## What changes

Dense retains resource control records in ordinary Rust runtime memory and uses
one dense allocation-authority table plus payload pools. Every block access still
checks the Store/resource identity, resource liveness, allocation generation,
owner and requested bounds. Allocation slots and payloads are reused. Freed
allocation generations are invalidated, and accessible payload bytes are cleared
on reuse. The table occupies its own 2 MiB reserved region and cannot be mistaken
for a payload header embedded in application bytes.

Two builds compare authority representations:

- `authority40`: five u64 fields: relative payload address, requested length,
  capacity, owner and generation.
- `authority16`: u32 relative address, u16 requested length, u16 owner and u64
  generation. Capacity is derived from the requested length's size class. Explicit
  representability checks bound this experiment to allocations at most 65,535
  bytes, allocation-owning resource slots at most 65,535, and a payload address range below 4 GiB. Empty resources above that slot are not rejected at creation, but cannot allocate payloads. The common IC
  Wasm profile remains wasm64; the compact internal address is a bounded pool
  format, not a wasm32 runtime.

Block IDs and collection resource handles are deliberately unchanged. Allocation
uses reusable power-of-two payload bins. Group identities are checked, but group
roles/locality reservations are ignored. Mutable resource metadata, free lists
and allocation counters are runtime fields; their direct representation and
lifetime contribute to this combined change.

This is **not** an isolated measurement of table density, removal of a particular
check, or generated typed-node access. Dense still accesses every private node
through the old checked byte-block interface.

## Protocol and interpretation

`run.sh` builds with the repository's pinned compiler/profile and runs the exact
PocketIC 16 executable used for the main benchmark suite. The runner checks its
SHA-256 and the installed Wasm module hash. There are three trials, fresh
canisters for each engine/population/trial, 10,000 and 100,000 records, and 512
inserts per construction message. Map insertion permutes keys by
`(ordinal * 7919) % population`; Deque appends increasing values.

After construction, each probe is its own update message with two timed passes.
Counters use `performance_counter(0)`, include access-scope work, and exclude
transport, reply encoding and separate verification. Probes use 1 or 32 operations
on deterministic keys `(ordinal * 313 + 17) % population`. First means the first
measured pass in that message: endpoint setup may already touch runtime/stack
pages. It does not mean a cold physical disk or entirely untouched process.

For reads, the second pass repeats the same addresses and is a useful warm
comparison. Mutation second passes are **not uniformly the same workload**:
Deque append reaches new slots, and delete/reinsert may change tree shape.
Map replacement writes the same value it read before; native retained stores are
still real writes, as in the current Store control.

Separate queries verify every initial Map/Deque value and both lengths after
construction; after probes they verify affected keys and tails. A final query
checks the complete appended suffix, including both timed append passes. Native
tests additionally delete and reconstruct both 10k collections, verify contents,
check thousands of allocation reuses and bound post-reuse high-water growth.
Negative tests cover stale and wrong-owner blocks, bounds and reuse zeroing.

The native `regions` binary records backing requests and distinct requested
64 KiB regions for the same population/probes. Its region unions are not actual
IC faults, and do not include runtime metadata/transient-allocation pages. Both
baseline and Dense use the same instrumented VecMemory. Real IC paired counters
remain the performance evidence.

## Missing semantics and limits

This adapter has no executable-replacement/reopen protocol. Its ordinary Rust
Vec/control layouts are not persisted ABI contracts. It omits marked roots,
module ownership, retaining-reference graphs, retirement, module moves, schema
checks at upgrade, stable memory, actor lifecycle and async safety boundaries.
Methods for graph/reference-bearing values reject calls instead of silently
pretending to implement them. Only scalar collection values are measured.

Allocation/resource tables have fixed experimental capacity; no scalable table
extension is implemented. Group locality and coalescing across size classes are
not implemented. Checks for table/token exhaustion occur after some allocator
state changes; Map/Deque mutation wrappers trap such failures, but arbitrary raw
Dense calls are not qualified as a production StoreWrite implementation.

There are only two live resources. Results do not establish scaling across
thousands of modules, large or variable payloads, stable backing, reference-heavy
collections, upgrades or full application endpoint cost. The preserved native
and IC evidence establishes what removing the general byte-store machinery can
save on this bounded fixture. It does not establish complete semantic parity.

## Architectural lessons

1. Resource authority should belong to module/collection binding and scoped
   access. Private structural links should use a collection-owned pool with a
   compiled layout, rather than paying the general external-handle path at each
   node. Necessary generation/liveness checks remain at exported object handles.
2. Persistent control records need a generated explicit ABI. Direct typed hot
   fields can have this speed without persisting arbitrary Rust Vec layout.
   Upgrade contracts should validate that ABI at startup, and convert it through
   the root's declared version path.
3. Dense metadata alone cannot eliminate a Map's node/slab region footprint.
   Locality and private-link representation need independent physical-layout
   experiments. The current Map's inherited byte format still requires decode,
   owned mutation nodes and multiple primitive calls.
4. Remove allocator geometry from collection contracts. Current Map calls the
   global `allocation_capacity()` helper, which embeds the current Store's
   96-byte header and buddy geometry into requested payload sizes. Dense rounds
   those already-padded sizes into its own bins; it cannot realize the full
   memory benefit of removing headers. A typed pool/layout capability should
   own its requested object size and stride.
5. Preserve the app model: one root, opaque module memory handles, startup service
   wiring and scoped methods do not require a general database-style byte path
   for every structural access. The proposed typed/private path must restore
   graph/upgrades and cleanup-inclusive qualification before production use.

## Reproduction

From the repository root run `bash research/experiments/next/direct-store/run.sh`.
Build caches, temporary files, source and outputs stay within this directory or
the repository's pinned toolchain/cache. The script rebuilds both representations
and records each result under `artifacts/authority40/` and
`artifacts/authority16/`. See `artifacts/manifest.json` for source/artifact hashes
and `results.md` for measured tables. Experimental alternatives are retained only
as labeled evidence, not as supported legacy APIs.
