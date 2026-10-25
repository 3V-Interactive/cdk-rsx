# Independent counted-ownership source review

No source safety or correctness blocker was found in frozen runtime `a88936bb`.
This read-only review checked the exact eight changed crate files against the
commit; it made no edits or builds in the candidate tree. The
[review receipt](../../ver1/research/ic-reviews/counted-ownership-reactor-2026-10-19.json)
records file hashes, source base and qualification limits.

The counted API preserves exact per-source occurrence evidence, inbound totals,
rank/cycle checks and dynamic ownership/liveness admission. Public one-occurrence
helpers delegate to the same path. Explicit revisions advance by occurrence
count. ReferenceChanges still nets equal identities and publishes positive deltas
before negative ones, so same-scope detach/reattach keeps its existing lifetime.
Object count conversions are lossless on supported native64/Wasm64 targets;
negative native deltas use unsigned absolute value without overflowing on
`i64::MIN`. Checked edge, inbound and revision arithmetic retains fatal mutation
abort behavior.

The existing-pair path writes only the admitted leaf count and descriptor
revision/inbound fields. Their offsets match the encoded contracts. No persistent
allocation or user callback intervenes, so unchanged allocator links cannot be
overwritten by stale metadata. Both object admission invalidation and descriptor
cache publication match the full-save path. New/last structural edge paths retain
their descriptor refreshes after allocation/free and the reverse-neighborhood
checks. BirthWrite requires a born source for both counted methods and records
their full multiplicity; MigrationWrite forwards those constraints.

Reclamation still removes a whole unique edge in one bounded work unit with its
previous one-unit revision effect. Ordinary last detachment remains deferred to
Write finalization. A freed unreachable leaf can retain its former count instead
of the repeated path's final count one; no historical-free-payload or zeroing
contract is removed, and later allocation remains initialized. This difference
must not be described as full backing-byte identity after unlink.

One optional simplification exists: partial release cannot make inbound zero.
The prior neighborhood check proves inbound is at least the old edge count, and
the partial branch requires removing less than that count. Its extra zero-inbound
disposal branch is therefore unreachable. This is not a source gate blocker.
The owner subsequently removed that branch in its source tree; this cleanup was
also read and found sound. The receipt distinguishes immutable `a88936bb` file
hashes from that later source-only cleanup rather than claiming identical bytes.

A matched short IC gate is reasonable after the existing native and populated
SDK gates. The RRT diagnostic observes almost all net deltas at magnitude one;
it does not justify extrapolating large repeated-alias microbenchmark gains.
Count-one existing-pair narrow writes are the relevant remaining hypothesis.
Actual IC lifecycle and whole-application cost still require separate evidence
before adoption. No descriptor cache, scheduler, wire, budget, limit, tracing or
application-work change is included in this source review.
