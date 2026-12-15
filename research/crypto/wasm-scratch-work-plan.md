# Reducing heap delta from temporary Wasm buffers

13 December 2026 · Research proposal for the RSX platform, runtime and crypto teams

**Give canisters a bounded, opt-in workspace that returns to zero before a
replicated execution commits.** Start with buffers that verifiers and decoders
can borrow. Measure how much delta remains before extending cleanup to the
general allocator or the stack.

## Why this matters

A verifier can read a large request, build tables, check a proof, return a few
bytes and release every allocation. The replica can still charge megabytes of
heap delta. Rust has finished using the buffers, but their contents have changed.
The next update can change those same pages again. A workload can exhaust its
heap-delta budget and lose throughput while it still has CPU time available.

This affects algorithm selection. In the [second PQ comparison](benchmarks/2026-12-13-pq-round2.md),
verifying a proof for 100 leanSPHINCS claims saved 169 million instructions
on wasm64, yet wrote to 53 heap regions versus 22 for direct verification.
**How many bytes did the verifier actually need to keep?** Today's region
counts cannot answer that question. A good workspace could let us use a
larger, faster algorithm while keeping the committed change small.

### What a first experiment suggests

An independent wasm32 test canister ran the same work with cleanup off and on.
Each update processed 100 encrypted batches from 13 signers. Both modes
recorded the same evidence for each input. Cleanup zeroed dead stack space and selected free
heap pages. The table gives medians of three updates per setting. The page
counts include both heap and stable memory.

| Verification path | 4 KiB pages off | 4 KiB pages on | Saved per update | Extra whole-update instructions |
| --- | ---: | ---: | ---: | ---: |
| Hinted Schnorr | 75 | 22 | 212 KiB | 771,215 |
| ML-DSA-44 | 379 | 77 | 1,208 KiB | 1,229,469 |
| leanSPHINCS | 904 | 158 | 2,984 KiB | 1,836,745 |
| leanVM with prepared guest | 576 | 127 | 1,796 KiB | 1,436,779 |

For ML-DSA, cleanup cost about 1.2% more instructions. With recording disabled
and cleanup enabled, only nine pages remained. Recording 274,604 bytes added
68 pages. That is close to the size of the data we chose to retain.

These are motivating results from a local Nano PocketIC run on SDK
`7d4e95842`. They combine stack and heap cleanup and predate the second PQ
round. The harness lives outside this repository. Reproduce the effect here
before attributing savings to any one SDK change.

| External experiment artifact | SHA-256 |
| --- | --- |
| Test Wasm | `ef9cb21ad7878ee4deb70ba03b91559fd234c8817688c81c5702e50c2a3c0b1e` |
| PocketIC binary | `4c6cb403a69d573e4ea34e4acf55c0c56dce624a879eb026881bc0e101fd228a` |

## What the replica counts

The Linux replica examined at IC source revision `49a94778d9` tracks a heap
write at 64 KiB granularity. At execution end it compares each of the sixteen
4 KiB pages with its starting bytes. A single differing byte costs the full
4 KiB. Restoring every byte on that page costs zero **committed delta**.
See `rs/memory_tracker/src/deterministic.rs` (`validate_dirty_page`) and
`rs/embedders/src/wasmtime_embedder.rs` in that source tree.

* **Zero is useful only where the original bytes were zero.** A changed
  allocator header or a live neighbor can keep the page dirty. Zeroing an
  untouched, previously nonzero buffer can itself create delta.
* **The deadline is the end of this execution.** A later callback or timer
  cannot refund an earlier update. Deterministic time slices of one execution
  share the same deadline. A callback has its own starting state.
* **Stable writes count separately.** The replica marks written stable pages
  even if their bytes are restored. Keep scratch in the Wasm heap.
* **Page access and cleanup still cost instructions.** In the Nano configuration
  examined, first access and first write together cost 160,000 instructions per
  cold 64 KiB region. Keeping a large arena also consumes memory capacity.
  Avoid touching unused capacity just to clean it.

## What to build first

At SDK revision `c065dfbfa`, the [RSX allocator](../../cdk-rsx/crates/cdk-rsx-platform/src/transient.rs)
can reuse released bytes unchanged. The [shared pool](../../cdk-rsx/crates/cdk-rsx-platform/src/memory/page_pool.rs)
serves both runtime and retained allocations. Ordinary objects can survive
calls and suspension. Allocation priority controls placement and gives no
permission to erase memory. See [runtime memory](../../docs/runtime-memory.md).

1. **Platform owns the bytes.** Offer a lazily acquired, page-aligned workspace
   with an explicit byte cap. Establish a known zero baseline on first use,
   including recycled pages. Measure that first-use cost separately. Keep
   allocator metadata and persistent objects outside the payload pages. Make
   capacity failure explicit before handing out a partial buffer.
2. **Callers borrow a bounded range.** Start with a synchronous closure over
   initialized mutable bytes. Typed workspaces need checked size, alignment,
   initialization and destruction. Reject escaping borrows at compile time.
   Keep cleanup under SDK control even if the caller forgets a guard. Reject
   nested use or grant a disjoint range. Document which behavior the API provides.
3. **Clear once after the last use.** Reuse the same space across records in a
   batch. Track the highest byte handed out for dense work or the union of
   borrowed ranges for sparse work. A mutable slice permits writes anywhere
   in its extent. Bound cleanup work at admission and restore all those bytes
   before returning from the scope, including ordinary error returns. Never
   claim a clean baseline after skipping cleanup. A trap uses IC rollback.
4. **Keep the default cheap.** No reservation, scans or cleanup for callers
   that opt out. Keep the existing crypto crates usable without IC imports.
   Adapt [ML-DSA](../../cdk-rsx/crates/crypto/mldsa/src/verify.rs) and
   [leanSPHINCS](../../cdk-rsx/crates/crypto/lean-sphincs/src/verify.rs)
   through their caller-owned workspaces. Keep the prepared leanVM program,
   retained keys, replies and pending call state outside the workspace.

For example, the [ML-DSA measurements](experiments/2026-12-13-pq-ic2/README.md)
put the active prepared key at 20,544 bytes and verification scratch at 8,192
bytes. Both fit in one 64 KiB region. For keys prepared within an update,
try this layout first. The names below are pseudocode.

```text
allocate ordered verdicts in the reply buffer
borrow one checked workspace for a prepared key and verification scratch
    for each group of records with the same public key
        prepare that key in place, replacing the previous one
        verify each record using the same scratch
        write its verdict at the original index in the reply buffer
end the scope and clear the borrowed storage once
encode the reply from the surviving verdicts
```

Construct both objects directly in the workspace. A large stack temporary
copied into the workspace can leave two dirty copies. Check the optimized
Wasm and measure the stack footprint before claiming a saving.

### Follow the remaining dirty pages

Profile request decoding, verification, output encoding and runtime teardown
separately. If Wire buffers dominate, let the codec borrow workspace for the
duration of a synchronous decode. Copy anything that must survive that scope.
If general allocation dominates, prototype a runtime pass over wholly released
page runs. Recheck ownership after reuse and before clearing. Run it only
after the [entry path](../../docs/initpath.md) has finished consuming those
bytes, including reply encoding and outbound sends.

Treat stack cleanup as a separate experiment. It needs a compiler or runtime
boundary that identifies dead frames and preserves live ones. Do not infer
ownership from a local variable's address, read uninitialized vector capacity
or sample a few words to decide that an entire page is clean. This optimization
provides no secret-erasure guarantee. Preserve existing cryptographic wipes.

## First test on PocketIC

Reserve a dedicated 1 MiB aligned heap range, initialize it to zero and commit
setup separately. Keep bookkeeping outside the range. On each call write a
changing nonzero pattern, compute a checked digest over the written bytes,
then select a cleanup mode. Confirm the optimized Wasm still performs both
the writes and the cleanup. Verify the final range independently after commit.

| Operation on the original zero range | Expected changed 4 KiB pages in that range |
| --- | ---: |
| Fill the range and leave it | 256 |
| Fill it and restore every byte in the same execution | 0 |
| Restore all but one byte | 1 |
| Leave one changed byte in each 64 KiB region | 16 |
| Leave one changed byte on each side of a 4 KiB boundary | 2 |

Start each case from the same committed image. Check range-level results
against a matched empty call and report the full update too. Seed a nonzero
page in a separate control and show that zeroing it adds one changed page.
Repeat write-and-restore in stable memory and confirm the written page counts.
Split a write and its cleanup across two updates and verify both incur delta.

## Correctness tests

| Test | What must hold |
| --- | --- |
| Empty, exact cap, cap + 1, arithmetic overflow, awkward alignment | Bounded behavior, no partial grant or changes to adjacent canaries. |
| Large → small → empty → large, holes, unaligned tails, repeated use | Every new clean scope sees zero. Sparse writes at arbitrary offsets cannot escape cleanup. |
| Nested calls, resizing, free and reallocate to a different owner | Disjoint live memory survives. Exercise runtime and Nyxus reuse in both directions. |
| Compile-fail examples and suspended calls | A workspace borrow cannot escape. An ordinary future, its reply and exact retry bytes survive unrelated updates. |
| Success, business error, early return, trap, callback and timer | Each committed path restores its own workspace. Traps roll back. Subsequent calls still work. |
| Populated KEEP and rejected upgrade | Retained data survives. Rebuild transient state with a valid baseline. Reuse the [allocator lifecycle fixture](../../benches/allocator-affinity/README.md). |
| Direct and aggregate verification | Match all verdicts, order, prepared-key counts and proof claims, including malformed inputs and early and late failures. |

## Benchmarks and decision

**Separate the cost of reuse from the cost of clearing.** Compare the existing
implementation, the same reusable workspace without cleanup as a lab control,
and reuse with cleanup. Compare `memory.fill` with SIMD128 stores on identical
ranges. Measure stack cleanup alone and combined if it reaches that stage.

* **Memory.** Sweep 0, 4 KiB, 64 KiB, 256 KiB, 1 MiB and 8 MiB. Compare dense
  fills, sparse islands, a short prefix in a large reservation and repeated
  reuse within one update. Measure the first allocation and warm calls.
* **Crypto.** Reuse the [direct runner](../../benches/crypto/pq/README.md) and
  [proof runner](../../benches/crypto/lean-vm/README.md) on wasm64 and wasm32.
  Start with 1, 32, 100 and 256 records, then 500 where the full request fits.
  Include repeated and distinct keys, odd tails and invalid records. Measure
  guest preparation independently. Compare verification alone and verification
  plus an identical fixed history write. Keep the real request and reply path.
* **Runtime.** For a change to the shared allocator or executor, run matched
  [Heavy16](../../benches/rrt/README.md) with the feature disabled and enabled.
  Check completed work, latency, instructions, memory growth and recovery.
  Include a long sequence of small calls after a peak allocation.

Use fresh, equivalent installations per mode. Change inputs between updates
so a repeated identical payload cannot hide dirty pages. Replay the same
ordered corpus in every mode. Pin SDK and replica revisions, compiler flags,
binary and corpus hashes. Report cold calls separately and show warm sample
counts, medians and tails. Pair diagnostic runs with unprofiled controls.

**Measure committed bytes directly.** The current [direct](../../benches/crypto/pq/run.mjs)
and [proof](../../benches/crypto/lean-vm/run.mjs) runners count 64 KiB regions.
Keep those counters for locality. Extend [execution accounting](../../benches/crypto/profile.mjs)
to sum `heap_delta_bytes` over the matching round slices exactly once per
isolated update. Require complete coverage and one completed message. Cross-check
against `4096 × (heap_tracker_dirty_os_pages + stable_tracker_dirty_os_pages)`
on the committed execution when the profiler exposes both counters. Report
missing data as unavailable. Keep discarded attempts and their costs separate.

For each mode publish whole-update instructions, page charges, cleanup
instructions, bytes borrowed and cleared, peak capacity, heap and stable
delta, latency and completed work. Page charges are already in the whole
count. Report **extra instructions per KiB of committed delta saved** where
savings are positive. Include cases where cleanup loses.

Recommend enabling cleanup for a workload only after the controlled page
tests pass, results and retained state match, and a sustained run shows a
useful reduction in committed bytes within its instruction, memory and
latency budgets. If the remaining bytes are mostly durable records, stop
there. More aggressive heap clearing cannot remove that cost.
