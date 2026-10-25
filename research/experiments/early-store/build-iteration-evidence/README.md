# Shared-path build evidence

`shared-path-canary.tar.gz` preserves the exact nine-run Cargo fingerprint
experiment described in [the build iteration note](../2026-10-18-build-iteration.md).
It includes the unchanged source, resolved dependency lockfile, runner, selected
cache/compiler environment receipts, timings and complete verbose Cargo logs.
`shared-path-canary.json` records the archive and individual file SHA-256 hashes.
The runner records the measured checkout locations; adjust its `main` path to
reproduce the experiment in another repository location. All runs use one
manifest and target directory, alternating only the shared-cache environment.

`contract-evaluation.tar.gz` preserves the complete Fourcans native release
comparison, exact root digests, graph tests, minimal source patch and the earlier
standalone SHA/prefix stress experiments. The source patch applies to06eddc35;
that revision differs from the frozen SDK265 source only in build tools/docs.
`contract-evaluation.json` records each file hash. The unrolled SHA source is a
rejected experiment, included for reproducibility. The subsequently adopted
fixed-rotation specialization is a separate change, described in
[the updated build note](../2026-10-18-build-iteration.md#fixed-rotations-and-smaller-dependency-adopted-subsequently).
The complete comparison archived here is one before/after run with a cold
baseline dependency population; use the separately recorded final application
intervals and the qualification limits in the note.
