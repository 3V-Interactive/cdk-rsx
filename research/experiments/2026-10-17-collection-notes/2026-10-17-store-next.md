# Streamed upgrades and lean Store boundaries

Implemented and qualified, with independent source, performance and IC review. The baseline is
`28a1d8d`, Store format 10. Five independent worktree lanes investigated the
[reviewed hypotheses](2026-10-17-possible-bugs-verification.md), with an IC peer
reviewing platform limits and measurements throughout. All writes stayed in this
repository. Existing typed Rust PocketIC clients provide the execution harness;
there is no new transport or PocketIC client framework.

## Selected implementation

| Area | Change | Relevant evidence |
| --- | --- | --- |
| Collection conversion | Collection-owned transient sessions and entry capabilities; Map streams its frozen source and reads located values directly. Target Map uses ordinary insertion without a redundant membership lookup. | [Upgrade lane](../2026-10-17-store-next/upgrade/report.md) |
| Upgrade engine | Publish continuation frames once per bounded turn; actor installation processes up to 128 items per turn. Permit one first item above the logical byte allowance when its compiled bound requires it. Explicit staged budgets remain strict. | [IC migration tests](../2026-10-17-store-next/ic-migration/README.md) |
| Principal fields | Advertise the existing 30-byte object representation through `OBJECT_SIZE`; leave canonical `FIXED_SIZE` unadvertised. Direct Map/Hash packing is unchanged. | [Principal qualification](../2026-10-17-store-next/principal/report.md) |
| Descriptor initialization | Write unused slots directly when creating a descriptor page, preserving useful admitted descriptors in the cache. Encoded bytes and allocation order stay unchanged. | [Cache experiment](../2026-10-17-store-next/metadata/cache-report.md) |
| Raw callback safety | Detect conflicting nested writes before publishing a changed raw record snapshot. Metadata-only changes and unchanged outer snapshots remain valid. Ordinary bound field access is outside this check. | [Lifetime tests](../2026-10-17-store-next/lifetimes/README.md) |
| Ownership boundary | Disposal candidates stop at the immortal owner-root anchor; explicit retirement of that anchor remains forbidden. | [Actual IC lifetime fixture](../2026-10-17-store-next/lifetimes/evidence/summary.json) |
| Build diagnostic | Reject a memory field colliding with the generated `__from_bound` constructor, at the offending field. | [Compile probes](../2026-10-17-store-next/lifetimes/constructor-diagnostic.md) |

There is one production Map format and allocation policy. The prototype does not
retain an old builder, compatibility path, journal or extra ordinary-operation
validation. Store remains independent of Collections. Application roots, opaque
module handles, scoped service composition and owner-local typed upgrades keep
their existing authoring model.

## Matched migration and component gates

The scalar migration results use the final integrated SDK, fresh source/interface/
export-checked artifacts, identical frozen baseline V1 binaries and the same
runner. Descriptor and Principal results use their isolated lane sources; the
full integrated collection gate is separate below. Timed operation bodies
exclude Candid. The startup-prefix boundary is defined below; it is not the
complete installation charge.

| Workload | Before | Selected candidate | Change |
| --- | ---: | ---: | ---: |
| 100k scalar Map conversion, retained startup prefix | 8,657,623,219 | 3,180,434,740 | −63.26% |
| 100k scalar Map conversion, stable startup prefix | 11,974,560,761 | 3,918,300,486 | −67.28% |
| Descriptor-page boundary, complete measured scope | 1,787,481 | 1,489,638 | −16.66% |

The final scalar post-conversion gate has 42 operation rows: twelve lower, thirty equal,
none higher, with live allocation and capacities matching the baseline. The final
large-value gate has 60 rows with three exactly repeated samples: twelve lower,
48 equal, none higher. Its post-operation memory counters also match, including
the prepared growth and split states. Three repetitions restore the same
populations; they are not three independent populations.

Principal qualification covers 152 authorization/Map rows and 304 activated
sequence rows, with no increases. Authorization improves about 15–31%; direct
ordered Map operations match. Full 10k Principal sequence scans improve 6.7–7.4%,
and allocated/pool bytes decrease 319,488 per placement within unchanged backing
capacities. These overlapping memory measures must not be added. Sequence IC
values use eight Principal payload bytes; native tests separately cover all
Principal lengths. Other composed record profiles are not universally qualified
by those results. The descriptor lane additionally records 5,850 unchanged
ordinary Map instruction samples and four byte-identical native backing images.

## Large migrations and IC limits

The migration fixture has **128 MiB logical payload**, transforming 96 MiB and
adopting 32 MiB without changing its handle or content. Its approximately 541 MB
live allocation is a different measure. The oracle checks every transformed
byte, exact adopted identity, cleanup, continued writes and a deliberate trap
after conversion/activation/cleanup. A failed upgrade must restore the old
executable, bytes, handles and capacity counters. Queries while installation is
pending can see the old snapshot; a queued update runs against the version left
by the completed installation.

Both placements pass on the final SDK, including the late-trap rollback and
queued-update version checks. A fresh stable-placement control also passes with
default PocketIC scheduling, one upgrade attempt, no snapshots and no preceding
failed upgrade. Matched experiments disable installation rate gating while
retaining Production instruction and page limits.

| 128 MiB fixture | Baseline prefix instructions | Final prefix instructions | Change |
| --- | ---: | ---: | ---: |
| Retained | 31,312,577,590 | 28,961,808,189 | −7.51% |
| Stable | 32,980,765,410 | 29,814,880,319 | −9.60% |

Final live allocated bytes are 541,102,848 in either placement. The retained
variant's retained backing extent is 955,990,528 bytes; the stable variant's
stable capacity is 956,039,168 bytes. All thirteen post-conversion Store counters
match the baseline. These are post-run values, **not measured migration peaks**.
The instruction prefix runs from post-upgrade entry through conversion,
activation and source cleanup into root binding, excluding the lifecycle tail,
pre-upgrade and compilation. Observation ticks are not asserted DTS slice counts.
Earlier rejected builders' smaller allocation/extents remain experimental results.

The actual custom-Stack progress probe also passes four final cases: actual
string lengths 1 and 40,000 in both placements, exact three-item order/content
and the new tag. Its static item charge is 80,052 bytes; all four baseline cases
fail with `BudgetExceeded`. This independently exercises the installation-only
first-item rule rather than inferring it from many small map values.

The current documented limits are 500 GiB stable capacity, 300 billion
instructions per installation/upgrade, and 8 GiB stable access/read and write
allowances per upgrade. In the measured replica, writes also enter the distinct
accessed-page set: the source and destination do not receive independent 8 GiB
access allowances. DTS resumes one execution across rounds; it does not reset
these budgets. See the pinned [IC limits and execution review](../2026-10-17-store-next/ic-migration/README.md)
and [binary/source provenance](../2026-10-17-store-next/ic-migration/provenance.json).
The test runs are not a maximum-capacity qualification.

Unchanged adoption can make a large graph cheap to upgrade. Rewriting a 200 GB
stable Map cannot fit one upgrade merely because freed blocks are reused.
The actor hook also drains physical retirement before returning; removing a
large collection consumes that same finite installation budget.
[Consuming conversion](../2026-10-17-store-next/upgrade/consuming-design.md)
remains a research design: source reads during legal converter replay and aliases
must remain correct, and released capacity must become reusable by the target.
Entry-local, restricted conversion is a promising narrower experiment. General
multi-message consumption would require an explicit forward-recovery/access
contract; the actor lifecycle does not silently switch to it.

## Rejected alternatives

Dense, partially filled and topology-preserving sorted builders all improved
migration throughput. Their later map operations exposed real instruction
regressions from allocation/growth or page footprints. Restoring proportional
payload headroom still left four large-value operations 3–8% slower. The selected
streamed-source/ordinary-target design removes the builder entirely. Its scalar
migration saving is smaller, while both post-conversion gates have no increases.

Principal canonical fixed-width advertising, broad/narrow fixed-key branch
policies and a leaf-byte clamp also failed broader operation screens. They are
preserved as [experiment evidence](../2026-10-17-store-next/README.md),
with source variants and exact receipts, rather than production knobs.

## Integrated qualification

The selected SDK source is `00fd490426f612f3987d1d3580110691a30a2f5f`.
The shared 356-input inventory hashes to
`19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`.
This inventory has a different scope from the earlier 404-file qualification
inventory; their counts are not interchangeable.

Final native/static checks pass: 1,349 Rust executions in 260 suites, three
existing ignored examples, 95 negative build probes, isolated feature checks,
34 builder tests and Wasm authoring checks. All **thirty fresh correctness Wasms** pass actual IC qualification: ten
canonical applications, four independent/recursive applications, three memory
lifecycle probes, twelve collection boundary/conversion binaries, and one raw
lifetime probe. They cover ordinary endpoints, authorization, root and nested
conversion, aliases, sparse-address marker preservation above 4 GiB, rollback,
KEEP and cleanup. All final-source large-migration/default/Stack controls pass
separately. The [qualification packet](../../archive/artifacts/2026-10-17-store-next/qualification.json)
records each successful batch and confirms no owned descendants remain. The
[coordinator record](../2026-10-17-store-next/run.json) and individual
receipts retain exact source guards, metric boundaries and process cleanup.
The [full matched benchmark](../../archive/benchmarks/reports/bench-2026-10-17-225442-comparison.md) passes
2,940 cases / 8,820 samples: 90 lower, 2,850 equal, none higher for both body and
inner instructions. Each lower row saves 22 instructions; this is a preservation
gate, not a broad throughput gain. Independent review finds no increase in any
of 10,634 individual message-step positions. All available committed-memory
metrics match, with unavailable counters preserved. Fixtures, runner, compiler
flags, PocketIC executable and measurement contracts match; all three repetitions
are exact. All 78 workers and servers in each full run are reaped.

An intermediate native run stopped after 1,027 passing executions because a new
test imported derive-only APIs without a feature gate. The test-only gate was
fixed and its no-default/Principal-only/derive configurations passed. That failed
run remains preserved; it is not final qualification evidence.

The research migration builder initially reused a Cargo package output after
copying different fixtures with preserved timestamps into the same path. Those
old scalar results retain an explicit mixed-fixture attribution limit. The
repaired caller uses fresh source copies, forces native/Wasm root compilation
and independently checks source methods, generated Candid and actual exports.
All ten rebuilt semantic/payload baseline artifacts are byte-identical to their
frozen controls. Fresh final-source scalar results above resolve that attribution;
no production SDK builder change was needed.

The first dedicated collection batch passed all ten runtime cases, then its
lockfile mutation guard failed: the old script regenerated dependencies and
updated cached libc while reconciling a missing optional Principal dependency.
The research-only script now uses committed locked graphs; the missing Principal
entry is recorded with the original libc pin. All twelve binaries and ten cases
were rebuilt/rerun successfully. The SDK source and benchmark inputs did not
change. The failed receipt and regenerated lock snapshots remain preserved; the
final packet combines the explicitly successful batches rather than claiming
the initial sequential wrapper exited successfully.
