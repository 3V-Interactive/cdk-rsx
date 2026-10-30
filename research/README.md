# Research and evidence

For the implemented system, start with the
[SDK documentation](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/docs/README.md) and Newstack's
[orchestration guide](../docs/rrt.md).
Research records what we investigated; an experiment's API or conclusion may have
been superseded.

| Looking for | Go to |
| --- | --- |
| Latest recorded results and their measurement scope | [Benchmarks](benchmarks/README.md) |
| Designs, profiles, simulations and attempted optimizations | [Experiments](experiments/README.md) |
| Superseded guides, older reports and frozen evidence | [Archive](archive/README.md) |
| Changes and notes recovered from removed worktrees | [Worktree recovery](experiments/worktree-recovery/README.md) |
| Compute and memory design note | [Game of compute and memory](game_of_compute_and_memory.md) |

Keep experiment narratives, including unsuccessful attempts, in `experiments/`.
Put new run output in `benchmarks/<suite>/`; link its source identity and audit
from the experiment that made the decision. Move superseded results into the
single archive. Do not copy performance totals into current guides.

Historical receipts preserve original paths and hashes. A removed worktree path
is provenance, not a promise of a currently runnable checkout. Frozen source
snapshots describe their recorded revision; use current docs for new applications.
