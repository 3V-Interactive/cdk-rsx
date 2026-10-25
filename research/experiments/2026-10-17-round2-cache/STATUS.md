# Measured status — 17 October 2026

**Inline-four was rejected.** The [reviewed screen](../../archive/artifacts/2026-10-17-round2/inline-four/report.md)
and [decision](../../archive/artifacts/2026-10-17-round2/inline-four/decision.json) record
657 body regressions among 892 cases and regressions in all 104 Map point bodies,
despite many inner-operation improvements. Surrounding scope cost outweighed
those gains; the measurements do not establish stack initialization as the cause.
The candidate is excluded from production and from the separate Compact Read screen.

`README.md` and `candidate.json` are frozen author inputs. Their pending wording
describes the proposal checkpoint; this note records the later disposition.
The independent [Compact Read status](compact-read/STATUS.md) is tracked separately.
