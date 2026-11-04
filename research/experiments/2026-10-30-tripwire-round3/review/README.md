# Independent review evidence

This reviewer reads frozen source/artifact/trace evidence and writes only this
directory. No Cargo, canister operation, server action or benchmark was run here.

- [Control costs and bounded profiling method](2026-10-30-control-costs-and-profile.md)
- Independent selected control audit
- Fresh control audit and exact workload/cost repeat
- [Bounded profile findings and next targets](2026-10-30-bounded-profile-findings.md)
- Successful paired capture audit, flat ranks and exact bulk-operator proofs
- Preserved insufficient-budget capture
- [Codegen rejection](2026-10-30-codegen-result.md), source review, canonical audit, WABT proof, raw audit and matched comparison
- [Receive acceptance result](2026-10-30-receive-result.md), source review, canonical audit, compiled iterator decomposition, raw audit and matched comparison
- [Initial streaming rejection](2026-10-30-streaming-result.md), source/native review, canonical audit, Wasm shared-path proof, raw audit and matched comparison
- [Boxed streaming rejection](2026-10-30-streaming-flat-result.md), source/native review, canonical audit, deployed allocation/stack proof, raw audit and matched comparison
- [Detached publication acceptance](2026-10-30-state-copy-result.md), source review, canonical audit, compiled copy proof, raw audit and matched comparison
- Local exact catalog equivalence probe
- Receive + detached-publication union source proof, canonical audit, compiled helpers and catalog review against the accepted base
- [Selected union acceptance](2026-10-30-combined-result.md), complete raw audit, fresh-control comparison, accepted-receive comparison and actual qualification receipt/source review
- Final benchmark report factual and table/link signoff
- [Time reuse research](2026-10-30-time-reuse-research.md) and exact local source hashes
- [Common-route encoding research](2026-10-30-common-route-research.md)

The source-review status does not substitute for native, canonical, recovery or
complete Heavy16 qualification. Truncated origin/stack details remain explicit.
Runtime generation and encoding variants are evaluated independently; codegen's
rejection does not reject its isolated scalar-offset API prerequisite.
