# Audit evidence and cohort disposition

The selected source is **Minima-only**, with original SDK/Store behavior restored.
`minima-only-trial-comparison.md` is the current selected trial comparison.
The 15-artifact trial audit is complete and passing as an evidence audit;
passing an audit does not accept every experimental candidate.

- `accepted-cohort-summary.md`: final accepted paper/core/sketch scope, counts,
  limitations and source disposition.
- `selected-minima-only-paper-audit.json`: 1,024 primary, 26 profile and 32 IO
  diagnostic replies; 91 traces / 1,083 committed executions; nine lifecycle
  stages. All source/artifact/session pins and shutdown checks pass.
- `selected-minima-only-core-audit.json`: 5,056 saved primary and 34 profile
  replies; 193 traces / 5,122 committed executions; five lifecycle stages.
- `selected-minima-only-sketches-audit.json`: 4,800 primary and 18 profile
  replies; 168 traces / 4,818 committed executions; four lifecycle stages.
  Independent Count-Min matrices and mutation/membership predicates pass.
- `selected-paper-source-and-io-audit.json`: trial/full-paper source mapping,
  exact primary reply/metric equality and historical IO diagnostic comparison.
- `accepted-source-current-audit.json`: current main matches the union of all
  qualified project inputs except the separately recorded package README
  clarification. No Rust, Cargo, tool or host input changed after qualification.
- `trial-audit-summary.json` and `trial-comparison.md`: all 15 matched trials.
- `minima-only-trial-comparison.md`: selected trial examples and fee split.
- `rejected-main-core-audit.json`: independent complete replay of the earlier
  shared-SDK experiment, 5,056 primary and 34 profile replies, 193 traces / 5,122
  committed executions. Correctness passed, but the cohort was rejected by Heavy.
- `rejected-main-paper-partial-audit.json`: checked 1,024 primary and 26 profile
  replies, 59 traces / 1,051 committed executions. Full run failed at the IO
  upgrade; no later lifecycle or diagnostic acceptance is claimed.
- `io-companion-admission-diagnosis.md`: correct compiler-class rejection caused
  by unlike debug/remap build flags. Admission was not weakened.
- `control-placement-comparison.md`, `cached-inline-comparison.md`,
  `main-inline-comparison.md` and their selection receipts are historical
  experimental comparisons. Their phase-local recommendations were superseded
  when the shared SDK changes failed Heavy qualification.
- `graph-fixture-review.md` and `final-main-source-audit.json` capture the former
  experimental main snapshot. Their source hash statements apply at their saved
  timestamp, before the shared SDK rollback; they are not current main pins.

The three selected cohort audits pass independently. Their total is 10,880 saved
primary replies, 78 profile replies and 32 IO diagnostic replies across 452 raw
traces / 11,023 committed executions, plus 18 lifecycle stages. Core's additional
32 no-op executions have no saved business replies; paper has one setup capture.

The qualified artifacts retain their exact source archives. The later
`ver1/crates/cdk-rsx-collections-minima/README.md` correction removes the claim
that caller scratch must be aligned and states that stable source nodes remain
aligned. It is a documentation-only input delta, not a requalification or a
claim that the old manifests verify against the edited README. Independent
details are in `accepted-source-current-audit.json`; the operator's record is
`../workspace/final-gates/post-qualification-docs-delta.json`.

Ended-session copied PocketIC binaries were reclaimed by the workspace operator
after explicit parent authorization and per-file hash/receipt/shutdown checks.
The canonical pinned binary remains at `/home/devbox/.local/bin/pocket-ic`.
All trace, source, artifact and shutdown receipts remain. Reclamation evidence is
`../workspace/final-gates/ended-session-reclaim-record.json`; earlier audits
verified the copied binary bytes before reclamation.
