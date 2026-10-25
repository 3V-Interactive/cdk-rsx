# RRT SDK performance round one

This lane starts at `59e3bfa1` and changes only the shared SDK. The matched IC
profiling lane owns complete-message measurements and the actual RRT comparison;
the root lane owns the broad SDK benchmark comparison. Native results below
establish the mechanism and correctness, not IC instruction or throughput parity.

## Compiled unchanged-reference proof

`Cell::set` previously collected all old and new native owning references into a
temporary `Vec`, sorted the identities, and cancelled equal multiplicities even
when only a scalar head field had changed. Native Map/HashMap/Vec/Deque replacement
had the same work. The candidate introduces `Retained::same_references` and
`ReferenceChanges::replace`. Derived records compare only owning fields; derived
native enums compare only matching active payloads; options and dynamic slots
interpret only initialized active fields. Typed handles compare complete
`ResourceId`s. Scalars and reference-free fields compile out.

A true result proves equal identities and multiplicities. False always keeps the
existing collect/coalesce/retain-before-release path, including for trusted
custom implementations that do not supply a stronger proof. The proof does not
compare raw padding or materialized payloads. It changes no persisted ABI,
contract, ownership policy, resource admission, allocation, mutation revision,
root boundary, or rollback mechanism. Exact unchanged edges already cancelled
before admission in the previous implementation.

The focused native command passed 37 tests across `native_references`,
`native_values`, `retained_map`, `retained_sequences` and
`retained_composition`. This includes last-alias disposal, changed handle
replacement, physical collection moves/growth, reopen, explicit root upgrades,
and simulated whole-execution rollback. New proof tests check nested active
variants, optional/duplicate edges, identity changes for equal external bytes,
and scalar edits. A thread-local allocation observer confirms 100 unchanged
owning-head replacements allocate no temporary reference buffer. The same test
confirms the general visitor still reports both alias occurrences. The complete
Store/Collections native suite then passed 855 tests across 120 result groups,
with no failures or ignored tests, including doctests. A follow-up test confirms
that a trusted custom Retained implementation without an equality proof still
collects its references and cancels unchanged edges through the normal path.

## Direct control-copy refresh

Every direct native payload mutation refreshes overlapping admitted control
copies after releasing its arena borrow. The previous refresh allocated a Vec
of overlapping ranges and a fresh zeroed byte Vec per range, read into it, then
copied it into the cached Rc bytes. The follow-up visits the same disjoint cache
entries directly and reads into `Rc::make_mut`. Unique copies retain their
allocation; held immutable snapshots trigger ordinary copy-on-write and retain
their original bytes. No authority or validation moves into the cache, and the
same complete cached ranges are reread from the backend. There is no additional
cache, persisted state, journal, or no-op write elision.

The selected native suite passed 182 tests. A new control-cache regression
refreshes a write crossing partial, adjacent, and separated cached ranges,
checks a held snapshot, and checks allocation identity of an unshared copy.
The differential cache/backing test now alternates managed patch and direct
refresh across overlaps, gaps and bounded eviction. Existing Store tests cover
all direct payload mutation paths, root replacement, former-root reuse,
retirement, stale identities, descriptor/cache coherence and reopen. The full
suite is being rerun for the combined candidate. IC and broad SDK benchmark
qualification remain pending.

## Source comparison and remaining candidates

The fork's executor `machinery.rs` was compared with locally installed upstream
`ic-cdk-executor-2.0.0`. Its scheduling and task machinery are identical; the
functional difference is the query memory-capability fence, with the system API
name changed for the wasm64 fork. An executor rewrite is therefore not justified
as removal of a fork scheduling regression. The existing async behavior review
still applies to polling/budget/message boundaries.

The local Motoko RTS uses `gc/incremental/barriers.rs::write_with_barrier` and a
partitioned native heap (`gc/incremental/partitioned_heap.rs`). Its native field
write path does not use Store's application-owned resource descriptors and
counted-edge reconciliation. This source difference motivates removing redundant
edge work in the SDK while preserving its explicit module ownership contract;
it does not establish the size of the measured gap.

Store already survives between scoped SDK acquisitions and caches bounded
control bytes; actor entry checks the root catalog revision rather than decoding
the complete root. Fresh per-command admission caches, module-envelope decoding,
native head publication, direct-write control-copy refresh, allocation and
bounded reclaim remain attribution candidates. Static contract hashing runs
during compilation and is not a runtime explanation. Ordinary SDK Candid encoding
still uses upstream `candid::encode_args`; no type-schema cache is added here.

Qualification pending: matched actual IC instructions for the candidate and the
broad SDK comparison. No overall benchmark or Motoko parity claim follows from
the native allocation probe.
