# Measured status — 17 October 2026

The [standalone screen](../../../archive/artifacts/2026-10-17-round2/compact-read/report.md)
passed independent numerical and provenance review and was
[shortlisted](../../../archive/artifacts/2026-10-17-round2/compact-read/decision.json).
It keeps the original single
inline cache entry: 505 of 892 method-body rows improve, 310 are unchanged and 77
regress; all 418 population-memory comparisons are unchanged. Map points improve
in 80 rows and remain unchanged in 24. It is now **accepted in the qualified
014045 combination**; the [qualification](../../../archive/artifacts/2026-10-17-round2/qualification/qualification.md)
and [final comparison](../../../archive/benchmarks/reports/bench-2026-10-17-014045-comparison.md) retain
the NodeStore scan residuals rather than claiming uniform improvement.

`README.md` and `candidate.json` are frozen author inputs. Their unmeasured status
describes the proposal checkpoint; this note records the later evidence.
