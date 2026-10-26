# Crypto R11: singles, bulk operations and interoperability

The [round report](../../benchmarks/2026-10-26-crypto-r11.md) and
[JSON comparison](../../benchmarks/2026-10-26-crypto-r11.json) are the current
selection. Sources build from `f6d0b9ae`; the SDK/compiler/pricing and wire/crypto
contracts are unchanged. No prior-call signer-key or result cache contributes.

- [Source and emitted-code review](source-review.md) preserves the two rejected
  X return-staging forms and the final guarded vector-write correction.
- [Independent single-call measurement review](single-measurement-review.md)
  checks every request, signature, verdict, counter and whole-call statistic.
- [Frozen handoff](qualification/handoff.json) and
  [final compiled-input verification](qualification/runtime-final-verification.json)
  identify the selected artifact and unchanged SDK/runtime source.
- [Final qualification](qualification/qualification.json) and
  [matched baseline](qualification/baseline-qualification.json) pin exact
  outputs, complete trace ledgers, primers, controls and closed servers.
- [Evidence inventory](evidence/files.json) pins native receipts, compiled
  erasure facts, independent random fixtures and exported-byte comparisons.
- [Initial notes](attempts.md) retain the G8/G12 nomination comparison.
- [Interop runner](../../../bench/interop-README.md) documents the laboratory
  endpoints and live independent producers/checkers.

The default individual verifier selects G8 for lower single-call page admission;
G12 remains a measured compile-time window diagnostic. Fixed32 challenges retain
exact tagged-SHA256 semantics. Bulk verification keeps full-field weights and
complete fallback. X inlining was eligible only after actual Wasm inspection
proved the newly introduced secret return temporaries gone; source guards alone
were insufficient evidence.

Frozen artifact inputs predate final documentation and host navigation updates.
Qualification records final compiled-source verification separately. Binary
artifacts and full transient traces stay local; compact source/proof/results
are retained here. Reproduction uses the pinned compiler/PocketIC and the
explicit source/result paths recorded by the audit.
