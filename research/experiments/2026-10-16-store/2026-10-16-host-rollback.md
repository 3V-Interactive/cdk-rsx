# Store writes and IC execution rollback

The prototype no longer implements an undo journal or a nested transaction
protocol. `Store::write` borrows a mutation capability, caches validated metadata
for that scope, and finalizes deferred disposal requests. Writes go directly to
their backing memory. The remaining scope-finalization work concerns object
lifetimes, not rollback or durability flushing.

A failed persistent mutation calls the backend's non-returning abort operation.
Both IC backends invoke `ic0.trap`. That terminates the entire current IC
execution: earlier successful Store write scopes in that execution are covered
by the host's rollback too. There is no catchable mutation error that application
code can ignore and then commit partially changed state. Compound installation
and conversion operations enforce the same final-error boundary.

Pure preflight reads and detached edit callbacks can reject before their own
persistent writes. Ordinary business rejection should be validated before the
write scope. A normal error reply from application code outside these scopes
does not request rollback. An `await` separates IC executions; this change adds
no cross-message atomicity and makes no change to the async executor.

Native panic recovery belongs to the test host. `tests/support` checkpoints the
complete backing images, catches a trapped storage error, restores both images,
and reopens Store. It does not restore ordinary returned errors. No production
Store code snapshots memory, catches panics, replays writes, or retains journal
limits, poison state, command markers, or savepoints. Native code must not catch
a storage panic and continue with an unrestored Store.

New native and PocketIC cases complete two scopes, then deliberately ignore a
failure in a third. Retained bounds failure, stable bounds failure and scope
failure all must prevent continuation and restore both byte images. Native fault
injection also covers failure during deferred disposal finalization after the
callback returned successfully. Existing qualification covers IC trap growth
rollback, failed upgrades, graph ownership and committed stale-handle protection.
Counters created by an aborted execution are restored with other bytes; there is
no promise to preserve handles that escaped only into native test variables.

The first performance rerun preserves the original Map algorithm, operation
traces and 64-key write scopes. It measures journal removal **plus** scoped
metadata caching and narrower revision writes. It is not an isolated journal
ablation. Results are in `bench-2026-10-16-123128.md`; the corresponding result
directory contains the exact hashed source archive. Fixed arena reservation does
not reveal transient allocation savings, so no peak-memory claim is made.

The whitepaper was deliberately left unchanged while this optimization work is
being evaluated, as requested. The current runtime contract is documented here,
in `ver1/README.md`, and in the application conventions.
