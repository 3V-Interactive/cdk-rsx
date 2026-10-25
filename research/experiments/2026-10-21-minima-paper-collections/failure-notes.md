# Preparation and qualification friction

This record preserves failures without treating them as library performance or
final qualification. Original logs and exact sources remain packet inputs.

- Owner native notes retain sparse-worktree registration and metadata setup
  problems, the initial source-layout/document-link checks, finite builder-work
  rejection, and geometry checks that required compilation rather than merely
  Cargo check. The range workstream's `setup-failures.txt` and commands remain
  selected notes. These are distinct from passing final native coverage.
- The integrated native fixture initially used an iteration ceiling of 256;
  raising that fixture ceiling to 1,024 allowed its bounded multi-call flow to
  complete. Per-call work bounds and library algorithms were unchanged. This
  was fixture progress admission, not an observed library failure.
- `smoke-v1` passes actual install and one 32-record seed capture on the normal
  artifact. It is a bounded partial diagnostic, not the complete matrix or
  lifecycle gate. Its shutdown/session receipts and original driver are kept.
- Full attempt `ic-v1` stops before timed workload, profiles or lifecycle. The
  host submits gzip-compressed Wasm but compares the returned installed hash
  with the raw prepared-Wasm hash. The reported values differ; no engine result
  or performance conclusion follows. The host-only correction submits the raw
  prepared bytes and retains the raw artifact identity check. All three guest
  artifacts remain unchanged.
- Full attempt `ic-v2` passes that installed-module check and retains 32 timed
  rows with 1,024 replies. It then stops while validating full profile details:
  QSketch's call-stack observation reaches its 16,384-entry cap. Its cost ledger
  and page detail are complete; stack truncation is a separate detail limit.
  Five prior profile/control pairs are accepted and saved, but the diagnostic
  and lifecycle gates have not completed. Those raw rows and profiles remain a
  partial diagnostic; they do not constitute a complete performance or lifecycle
  pass. The next host-only policy keeps the same expensive operation, requires
  a reconciled complete cost ledger and reports capped stack detail explicitly.

Each failed host's exact eleven source files are preserved in
`evidence/failed-host-ic-v1.source-archive.json.gz` and
`evidence/failed-host-ic-v2.source-archive.json.gz`, matched against the run's
`sources.json`. Committed hosts `5d3c3a59` and `a29f7066` supply original bytes
where live files changed. The publication plan labels these attempts
partial/failed; a corrected full run must pass its own complete independent gate.
