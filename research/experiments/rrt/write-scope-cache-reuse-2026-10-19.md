# Reusing admission work without changing ownership scopes

This is a source-guided next experiment, not an implemented optimization or a
measured saving. It is separate from moving finalization to the IC message
boundary and from the current native Cell and indirect-map experiments.

At selected runtime `e44b8efd`, each `Store::write` creates new descriptor,
allocation, object and private-pool caches, plus a scratch buffer. It finalizes
the touched disposal set before returning. Descriptor and allocation caches
already have small fixed entry limits. Store itself keeps bounded metadata
location and control-byte caches between scopes.

The historical detailed heavy profile counted roughly 1.54 million reclamation
and finalization invocations for 594,000 graph visits. These are scope/probe
counts, not a count of freed objects. That profile predates phase four, and its
cost shares must not be projected onto the selected runtime.
[Profile and measurement limits](instruction-profile/results-2026-10-18.md).

The narrower question is whether checked metadata can survive the end of a
write scope while **ownership finalization still happens at exactly the current
boundary**. That would retain the existing detach/reattach and stale-handle
semantics. No async executor change, journal or deferred ownership publication
is needed merely to test cache reuse.

## Source evidence and obligations

`Write::descriptor_field` checks Store identity, resource incarnation, owner,
liveness and supported storage even on a cache hit. `save_descriptor` updates
the cached descriptor and invalidates its object projection. Allocation release
removes the exact cached block/object access and discards overlapping control
bytes. These are useful existing mechanisms, but they are not a complete proof
that every mutation path supports a longer cache lifetime.
[Implementation](../../ver1/crates/cdk-rsx-store/src/storage.rs).

A prototype would separate reusable bounded cache data from the fresh scope's
owner, pending disposals and placement state. Transfer cache ownership into a
Write and return it only after successful finalization; do not keep references
or borrows into a completed Write. Scratch capacity should also remain bounded.
Do not retain user values or make cached handles persistent owners.

Before doing that, audit every direct descriptor/allocation mutation, resource
reuse, root replacement, pool-control release and raw lifecycle operation.
Test alternating owners, retired and reused identities, changed roots, cold
reopen, rollback, query discard and KEEP. Confirm the backing-memory authority
contract: independent mutation through another Store or backing alias must not
silently leave admitted metadata stale. Clearing caches at a known authority
boundary is preferable to adding an expensive global epoch write to every
ordinary operation.

Immutable Read caches currently rely on the Store remaining borrowed and cannot
simply be extended in the same way. Keep that distinction explicit. The IC rolls
back transient cache bytes together with the rest of Wasm memory on a trap;
native rollback hosts and reconstruction still need their own existing reset
boundary. A normal successful scope must continue to retire its unowned
candidates before returning.

Start with repeated scopes over a small fixed working set and a contrasting
high-churn working set. Count actual cache misses and allocator work, then use
the matched short IC workload. This could remove repeated decoding/allocation,
but a larger transient cache can also touch more metered memory. Do not add a
long-lived cache based solely on fewer backing reads or native host timings.
