# Bound services: implementation and peer review

The [original research](2026-10-16-module-memory-binding.md) led to the
[implemented convention](../../archive/docs/convention.md). The persistent graph remains attached
to one actor root. Transient service instances receive direct opaque child
identities and dependency instances at startup. Generated views lend read or
write access without rebuilding that graph.

A single `root::with` frame supplies coherent reads/writes and defers disposal
until all participating service methods finish. A new child can be used before
attachment. Removing and reattaching its handle within the frame preserves its
identity. Transient `Rc` references never retain persistent state. The scope,
not an arbitrary IC message, defines disposal finalization. Physical descendant
reclamation remains bounded and can continue later.

Read-only reviewers found and the implementation corrected:

- Child pure edits originally trapped domain rejection unlike root edits. Both
  now reject before writeback consistently; actual persistent failures still trap.
- Synchronous query guards originally preceded query execution classification.
  Guards now run inside that context. A separate scoped classification flag covers
  cancellation destructors without changing scheduler transitions or method
  lifetimes. Cleanup drops its saved waker inside the originating recovery context.
- The branch movement example initially changed a product price and could reject
  after detachment when its sample product was absent. Moving now preserves
  contents and works for an empty branch.
- A benchmark fill previously used sixteen independent 64-key write scopes for a
  1,024-key message. The new app pattern shares one frame per message. Reports
  disclose this scope change; timing includes finalization before the body ends.
- The comparison build previously wrote into the upstream sibling. It now treats
  that repository as read-only and places all products under this repository.

Native tests cover shared service identity, sibling visibility, pure edit errors,
opaque codec identity/reference visitation, creation/use/attachment, in-scope
moves, final-detachment invalidation and rejection of nested access during edits.
Compile-fail checks cover query mutation, views/futures escaping a scope, opaque
field access, binding signatures and invalid transparent attributes. PocketIC
checks all four app canisters, nested upgrades, branch movement, dependency calls,
query guard rejection and asynchronous callback/trap recovery. The kernel suite
also checks high-address retained/stable memory, upgrade rollback and scaling.

Opaque privacy is ordinary Rust encapsulation. Raw Store/codec and constructor
APIs remain trusted infrastructure; `Bound::create` is an explicit raw construction
escape. This is not isolation against hostile code within the same canister.
Collection views release short access borrows; edit callbacks must not reenter
another bound memory operation. Queries and updates return owned data before
awaiting. No local journal or general Rust heap GC was added.

The complete [13:46 comparison](../../archive/benchmarks/reports/bench-2026-10-16-134612.md) records 336 verified
observations using the new app pattern. Earlier reports remain historical. The
native benchmark crate continues to exercise raw Store mechanics intentionally;
it is a kernel microbenchmark rather than the application authoring example.

Shop's public `add_to_main_and_branch` endpoint demonstrates two independent
Inventory instances inserting within one scope, across retained and stable
placement. The actual wasm64 PocketIC test checks successful insertion in both,
then a duplicate in the second after the first succeeds. The trapped execution
leaves the first absent and the existing second unchanged. No undo journal or
per-service commit API is involved.

Authoring refinement: Shop's root now contains only opaque attachments and startup
wiring. Branches owns its directory and V1/V2 conversion; Settings owns the shop
name; Pricing owns currency behavior. Branch creation is empty. Construction and
movement probes live in branches/tests.rs, with test-owned fixture data. Quickstart
and benchmark roots likewise bind separate domain services. No storage-kernel
format or async behavior changed in this cleanup.

The next [authoring refinement](2026-10-16-concise-memory-bindings.md) generates
stateful service constructors and private direct `self.memory` access from the
existing `Bindings` derive. Opaque wrappers remain a Rust privacy boundary, not
Motoko-style nullable shells.
