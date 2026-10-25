# Store implementation and qualification

Complete against baseline `28a1d8d`, Store format 10. Start with the
[implementation and results](../2026-10-17-collection-notes/2026-10-17-store-next.md),
[qualification packet](../../archive/artifacts/2026-10-17-store-next/qualification.json)
and [full matched comparison](../../archive/benchmarks/reports/bench-2026-10-17-225442-comparison.md).
The [earlier hypothesis review](../2026-10-17-collection-notes/2026-10-17-possible-bugs-verification.md)
is the pre-change investigation, not proof of these fixes.

Five independent worktree lanes investigated Principal capabilities, upgrade
progress/traversal, raw lifetimes, metadata/Map geometry and IC limits. The
coordinator integrated selected implementations and retained independent source,
full-suite and IC reviews. All five worktrees were removed after preserving
required evidence. `run.json` records decisions, source boundaries and retries.

The selected path streams frozen Map sources, reads located values directly,
batches continuation publication and uses ordinary target insertion. Installation
turns handle 128 items with an oversized-first-item progress rule; staged budgets
remain strict. Principal exposes its object width without changing direct Map
packing. Descriptor initialization avoids cache churn. Raw callback conflicts and
immortal-anchor disposal are fixed. Production has no sorted target builder,
extra normal-call scan, rollback journal or compatibility implementation.

| Lane | Record |
| --- | --- |
| Principal | [Capabilities and measured/rejected profiles](principal/report.md) |
| Upgrades | [Selected path and rejected builders](upgrade/report.md), [consuming proposal](upgrade/consuming-design.md) |
| Lifetimes | [Callback/anchor probes](lifetimes/README.md), [build diagnostic](lifetimes/constructor-diagnostic.md) |
| Metadata | [Cache experiment](metadata/cache-report.md), [source review](metadata/final-stream-review.md), [performance/interface review](metadata/combined-performance-review.md) |
| IC | [Large migration, limits and boundaries](ic-migration/README.md), [final summary](ic-migration/final-summary.json) |

Final native/static checks, thirty fresh correctness Wasms and the complete
8,820-sample thirteen-family benchmark pass. All available ordinary-operation
instruction and committed-memory measurements are equal or lower, including
individual message steps. Separate IC tests check scalar/large-payload operations
after conversion, a 128 MiB logical migration, late rollback, default-config
stable installation and independent oversized Stack entries. These results do
not qualify maximum capacity or arbitrary future graphs.

Bulk builders and Principal/Map geometry experiments failed broader operation
gates. Their source and measurements remain research, without production knobs.
The research-builder freshness issue and two qualification-wrapper failures stay
explicitly preserved alongside corrected final proofs. Source byte guards alone
do not prove an old Cargo artifact was recompiled.

[`compare.py`](compare.py) reuses the reviewed suite loader and matched comparison,
checks fixture/runtime/flag controls and retains every residual. Its self-check
is tool validation. Migration fixtures use the existing typed Rust PocketIC
client; [application testing](../../archive/docs/ver1/docs/testing.md) also describes pic-js.
No new transport/client framework was introduced.

Generated binaries, caches and packaged snapshots stay local and ignored.
Versioned hashes, interfaces, sources and receipts identify them; compressed logs
preserve original bytes. Rebuild artifacts before artifact-level verification
from a fresh clone.
