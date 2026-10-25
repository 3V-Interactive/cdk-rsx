# Bound fixed-field copies — rejected

**Decision: rejected for production.** Source correctness passed, but actual cold
queries and dynamic bindings regressed enough that the generic field cache and
transient epoch machinery are not justified. The warm update gains remain valid
for those workloads. See [OUTCOME.md](OUTCOME.md) and the
[actual-query comparison](../../../archive/artifacts/2026-10-17-round4/access-control-retry/comparison.md).

Baseline: `c2ae4faafac5f7b7628dd02a4d23709540953718`, full run
`2026-10-17-032600`. This isolated experiment is retained as measured research;
its source/tests and optional atomic API cleanup are not part of the selected
production composition. The implementation description below explains the rejected
candidate, not current production behavior.

## Source-backed opportunity

Services already bind their opaque `ModuleRef` once. Each generated fixed-field
getter nevertheless reads that module record's current descriptor, allocation
liveness and payload bytes again in the next call. The descriptor must remain
current; the unchanged copied field need not be fetched from its backing again.
A collection's own operations still admit their independent resource and state.

The candidate keeps small fixed-field copies on the long-lived service's
`Memory<R>` binding. There is one lazy slot per compiled record field, so alternating
several collections does not thrash one shared slot. `MemoryContract` derives the
field count and field index alongside the existing compiled offsets. Fields up to
32 bytes use the cache, covering current handles and ordinary small scalars;
variable and larger fixed values keep their ordinary access path. Slots are
allocated on first successful eligible getter, not when binding the service.

This is not a Store-wide cache or a per-call enlarged collection view. The service
owns a `RefCell<Vec<Option<CachedField>>>`; its scoped `Bound` borrows it. Application
method syntax is unchanged. Scoped views remain `Copy`; the service's `Memory<R>`
owner is no longer `Copy`. Raw `Module`/`ModuleRef` views have no field cache, so the
optional cache lifetime is independent of the copied raw handle's lifetime. The
Store access capability remains scoped in either case.

## Authority and invalidation

Every getter first admits the exact current resource through `StoreRead::meta`,
including Store identity, owner, incarnation and liveness. The binding fixes the
module identity and compiled type. A cache hit additionally requires the current
resource revision, compiled field offset and field width. A miss performs the
normal typed Object field read and copies its actual bytes. Different fields have
independent revision entries; there is no bulk cache scan on every mutation.

The cache's borrow ends before any custom value decoding. Cached bytes are owned,
not native pointers or borrowed backing slices. They do not retain a persistent
edge, pin detached modules or permit access outside the execution capability.
Schema/root/payload changes through supported typed writers advance the resource
revision. The complete audit and trusted representation boundary are recorded in
[revision-proof.md](revision-proof.md).

A fresh transient Store incarnation is minted at `format` and `open`. It is never
stored in the persistent image and is exposed only through the sealed Access
implementation. Consequently a service surviving a native snapshot restore cannot
reuse bytes from an aborted execution whose numerical revision later repeats.
The same rule covers native reopen and replacement of a Store instance. No startup
scan or persisted format change is involved. On the IC, heap, cache and backing
changes share execution rollback; checked binary startup reconstructs them.

## Costs and measurement boundaries

The owner adds a small cache header and lazily allocated entries proportional to
its compiled field count, including fields too large or variable for caching.
The first eligible getter therefore allocates slots for the whole record; the
four/five-field qualifier does not bound the cost of wider records. Each entry owns
32 payload bytes plus its offset, length
and revision. The scoped view gains one borrowed cache pointer; Store gains one
8-byte runtime incarnation. The native fixture measured `Memory<State>` and its
generated `StateView` at 72 bytes each on the pinned native target.

This helps reused startup services. A service bound dynamically in every call is
cold every time and pays allocation/fill work. Likewise a real IC query discards
its cache fills when its heap changes are discarded. Repeated queries only reuse
entries previously seeded by an update or other committed runtime setup. Regular
queries also use a different heap modification-tracking path in the inspected IC
source, so update-screen allocation costs cannot stand in for actual-query costs;
see the [round-4 IC note](../../2026-10-17-collection-notes/2026-10-17-round4-ic.md). A module field-changing
update can leave other field entries cold until accessed again.
These are material controls, not claims of universally warm performance.

The ordinary benchmark population uses updates and warms long-lived service
bindings; read measurements also execute in updates. Their cache-hit results must
be labeled accordingly. The completed companion separately exercised actual cold
queries, query-after-field-replacement, dynamic binding, trap/retry and upgrade reset.
Removing an early stable read can shift a later IC mapping charge rather than
eliminate it, so only measured body intervals establish savings within that
boundary; they exclude Candid, setup and verification.

## Frozen inputs

- Source patch: `source.patch`, SHA-256
  `189ebfb6b201b77cf12d24f0b75c145b544b3b897e1db26339a5e08c946032c5`.
- Tests patch: `tests.patch`, SHA-256
  `40af0cee3c4b541738238aa0cd4da8186aa60eb96780d079d1decfff18308acd`.
- `source-baseline.json` records exact baseline and overlay source hashes.

The five new tests use generated getters in both placements, alternate multiple
fields, observe descriptor admission versus payload reads across calls, create a
cold dynamic binding, mutate through independent aliases and raw valid writers,
replace/free roots, retire/reuse resources, reject wrong owners/Stores, reopen a
Store and reproduce native rollback/retry at the same numerical revision.

From the pinned `ver1` environment:

```sh
cargo test -p cdk-rsx-store --test bound_field_cache -- --nocapture
```

Formatting and combined patch applicability pass. Independent source review passed
for both frozen hashes, including all seven baseline/overlay source checks and the
five focused tests. The measurement owner subsequently passed 158 native executions,
including the five new tests and the existing Store admission/generated binding
coverage (`research/artifacts/2026-10-17-round4/bound-access/native.log`). The ordinary
1,252-case screen has 1,026 improved and 226 regressed body intervals, with unchanged
reported committed memory. The companion passed all 120 actual-query observations
and four trap/retry/KEEP lifecycle cases, but cold/dynamic performance regressed;
the candidate is rejected. No frozen source, test, artifact or readiness manifest
was modified to record this outcome.
