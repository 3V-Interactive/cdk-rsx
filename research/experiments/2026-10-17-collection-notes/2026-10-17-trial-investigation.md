# Investigation of populated CDK application findings

Five investigators used **gpt-6.1-sol, max reasoning** against SDK
`976a31e317b35953af70900d293b7ef6d938d47f`. They inspected the completed app
trials, ran focused reproductions and reviewed the proposed fixes. SDK runtime
code, manifests, lockfiles and the original playground evidence were unchanged.
This is an investigation, not an implementation or a patched-SDK benchmark.

The user clarified the conversion convention during this work. Every module
reads only its own frozen memory when upgrading, including nested modules.
Parents compose child-owned converters through opaque handles; sibling state
and conversion order supply no application information. This is now explicit
in [convention.md](../../archive/docs/convention.md#each-module-upgrades-its-own-memory), the
[whitepaper](../../archive/docs/ver1/design/kernel.md#11-one-actor-root-and-composed-module-upgrades)
and [layout goals](../../archive/docs/ver1/design/memory-layout-and-goals.md#attachments-determine-lifetime-and-upgrades).
The build race described below is independent of memory conversion.

## Findings and recommended order

| Finding | Evidence | Recommended next work |
| --- | --- | --- |
| Object headroom can waste a physical allocation class | A typical new Document is 772 bytes; current payload rounding requests 1,024, then the allocator adds its 64-byte header and allocates 2,048. The data and header fit in 1,024. | Make new Object allocation headroom header-aware; compare initialization and gradual-growth policies before selecting the final formula. |
| Builder can silently publish the wrong revision | Two concurrent build pipelines reproduced V2 Wasm under a V1 receipt with matching APIs and valid checksums. Reusing a destination stem causes a separate publication race. | Coordinate physical Cargo output namespaces and destination stems, capture the tool privately and publish receipts coherently. |
| Generic conversion bookkeeping is expensive for actor installation | Native census measures approximately 1.5 KiB of temporary alias/ledger/pin blocks per changed resource, before replacement data. | Investigate a compact installation-scoped engine or packed bookkeeping. Preserve alias-once conversion, root atomicity and owner locality. |
| Bound cleanup does not report committed completion | Five native cases reproduce explicit zero returns while finalization queues more descendants. The isolated raw drain loop works. | Specify the existing step semantics and provide completion after a dedicated maintenance scope has finalized. |
| Principal support is an avoidable canister configuration trap | A minimal Principal field fails without the Store feature and compiles with it; the tracker previously emitted 71 cascading errors. | Enable Store's existing `principal` feature through `cdk-rsx`; leave standalone Store opt-in. |
| Several authoring difficulties are example/discovery gaps | Eight expected compile outcomes confirm existing bindings, borrowing, privacy and exact child-version behavior. Chunked upload already works. | Add one concise compiled composition recipe and connect payload limits to the existing durable upload pattern; avoid redundant wrappers. |

## What the memory growth actually means

The tracker gained 25,729,024 allocated bytes. New descriptor pages account for
**25,722,880** of them: 1,570 pages at 16,384 bytes each. The descriptor table keeps
its peak capacity, while its freed slots can be reused. Most of the much larger
exposed-capacity increase is unallocated arena space left after staging and
retirement. The recorded final arena space minus allocated blocks is about
383 MB for tracker and 462 MB for knowledge base; this includes group-owned free
fragments and is not a guarantee that any requested allocation fits.

Unchanged-SDK probes at 256 and 2,048 rows demonstrate actual reuse. Tracker's
second conversion and later doubled population do not grow its arenas or
descriptor pages. The larger Document representation can need another high
water when two larger generations coexist; a third conversion then reuses it.
These observations do not support a recurring per-upgrade leak.

Knowledge base also has an avoidable Object allocation cliff. Header-aware
headroom predicts roughly **102.4 MB less physical allocation for 100,009 typical
documents**. This is size arithmetic backed by current-layout probes, not a
measured candidate result. Larger editor/summary representations can legitimately
need the larger class.

Two headroom policies deserve a small matched comparison. Capping current growth
headroom at the header-aware class ceiling avoids extra initialization but can
relocate twice within a physical class. Reserving the whole class payload reduces
those relocations but can initialize more slack. Neither may expose an existing
allocation's uninitialized tail: preserve `block_len` as the reuse boundary.
Cleanup and IC peers reviewed this distinction.

See [upgrade report](../2026-10-17-trial-investigation/upgrade/report.md),
[raw accounting](../2026-10-17-trial-investigation/upgrade/accounting.json)
and [capacity peer review](../2026-10-17-trial-investigation/cleanup/peer-review.md).

## Upgrade engine and the IC

The actor currently uses the generic durable Engine/Job path. IC time slicing
preserves the active Wasm invocation, including Rust locals; it does not require
an application migration job merely to survive a slice. Failed installation
restores the committed code and both memory domains. A leaner engine is therefore
plausible, but its correctness and savings are not yet established.

The SDK's **14 MiB transient allocator** prevents simply replacing all durable
records with an unconstrained Rust map. A design must bound scratch space,
preserve shared aliases and adopted content, handle restart/rollback, and retire
obsolete resources. It must retain the new owner-local conversion convention.
No extra journal, cross-module reads or historical compatibility path is needed.
The [IC report](../2026-10-17-trial-investigation/ic-runtime/report.md)
contains pinned PocketIC 16 source references and the required acceptance cases.

## Current runtime costs

The IC investigator built one tiny public-API canister and measured 246 calls,
82 groups with three exact repeats. Each sample restores its seeded snapshot.
Counters surround complete root scopes and exclude transport work.

| Current small control | Retained instructions | Stable instructions |
| --- | ---: | ---: |
| Empty query read scope | 83,990 | 83,990 |
| Bound method returning a number | 84,176 | 84,174 |
| Scalar projection, query | 88,515 | 89,638 |
| 32-entry Map hit including projection, query | 95,371 | 184,450 |
| Empty update scope | 84,883 | 84,883 |
| Scalar setter, same value | 170,737 | 330,573 |

Service views add only hundreds of instructions in these controls. Current access
reuses the cached Store and lifecycle proof; it does not rebuild services or
recompute static schema hashes on the matching-revision path. Remaining fixed
entry work has not been exclusively attributed to individual SDK functions.
Pinned IC memory tracking also imposes region-access and dirtying costs; the
scope total must not all be labelled removable SDK validation. Historical
controls from older SDK revisions are not substituted for this current probe.

[Raw current samples](../2026-10-17-trial-investigation/ic-runtime/results.json),
[analysis](../2026-10-17-trial-investigation/ic-runtime/analysis.json) and
[IC interpretation](../2026-10-17-trial-investigation/ic-runtime/report.md)
record the measurement boundaries and target-specific costs.

## Build, cleanup and authoring follow-through

The [builder report](../2026-10-17-trial-investigation/builder/report.md)
records five deterministic interleavings with the real Wasm validator and a small
native Cargo calibration. Export mismatches sometimes reject substitution;
identical APIs can pass. This is a mutable build-artifact problem, not a reason
to add runtime memory checks. Its reviewed lock design separates tool acquisition,
application outputs and destination publication. It keeps unrelated builds
parallel and explicitly covers orphaned writers and non-atomic unlocked readers.
[Peer review](../2026-10-17-trial-investigation/authoring/peer-review.md)
found and corrected a tool-library namespace/deadlock gap in that proposal.

The [cleanup report](../2026-10-17-trial-investigation/cleanup/report.md)
explains automatic eight-turn maintenance before the callback and new retirement
candidates finalized after it. A dedicated post-finalization result such as
`{ work_units, pending }` can use existing metadata without a scan or new stored
fields. Flushing candidates early inside the bound step would break supported
detach/reattach sequences; do not use that as the fix.

The [authoring report](../2026-10-17-trial-investigation/authoring/report.md)
distinguishes valid compiler rejection from missing capability. Named dynamic
services, private lifecycle tests and child-owned conversion already work.
The 128 KiB encoded envelope is SDK policy; BlobBuilder's 64 KiB chunk bound is
separate. A complete upload example should show authorization, publication,
cancellation and interrupted-upload upgrade, without assuming append is retry
idempotent. Accepted Candid internals were not audited or benchmarked.

No fixes were implemented in this investigation. The three canonical-document
edits clarify owner-local conversion; production runtime behavior is unchanged.
