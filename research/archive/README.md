# Historical archive

Use [SDK documentation](https://github.com/Neutrinomic/cdk-rsx/blob/ca57c29142bb71a427f379d04dbde19eabb5be72/docs/README.md) and the
[orchestration guide](../../docs/rrt.md) for APIs and design, the
[benchmark catalog](../benchmarks/README.md) for selected recorded results, and
[experiments](../experiments/README.md) to find attempted ideas.

| Directory | Contains |
| --- | --- |
| [docs](docs/) | Superseded guides, preserving their former directory names |
| [benchmarks](benchmarks/README.md) | Older generated reports, raw measurements, manifests and benchmark snapshots |
| [artifacts](artifacts/) | Historical build and qualification evidence |
| [background](background/) | Earlier research and requirements no longer maintained as current guidance |
| [Retired API tooling](tools/2026-10-25-encoded-collection-api/README.md) | Original encoded collection-API inventory and shard tool source |
| [Retired authoring guides](docs/2026-10-25-obsolete-authoring-fixtures/README.md) | Exact original README-only fixture guides and source hashes |

This is the single archive. Experiment narratives stay in `research/experiments/`
even when their code was rejected. Do not use historical source snapshots as
current examples or retain old runtime code for compatibility.

Narrative links have been rebased where practical. Frozen source/input captures
and machine receipts retain their original bytes, paths and hashes; some refer to
removed worktrees or local outputs. Those paths are historical provenance, not
current entry points. [Recovery notes](../experiments/worktree-recovery/README.md)
retain unique material from removed worktrees.

The root `.ignore` keeps this archive and frozen source captures out of ordinary
`rg` searches. Use `rg --no-ignore research/archive` when investigating history.
