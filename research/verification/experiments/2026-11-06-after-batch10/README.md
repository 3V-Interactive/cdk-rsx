# Runtime-correctness review after batch 10

Source review on 6 November 2026 at factory
`d7d99650f89bb4932966c488e7b8975fbd3b6066`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Four independent reviews
covered allocation/physical memory, engines, Store/upgrades and collections/
Ashroot. No new runtime defect was confirmed. This is a work proposal, not a
new formal qualification or an end-to-end correctness claim.

The highest-value work connects checked components to actual ownership,
byte movement and destruction. More isolated arithmetic or longer bounded
histories alone will not close those connections. Existing scopes remain in the
[foundation map](../../../../verification/docs/foundation.md) and
[batch-10 report](../../qualifications/batch10.md); the
[memory-integrity map](../../../../verification/docs/memory-integrity.md) owns acceptance policy.

## Four independent starting assignments

| Lane | Actual source and next contract | Acceptance and remaining boundary |
| --- | --- | --- |
| A. Allocator final page return | [transient.rs], `release_span`: replace the slab proof's local return seam with the actual count decrement, optional unlink and provider return | Consume the exact exclusive page owner once, at the correct base/count, preserving neighboring owners. Establish that the returned span is the sole remaining live allocation resource; `live_spans == 1` alone is insufficient. Start with a supplied valid page/header and singleton or absent bin membership. Pointer/page correspondence needs an early translation check; general provider construction remains open. |
| B. Hylix decoded-cache coherence | [arena.rs], `slab/flush_slab/save_slab`, `cached_header/invalidate_header/save_header` | Actual 16-entry caches preserve a dirty descriptor across collisions, publish a displaced dirty descriptor before replacement, invalidate the exact retired allocation and preserve a colliding live token. Check small Slab codec round trips. Backing I/O effects and physical authority remain explicit lower contracts. |
| C. Store child ownership | [children.rs] `ChildSlot` and [scope.rs] `create/attach/detach/make_root` | Actual fields, directory parent/state and pending retirement agree through create, replacement and movement. One root, exact pending membership, rejected wrong-owner/cycle/cross-scope operations and preserved sibling values. Use a borrowed actual Context and retained-directory embedding; do not expand native Core's destructor BTreeMap or claim full-frame teardown. |
| D. Production packed-node movement | [map.rs], `open_entry/truncate_encoded/close_entry/copy_entry/copy_child/merge_encoded/split_overflow` | One real production codec geometry, symbolic valid leaf/branch positions, exact key/value/child movement and unchanged exterior bytes. Include a split/rejoin owner, not just offset assertions. This replaces part of the five-row model's authored node representation; lower codec/storage and overlapping-copy contracts stay explicit until connected. |

These lanes can proceed independently with stated lower contracts. In
particular D cannot claim physical byte preservation from a supplied
`copy_bytes` callback alone; lane E supplies the next checked implementation
connection. No runtime layout or bookkeeping change is needed for these proofs.

## Following assignments

| Lane | Next proof and reason | Dependencies and limits |
| --- | --- | --- |
| E. Overlapping engine copies | [working_set.rs] `copy_chunks/WorkingSet::copy`, then [arena.rs] `copy_bytes/resize`: exact memmove relation and exterior frame, including zero length, both overlap directions and the 4,080-byte chunk boundary | Prove full range admission before mutation and each chunk read before write. Use a checked byte-transfer primitive, then connect the provider implementation. Resize preserves its promised prefix and retires the old allocation only after success; new tail bytes remain unspecified. Supports D and migrations. |
| F. Minima page partition | [minima storage.rs], `Root::release/retire_owner`, `Block::into_page`, `claim_pages`, directory/linear publication and truncation/drop | Connect actual owning wrappers to generation and clearing components. Start with two collection owners plus one linear image: live pages have one destination, free pages have none, transfer disarms Blocks exactly once, stale generations reject and reuse frames neighbors. This is a bounded first composition, not arbitrary-history ownership. Consume one shared physical stable authority and explicit Nyxus metadata ownership. |
| G. Store decoded-record lifecycle | [store hylix.rs], `FrameRecords::get/take/finish`, `Buffered::flush`, `Record::into_value/Drop` | Check removal before record reuse, no stale writeback, guard-pinned boxed addresses, movement rather than retirement of retained nested handles, and exact final retirement. Batch 10 has finite full-SDK evidence here, but its formal byte-flush result does not prove these methods. Start with one concrete record type and neighbor; retain codec/storage/Store-loan premises. Full Context destruction is a separate pilot below. |
| H. Child conversion and recursive retirement | [scope.rs] `convert/finish/release/retiring` plus actual `ChildSlot::drop` | After C, compose a two-level tree and actual pending loop. Then convert nonunit child groups: adopt one child, convert one and omit one intentionally. Retained identities survive, old bindings become stale, the correct new destructor is registered, and removed descendants retire once without holding directory/pending borrows across user destruction. Split retirement and conversion into successive checkpoints. Records finalization remains outside a prefix-only result. |
| I. Migration-builder geometry | [map_build.rs] `bounds/height/child_sizes`, then counted `build` | Check actual arithmetic for reachable even fanouts 4–32 and u64 counts: termination, no overflow, exact child/separator partition and occupancy. Connect differing source/target codec capacities after D/E; the five-row height-one result does not establish this. Arbitrary converters still need an explicit value/key/child relation. |
| J. Ashroot scalar integrity | [database.rs] `mutate_locked` plus unique/foreign `prepare` in [index.rs] | After the memory/migration priorities, compose one concrete schema's primary write, projection, preflight and index maintenance. Cover both PREPARE_IN_WRITE paths and self-FK preflight. Success maintains primary/index equality, uniqueness and live FK targets; normal rejection preserves logical state, postmutation failure reaches the fatal boundary. Initially conditional on lawful backend operations and pure projections; qualify Nyxus/Hylix/Minima refinements separately. Full cascade closure follows later. |

Keep class-0 allocator induction as the next allocator task after A: connect
all 28 actual cells, two-byte free links, bump/live counts and issued non-Copy
capabilities through initialization and each operation. Prove one-step
invariant preservation rather than unrolling longer histories. General classes
and populated multi-slab lists remain later extensions.

Adjacent follow-ups are the actual Nyxus allocator wrapper's zero-size,
resize-failure and grow-zeroed tail laws, and Hylix's arbitrary-image dirty
writeback through a checked real resident lookup. The fixed resize pair and
sparse two-resident flush results do not establish those general contracts.

## Two feasibility pilots, with explicit stop conditions

1. **Actual VecMemory callbacks.** In platform [memory.rs], first qualify
   `bounds/check_range` and pointer origin against the same Vec owner, then
   `with_retained_bytes_mut/with_retained_pair`. The current sparse-payload
   proof deliberately uses safe Vec splits and does not establish this route.
   Stop at an unsupported pointer-origin/loan operation; do not replace the
   production callback with another supplied safe adapter and report closure.
2. **Natural complete Store frame teardown.** Start with actual Context, empty
   real FrameRecords and the retained-directory Store embedding. Advance from
   no-op to create/retire to scalar conversion, then typed guards/public
   `execute_write`. Acceptance needs natural Context cleanup, global
   quiescence and a subsequent usable frame with all safety checks enabled.
   `forget`, ManuallyDrop, a fake finalizer or a selected prefix cannot close
   this claim. Diagnose the prior deallocation/cap boundary before enlarging it.

Built-in Wasm/world authority, fresh provisioning, growth stability and
IC-wide stable-memory admission remain foundational gaps. A unit-type backing
does not construct a nonduplicable world resource. Keep System API and IC
rollback laws explicit; these pilots do not verify the compiler, VM or IC.

## Validation of this review

At the clean reviewed factory above, all 873 verification runner tests passed
in 361.841 seconds. These check verification/admission machinery; no new solver,
compiler or installed-IC qualification was run. Runtime implementation and the
confirmed runtime-fix count of two are unchanged.

## Execution and admission

Run four workers first, using separate worktrees and private mutable targets/
caches. Current Creusot component locks do not enforce one common cache lease;
do not run concurrent producers against a shared installation's mutable paths.
Keep one independent review slot free and sequence dependent checkpoints.

Every export needs canonical source correspondence, reachable valid inputs,
complete independent obligations and semantic negatives at the advertised
contract: wrong resource return, lost dirty descriptor, wrong parent, altered
moved value or duplicate retirement. Source-body rejection is additional evidence,
not a substitute for a semantic control. A finite seed remains finite unless
initialization and transition preservation establish the wider invariant.

One synchronous upgrade with DTS remains the policy. Ordinary returned Store
errors do not undo mutation; fatal failure must reach the installed IC abort
boundary. No journals, continuation protocol, dual live schema, runtime registry
or extra production scan is introduced for verification.

Commit only useful authored proof/runner source and concise notes. Generated
reports, copied sources, receipts, binaries and traces remain ignored and are
removed after independent review. This review requires no new proof skeletons,
runner framework or evidence archive.

[transient.rs]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/transient.rs
[arena.rs]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-engine-hylix/src/arena.rs
[children.rs]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-store/src/children.rs
[scope.rs]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-store/src/scope.rs
[map.rs]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-collections/src/hylix/map.rs
[working_set.rs]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-engine-hylix/src/working_set.rs
[minima storage.rs]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-engine-minima/src/storage.rs
[store hylix.rs]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-store/src/hylix.rs
[map_build.rs]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-collections/src/hylix/map_build.rs
[memory.rs]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/memory.rs
[database.rs]: https://github.com/Neutrinomic/cdk-rsx-harness/blob/12e033d5fc4dc3d972c3b60a8773326428905b2b/ashroot/src/database.rs
[index.rs]: https://github.com/Neutrinomic/cdk-rsx-harness/blob/12e033d5fc4dc3d972c3b60a8773326428905b2b/ashroot/src/index.rs
