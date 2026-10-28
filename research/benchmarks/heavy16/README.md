# Heavy16 evidence

The [benchmark catalog](../README.md) selects the latest recorded comparison.
Its report owns the numbers; current guides own the measurement method.

The [persistence-tooling guard](bench-2026-10-28-compatibility-tooling.md)
records unchanged instructions, heap fees, latency, calls and capacities for
the current build, alongside the separate populated upgrade qualification.
The [kernel preparation qualification](bench-2026-10-28-kernel-preparation.md)
records the selected Store and allocator changes, populated lifecycle checks,
and Hylix's instruction, latency and capacity gains alongside higher heap fees
and call counts. The
[SDK composition qualification](bench-2026-10-27-sdk-composition.md) retains its
unchanged controls. The
[previous crate cleanup](bench-2026-10-27-sdk-cleanup.md) retains its controls. The
[Takt authoring qualification](bench-2026-10-27-takt-ux.md) preserves its
separate controls and compiler-UX checks. The
[capability and recovery qualification](bench-2026-10-27-parity.md) retains the
earlier lifecycle coverage and its separate latency tradeoffs. The
[hash transition](bench-2026-10-26-hash-transition.md) retains the earlier
per-family controls and heap-only qualification. The
[Showtime qualification](bench-2026-10-24-showtime.md) retains its separate
SDK integration and companion lifecycle probes. Its
[portable receipt index](../../experiments/2026-10-24-showtime-qualification/evidence/index.json)
maps unchanged selected JSON copies to their original local evidence paths.
The benchmark catalog retains the separate recorded Hylix qualification.

- `results/`: new complete runs from the maintained harnesses.
- `evidence/`: compact, hash-preserved qualification receipts needed by selected
  reports. Each capture index maps original paths to preserved files.
- [Experiment history](../../experiments/README.md): alternatives, decisions,
  failed runs and qualifications of older revisions.

The preserved receipts are exact copies, with their embedded historical
paths unchanged. They are not a complete raw trace archive or independently
replayable build package. The original selected raw captures remain local;
reproducing a run requires the recorded source, toolchain, server and harness.
