# Sixth verification batch

Starting factory `b8a2c210feec5d7d08a313abcb389d2e38842f7c`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, 5 November 2026. Ten independently
scoped contributions are merged. Each linked note preserves the actual frozen
qualification identity, bounds, assumptions, controls and reproduction commands.
The SDK is unchanged throughout this batch; verification adds no product code,
runtime checks, stored metadata or Wasm bytes.

| Area | Checked contribution | Remaining boundary |
| --- | --- | --- |
| [Native providers](../../../verification/docs/workstreams/native-providers-batch6.md) | Actual VecBacking no-growth/overflow paths, arbitrary contents and ultimate owner frames; 5 reports/23 goals/23 leaves | Allocating provisioning, relocation and growth |
| [Wasm observations](../../../verification/docs/workstreams/wasm-authority-batch6.md) | Actual wrappers over changing explicit VM page observations; 2 native harnesses/20 covers | Actual VM execution and exclusive physical world authority |
| [Buddy acquisition](../../../verification/docs/workstreams/buddy-acquire-batch6.md) | Actual splitting/counter fragment with conservation for all 256 cells of the same execution; 5 new reports/36 goals/117 leaves | Initial selection, bin removal and physical ownership |
| [Buddy release](../../../verification/docs/workstreams/buddy-release-batch6.md) | Universal coalescing/insertion conservation and actual nonfinal live-counter prefix on the same header, with owning clients | Last-owner physical return and complete allocator/resource embedding |
| [Slab allocation](../../../verification/docs/workstreams/slab-allocation-batch6.md) | Actual partial-allocation fragment, free-head/remaining-chain effects; both policies/classes 0 and 15; 10 harnesses/66 covers | Other classes, arbitrary chains and fresh spans |
| [Slab release](../../../verification/docs/workstreams/slab-release-batch6.md) | Actual nonfinal paths: 4 harnesses/32 covers; separate conditional final dispatch: 4/14 | Final recorder supplies only pre-call snapshots; physical release remains open |
| [Allocation facade](../../../verification/docs/workstreams/allocation-facade-batch6.md) | Actual fast resize, invalid size and failed replacement; 6 harnesses/6 covers and 2 controls | General moving/zeroed allocation and full ownership composition; alignment is a fixture premise |
| [Stable leases](../../../verification/docs/workstreams/stable-leases-batch6.md) | Actual failure/retry/cached-count sequencing; 4 harnesses/11 covers and 2 controls | Constructing the exclusive physical stable domain |
| [Stable I/O](../../../verification/docs/workstreams/stable-io-batch6.md) | Actual adapter range/frame checks; 4 harnesses/10 covers and 3 controls; native writes through 4 GiB minus one, reads through 255 bytes | Actual System API/VM correspondence and wider byte histories |
| [Retained regions](../../../verification/docs/workstreams/retained-regions-batch6.md) | Full-domain extent arithmetic, real 32-byte region bounds/projections; 7 harnesses/20 covers, 3 semantic controls and 3 exact native borrow rejection checks | General provider/provenance, containers and lifetime refinement |

Counts describe different scoped artifacts and overlapping dependencies; they
must not be summed into a CDK correctness percentage. Native model checking,
deductive loop contracts, conditional models and compiler rejection tests retain
their separate meanings. Twenty original-derived core files/twenty-five goals
remain explicitly unproved.

## Review findings and repairs

Independent maximum-effort source reviews by [Astra](../reviews/astra-foundation-batch6-20261105.md)
and authenticated [Claude Fable 5.1](../reviews/claude-foundation-batch6-20261105.md)
found host-side qualification gaps and missing focused controls. These are
source reviews, separate from executed solver results. The
[receipt/diagnostic repairs](../../../verification/docs/workstreams/gate-repairs-batch6.md) and
[allocator-runner checks](../../../verification/docs/workstreams/runner-clean-batch6.md) are merged with
their own qualification identities. The subsequent compiler/logical-control
repair centralizes exact exit, goal/error and fatal-diagnostic checks without
changing proof algorithms. Its seven fresh compiler controls and 150 focused
tests pass; the linked gate note separates those results from earlier SMT runs.

[Unlink correspondence](../../../verification/docs/workstreams/unlink-correspondence-batch6.md) now checks
nine paired correct/incorrect head properties on identical valid fixtures.
The complete default allocation command admits 19 positive harnesses and rejects
10 exact negatives, accounting for 355 authored assertions and 85 required
covers. No incorrect UNLINK property was accepted. The resize failure control
now checks an actual callback count rather than an unchanged fixture flag.

The slab release research exposed a pinned-Kani **false-theorem discrepancy**:
byte-backed Slab plus typed Heap makes actual LINK accept an incorrect retained
head property contradicted by both native compilers. Typed/typed and byte/byte
comparisons behave correctly. The [six-case diagnostic](../../../verification/docs/workstreams/slab-release-batch6.md)
is explicitly `EXPERIMENTAL_UNQUALIFIED` and exports no producer ticket. Qualified
release fixtures state their byte/byte representation. This does not repair or
prove the verifier's general memory model; operation-specific UNLINK controls
address the admitted allocation path only. No SDK bug was confirmed by this
finding and no production code was changed to appease the model.

The [final Astra addendum](../reviews/astra-foundation-batch6-20261105.md) reviews
all ten proof scopes and repaired caller paths. The authenticated
[Opus 5.5 MAX follow-up](../reviews/opus-admission-final-batch6-20261105.md) is a
bounded source-only admission review at `b4c8df2b`, with no blocker in wiring
or context checks. Its three nonblocking format recommendations were reproduced
and repaired in both screens at
`1ddefde26c6118ca3410d5320b6475e936b1a84b`; 56 focused tests and all **436
combined tests** pass (15.487 and 220.638 seconds). Astra independently audited
that four-file patch and found no blocker. The larger final Fable attempt
timed out without a result and is not counted; its completed initial review
retains its original scope and identity. General diagnostic completeness,
compiler/verifier soundness and the physical ownership/VM frontiers remain open.

## Integration and operating rules

At most four workers run alongside the integrating agent, including nested and
external review processes. Each area owns its worktree and mutable outputs;
pinned installed tools remain immutable. No installs, shared-cache mutation,
assumed high-level algorithms or runtime ownership machinery are introduced.

Every contribution receives source review. Acceptance requires exact source
correspondence, freshly derived complete report populations, reachable valid
cases, designated negative controls and unchanged source/tool/configuration
identities. Separate models and unsuccessful wider attempts retain their bounds
and unqualified status. The shared Kani manifest preserves prior entries while
adding independently reviewed obligations; the facade refinement deliberately
updates only its two changed source pins and failure-control entry.

The initial combined regression run passed 354 tests at `ece9d4f1`, before the
acquisition and symbolic-I/O merges. Each later worker qualification has its
own recorded source identity. Those runs are not relabelled as final combined
source checks. The ten-contribution combined suite passes all **406 tests** in 202.430
seconds, started at `b713d6aa`; the only intervening main change is the
documentation-only `1ae0c406`. The full combined suite then passes **426 tests**
in 221.548 seconds at `572ffabe9ab07482c248019e7856aa4974a241d8`, including
the shared receipt/diagnostic repairs and allocator clean-checkout checks.
The final shared compiler/logical guards and allocator/acquisition delegation
are checked together at `b4c8df2b6d1b4e3cf0267574dd928359f82d945e`: all
**436 tests pass** in 216.809 seconds. The additional allocator/acquisition
mutation tests exercise LLVM, panic, ANSI and Cargo JSON diagnostic cases.
The later Opus format follow-up has its separate successful qualification above;
changes after that run are authored reports/documentation and cleanup.

The fresh shared core run at `f4c23a0af699f1dd6878d9fbcfcce6a0cc596cb9`
closes **180 reports/657 goals/2,615 leaves**, with all eleven core and seven
resource controls passing. The prior 2,613-leaf result retains its historical
identity; changed solver splitting adds no logical coverage. All 32 staged
source files and all 200 complete printed Why3 theory files match the earlier
baseline `385819cd53a5695c7a33831a96c9f98407c75120` byte-for-byte, with no
normalization. Twenty original-derived files and twenty-five goals remain
unproved. Later classifier-only replays at
`7fb7c8c0` accept all 43 actual report/log populations and reject all 301 fatal
mutations; they do not create fresh solver or sealed-receipt results at that
later HEAD. The linked gate note preserves exact scopes and reproduction.

Authored proofs, reusable tests and concise findings stay under `verification/`.
Generated output remains ignored and is removed after findings are preserved.
Cleanup requires exact roots, clean source/SDK, merged ancestry, free leases and
no process references; another process's state must never be removed.

All eighteen contribution, refinement, control and review worktrees and their
sixteen merged branches have been removed after clean source/SDK and
merged-ancestry checks, free-lock checks, and a full process-reference audit
(command lines, working directories, executables, maps and open files).
Their generated output and the integration owner's baseline, review and test
output were removed after these authored findings were committed. Installed
immutable tools and reusable caches remain. No batch worktree or owned
verification/review job remains.
