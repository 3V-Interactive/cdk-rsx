# Heavy16 evidence

The [benchmark catalog](../README.md) selects the latest recorded comparison.
Its report owns the numbers; current guides own the measurement method.

The [Showtime qualification](bench-2026-10-24-showtime.md) records the latest
Nyxus RRT wasm64 main-image comparison and companion lifecycle probes. Its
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
