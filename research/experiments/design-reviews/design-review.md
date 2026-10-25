# Design review record

This records the read-only research and peer review of Draft 2 on 15 October
2026. It is historical review of an abstract design, not certification of current
code. The root author made all changes under `icrustmem`; agents inspected source
and drafts without writing
files or running builds. No performance measurements were produced.

The proposal has since become an implemented cdk-rsx SDK and hybrid Store, with
wasm64 as its only canister target. The temporary wasm32 option was removed;
[historical target qualification](../2026-10-18-memory/2026-10-18-wasm-targets.md)
records that experiment. Current architecture and qualification are in the
[whitepaper](../../archive/docs/ver1/design/kernel.md), [SDK guide](../../../ver1/crates/cdk-rsx/README.md),
[verification record](../../archive/docs/ver1/docs/verification.md) and [status](../../archive/docs/ver1/docs/status.md).
The original open choices and gates below must not be read as current missing
features. In particular, generated lifecycle hooks, KEEP startup, runtime drain,
typed root conversion and counted ownership are implemented. Store has no local
rollback journal or tracing collector; IC installation rollback covers ordinary
root conversion across DTS slices. See [root implementation](../../archive/background/root-as-actor-body.md)
and [fork report](../../archive/background/cdk-rsx-fork.md).

## Review coverage

Twelve agents examined complementary concerns: allocator design, map layout,
application authoring, library requirements, migration safety, Motoko reuse,
performance counterarguments, IC memory execution, IC metering, IC lifecycle,
toolchain generation and retained-memory alternatives. Initial findings informed
the draft; focused second reviews checked corrections. The final IC-execution,
migration-safety, retained-arena and toolchain reviews reported no remaining
material contradiction in their reviewed sections. A final library consistency
review also required preserving the current 32-step scheduler batch upper bound;
that correction is included. Backend experimentation does not silently change
scheduler policy.

The conclusions below identify actual design changes, not a vote that one backend
is already fastest. Source references and revision pins are in the other
[research notes](README.md).

## Material findings and resolutions

| Finding | Resolution in Draft 2 |
| --- | --- |
| Monotonic IDs used as descriptor array indexes grow forever under churn | Reusable descriptor slot plus never-reused resource serial; bounded directory and stale-handle validation |
| An independent tree still rewrites large application values if layout is unchanged | Separate control records and immutable payloads; bound nodes; provide field/key-only and old-value-discarding operations |
| Stock stable-map allocators assume exclusive memory | Treat shared allocator support as explicit adaptation; keep stock/shared-table baselines |
| Physical offset-only cache keys survive reuse incorrectly | Allocation incarnations, schema-aware decoded entries and centralized invalidation |
| Scope retirement alone leaks independently deleted objects in a long-lived scope | Inline records or owning-entry child scopes; plain aliases never imply retirement |
| Strictly descending pin ranks alone permit cycles through parent/child ownership | Combine nonincreasing ownership ranks with strictly decreasing independent-pin ranks; containment references are non-retaining |
| Freeing a descriptor before all retirement edges are processed risks stale cleanup targets | Exclusive subtree cleanup with edge-release phase before allocation/slot release |
| Prepared tree paths can be repaired while business decisions remain stale | Separate structural and semantic revisions; preserve owner state through prepare/apply or revalidate before mutation |
| Constant-time cutover can hide an unbounded ownership rewrite | Staged adoption intents and one activation token; bounded normalization afterward |
| Adoption normalization using staged snapshots can overwrite live target changes | Validate full identity/token and update current target metadata conditionally |
| Capacity estimates do not reserve actual migration progress space | Durable reservation/accounting and space-blocked state; never evict unresolved business/transport state |
| A generic Result-returning write closure suggests rollback it does not provide | Expected errors in preparation; authorized apply has no expected business-error return; unexpected partial failure traps |
| Rust borrows alone do not prove no clocks, calls or global effects | Borrowed authority plus private runtime APIs, architecture/effect checks and explicit limitations |
| Physical callbacks cannot be recovered merely from durable IDs | Distinguish per-owner schema drain from whole-canister native runtime drain |
| Timer/callback/DTS behavior was too loosely described | Scope atomicity to application execution; cleanup is separate, DTS is not commit, and timer recovery has an explicit wakeup |
| A stable-memory-only premise could miss a better runtime | Keep generated retained arena and hybrid as serious candidates with explicit startup/allocator gates |
| A macro does not intercept arbitrary Rust assignments | Snapshot edit wrapper or generated field access; richer compiler integration stays optional |
| A retained anchor accidentally missing on upgrade could be treated as a fresh install | Mandatory fail-closed reopen; fresh initialization is never an upgrade fallback |

## Choices left undecided in Draft 2

That design favored typed durable handles, independently rooted collections,
shared allocation, explicit lifetime management, small owner modules and generated
contracts. It does not freeze the tree family, node size, backing placement,
reference-directory geometry, cache policy or degree of compiler integration.

A shared table may outperform independent roots when maps are tiny and cold or
share hot upper nodes. A retained arena may outperform stable copying for frequent
field access, but requires a controlled Wasm/Rust runtime profile. A hybrid may
fit these libraries well, at the cost of two backing domains. Scope ownership may
be sufficient; generated-graph tracing remains available if real application
lifetimes justify its complexity. These are experiment choices, not correctness
exceptions.

## Original qualification gates before publishing V1

1. **Durable interpretation:** reject wrong formats/owners/schemas, deterministic
   byte/layout fixtures, independent module addition, and two-binary reopening.
2. **Authority and commit:** compile-fail borrowed-view tests, semantic revision
   checks, expected-error no-write behavior, trap injection and cross-library
   synchronous consequences in actual Wasm.
3. **Lifetime and reuse:** churn within long-lived modules, stale slot/page reuse,
   pins and containment cycles, edge-first cleanup and upgrades between batches.
4. **Migration:** partial copy, key collisions, sharing relocation, bounded
   activation, foreground-safe adoption normalization, abort and capacity pressure.
5. **Retained option:** stack/statics/constructors, allocator domains, async
   lifetime, missing flags/anchors, explicit startup and unsupported-toolchain
   rejection. A passed stable backend does not establish these properties.
6. **IC lifecycle:** failed callback with successful cleanup, consumed timer,
   physical drain, query cache behavior, DTS pause/trap and failed post-upgrade.
7. **Performance:** matched operation traces and cache budgets, cold/warm queries
   and updates, complete reclamation/GC cost, payload-size independence, memory
   overhead, code size and worst uninterrupted work on pinned environments.
8. **Developer experience:** a small reducer, Reader-like module, nested Takt
   update and Reactor publication remain understandable without allocator code;
   generated errors point to user declarations and schema changes are reviewable.

The review's next deliverable was a small memory/toolchain prototype and benchmark
harness to decide the backend before a complete Takt/Reactor/Rechain port. The
implementation and measurements now exist; those three library ports remain
future work. Their observable module and unresolved-effect contracts still
provide port requirements.

## Scope clarification recorded for Draft 2

Custom memory allocation, persistent layouts, memory-specific startup/linker
integration and generation are in scope, without a required existing memory crate.
The user explicitly excludes changes to IC async machinery. The memory project
therefore leaves the executor, callback dispatch and callback ABI with the existing
runtime. Runtime-lived allocations and safe upgrade boundaries remain necessary
integration facts, not reasons to redesign that runtime.

The controlled retained/hybrid prototype led this proposal. A complete stable-only
implementation is not a first-step dependency; small baselines remain useful.
Section 18.5 of [Draft 2](kernel-draft2.md) defined the memory responsibilities
and extensible collection boundary.
This scope preserves the established ownership, migration and IC execution
obligations. No performance result is implied by the prototype choice.
