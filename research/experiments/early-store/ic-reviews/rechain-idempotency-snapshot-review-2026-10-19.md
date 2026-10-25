# Rechain idempotency snapshot: independent source review

No blocking source issue found in production `beb24ecb511d997201581f0858d0b1384d229726`
against `74c53af1`. This is a read-only review, not Wasm or actual-IC qualification.
The [receipt](rechain-idempotency-snapshot-review-2026-10-19.json) pins nine reviewed
source files; the author's 15 unchanged-input hashes and all 53 compact replay
archive members were also verified. No builds or tests were repeated.

The only runtime change is
[`idempotency/mod.rs`](../../../rrt/crates/cdk-rsx-rechain/src/idempotency/mod.rs).
Its snapshot contains the constructor-owned chain, limit and typed collection
identities. The module's private
[`State`](../../../rrt/crates/cdk-rsx-rechain/src/idempotency/memory/v1.rs)
has no later configuration or handle replacement path. It does not copy collection
contents or retain a borrowed Store view. `Bound::get` still performs ordinary
versioned object access; `bind(handle)` still supplies the current scope to each
collection's normal kind/schema/liveness admission. No check is replaced by a raw
address or cached collection admission.

Preparation still checks age, future time, fingerprint and retained duplicate
before explicit admission expiry, capacity and business preparation. Missing
metadata still returns without reading the module. The prepared `Plan` carries
only time and optional identity/expiry. Commit reads a new `State`, so no prepared
snapshot survives another reducer's callback. A metadata-free maintenance commit
still skips business-chain equality intentionally. Expiry range ordering, its
1,000-entry bound, both writer reservations, and expiration-then-records mutation
order are unchanged. The collection writers call no application callbacks, and
their changed contents cannot replace the module's saved handles. Dispatch still
traps on a failure after mutation begins; this change introduces no local undo or
returned-error recovery path.

The cost hypothesis is fewer repeated module admissions/decodes on accepted
requests, rather than fewer collection operations. Full-record decoding reads
more fields than one projection, so duplicate and explicit-expiry paths can lose.
The author's matched native result retains those small increases (+0.41% and
+0.60%) alongside accepted writes −2.35%; sample ranges overlap, and unchanged
future/old branches vary too. None of these percentages predicts IC instructions
or whole-pipeline throughput. Full decoding also does not promise the same error
timing for malformed unrelated fields; the behavioral comparison is valid typed
state.

The author's [report](../../../rrt/research/rechain-idempotency-snapshot-2026-10-19.md)
and [receipt](../../../rrt/research/qualification/rechain-idempotency-snapshot-2026-10-19/receipt.json)
retain the native result and exact canonical comparison boundary. A subsequent
IC screen, if selected, must use the unchanged workload, timing, limits and
complete-work drain checks. This review alone establishes no IC performance win.
