# Historical archive

Use [SDK documentation](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/docs/README.md) and the
[orchestration guide](../../docs/rrt.md) for APIs and design, the
[benchmark catalog](../benchmarks/README.md) for selected recorded results, and
[experiments](../experiments/README.md) to find attempted ideas.

| Directory | Contains |
| --- | --- |
| [docs](docs/) | Superseded guides, preserving their former directory names |
| [benchmarks](benchmarks/README.md) | Older written benchmark reports and workload descriptions |
| [background](background/) | Earlier research and requirements no longer maintained as current guidance |
| [Retired API tooling](tools/2026-10-25-encoded-collection-api/README.md) | Original encoded collection-API inventory and shard tool source |
| [Retired authoring guides](docs/2026-10-25-obsolete-authoring-fixtures/README.md) | Exact original README-only fixture guides and source hashes |

This is the single archive. Experiment narratives stay in `research/experiments/`
even when their code was rejected. Do not use historical source snapshots as
current examples or retain old runtime code for compatibility.

Raw results, machine receipts, source snapshots and binary archives are no
longer versioned. Old paths and hashes in these reports describe historical
runs. [Recovery notes](../experiments/worktree-recovery/README.md) retain written
findings from removed worktrees.

The root `.ignore` keeps this historical archive out of ordinary
`rg` searches. Use `rg --no-ignore research/archive` when investigating history.
