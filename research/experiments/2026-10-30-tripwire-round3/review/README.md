# Independent review evidence

This reviewer reads frozen source/artifact/trace evidence and writes only this
directory. No Cargo, canister operation, server action or benchmark was run here.

- [Control costs and bounded profiling method](2026-10-30-control-costs-and-profile.md)
- [Independent selected control audit](control-raw-audit.json)
- [Fresh control audit](fresh-control-raw-audit.json) and [exact workload/cost repeat](fresh-control-matched-comparison.json)
- [Bounded profile findings and next targets](2026-10-30-bounded-profile-findings.md)
- [Successful paired capture audit](control-profile-pair4-audit.json), [flat ranks](control-profile-on4-flat.json) and [exact bulk-operator proofs](control-profile-on4-bulk-proofs.json)
- [Preserved insufficient-budget capture](control-profile-pair3-audit.json)
- [Codegen rejection](2026-10-30-codegen-result.md), [source review](codegen-source-review.json), [canonical audit](codegen-canonical-review.json), [WABT proof](codegen-command-encoder-static-review.json), [raw audit](codegen-raw-audit.json) and [matched comparison](codegen-matched-comparison.json)
- [Receive acceptance result](2026-10-30-receive-result.md), [source review](receive-source-review.json), [canonical audit](receive-canonical-review.json), [compiled iterator decomposition](receive-iteration-static-review.json), [raw audit](receive-raw-audit.json) and [matched comparison](receive-matched-comparison.json)
- [Initial streaming rejection](2026-10-30-streaming-result.md), [source/native review](streaming-source-review.json), [canonical audit](streaming-canonical-review.json), [Wasm shared-path proof](streaming-wasm-review.json), [raw audit](streaming-raw-audit.json) and [matched comparison](streaming-matched-comparison.json)
- [Boxed streaming rejection](2026-10-30-streaming-flat-result.md), [source/native review](streaming-flat-source-review.json), [canonical audit](streaming-flat-canonical-review.json), [deployed allocation/stack proof](streaming-flat-wasm-review.json), [raw audit](streaming-flat-raw-audit.json) and [matched comparison](streaming-flat-matched-comparison.json)
- [Detached publication acceptance](2026-10-30-state-copy-result.md), [source review](state-copy-source-review.json), [canonical audit](state-copy-canonical-review.json), [compiled copy proof](state-copy-and-flat-static-review.json), [raw audit](state-copy-raw-audit.json) and [matched comparison](state-copy-matched-comparison.json)
- [Local exact catalog equivalence probe](compiled-catalog-repeat-probe.json)
- [Receive + detached-publication union source proof](combined-source-review.json), [canonical audit](combined-canonical-review.json), [compiled helpers](combined-static-review.json) and [catalog review against the accepted base](combined-catalog-review.json)
- [Selected union acceptance](2026-10-30-combined-result.md), [complete raw audit](combined-raw-audit.json), [fresh-control comparison](combined-matched-comparison.json), [accepted-receive comparison](combined-vs-receive-comparison.json) and [actual qualification receipt/source review](final-qualification-review.json)
- [Final benchmark report factual and table/link signoff](final-report-review.json)
- [Time reuse research](2026-10-30-time-reuse-research.md) and [exact local source hashes](time-reuse-source-proofs.json)
- [Common-route encoding research](2026-10-30-common-route-research.md)

The source-review status does not substitute for native, canonical, recovery or
complete Heavy16 qualification. Truncated origin/stack details remain explicit.
Runtime generation and encoding variants are evaluated independently; codegen's
rejection does not reject its isolated scalar-offset API prerequisite.
