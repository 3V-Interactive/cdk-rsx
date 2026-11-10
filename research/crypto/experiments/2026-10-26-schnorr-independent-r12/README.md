# Independent Schnorr optimization — R12

Base: `21a7c930`. The [selected report](../../benchmarks/2026-10-26-schnorr-independent-r12.md)
and JSON costs contain
before/after instruction tables. This directory preserves why candidates were
selected or rejected; the report owns current conclusions.

Selected: scalar shared-denominator Q preparation plus four-lane independent
SIMD equations, with denser sixteen-record scheduling for larger cohorts.
Every record retains its exact verdict and all supplied hint checks. SDK,
compiler, pricing and secret arithmetic remain unchanged. Forced inlining lost
on actual single calls and was removed. Old scalar code is noncompiled
[research evidence](../schnorr-native-fresh-control/README.md), not a runtime adapter.

- Baseline profiles, hot functions
  and entry counts identify multiplication,
  squaring and normalization costs.
- [Global-Z proof](source/global-z-proof.md), [source review](source/review-followup-source.md),
  [compiled review](source/dense-emitted-review.md) and its
  machine receipt cover the selected paths.
- Build, native tests,
  compiled inputs,
  target workspace and
  boundary comparison pin qualification.
- Final IC audit, comparisons
  and frozen handoff pin errors, controls,
  actual separate-call samples, profiles, interop and server closure.
- Frozen corpora preserve primary, capacity
  and random interoperability inputs as lossless gzip files. Decompress the
  chosen JSON file for the runners' `--corpus` argument.
- Rejected inline summary retains the regression.
- R11 archive, older archives
  and cache cleanup record lossless artifact packing
  or disposable-cache removal. Raw archives remain in ignored temporary storage;
  source/results and compact review evidence are preserved here.

The baseline profile, initial proposals and intermediate receipts are frozen
historical evidence. A statement that a gate was pending in those notes describes
that candidate's stage; the selected report and final qualification own its result.
