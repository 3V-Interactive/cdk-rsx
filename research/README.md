# Research notes and reports

For the implemented system, start with the
[SDK documentation](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/docs/README.md) and Newstack's
[orchestration guide](../docs/rrt.md).
Research records what we investigated; an experiment's API or conclusion may have
been superseded.

| Looking for | Go to |
| --- | --- |
| Latest recorded results and their measurement scope | [Benchmarks](benchmarks/README.md) |
| Designs, profiles, simulations and attempted optimizations | [Experiments](experiments/README.md) |
| Superseded guides and older written reports | [Archive](archive/README.md) |
| Changes and notes recovered from removed worktrees | [Worktree recovery](experiments/worktree-recovery/README.md) |
| Compute and memory design note | [Game of compute and memory](game_of_compute_and_memory.md) |

Keep experiment narratives, including unsuccessful attempts, in `experiments/`.
Keep source identities, method, findings and useful summary tables in Markdown.
Generated results, traces, receipts, binaries, source snapshots and archives are
not versioned. Write run output to ignored `tmp/` or `playground/` directories
and remove it after use. Keep reusable benchmark code and genuine test fixtures
with their benchmarks or tests. Do not copy performance totals into current guides.

Historical reports describe their recorded revisions. Their old paths and hashes
do not imply that raw files or checkouts are available. Reproduce measurements
with fresh local runs; use current documentation for new applications.
