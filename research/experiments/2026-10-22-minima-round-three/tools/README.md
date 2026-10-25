# Archived scoped tools

These are byte-exact source snapshots, not automatically relocation-ready
commands. Their original result/worktree paths and input hash assumptions remain
visible. Complete raw/source/debug inputs referenced by the tools stay local;
the compact copy does not make full replay or symbolization portable.

- `review-engine.py`: source/native-receipt checks for the frozen engine candidate.
- `paper-origins.py`: bounded original paper source-origin analysis.
- `author-paper-result-review.py`: matched saved paper result/metric review.
- `author-native-invocation.sh`: archived author lease/environment/test command;
  it was not executed while preparing this research ledger.

Use the final packet's integrity verifier for its retained-member scope. Do not
run an archived script against rewritten paths and present that as unchanged
original audit replay, or overwrite frozen evidence while experimenting.

[Final report renderer](final/render-report.py), [comparison](final/compare-round.py),
[artifact builder](final/build-cohort.py), [four-suite runner](final/run-cohort.py),
[packet builder](final/pack-evidence.py) and [stored-byte verifier](final/verify-evidence.py)
retain the operator commands. These dated tools reference the pinned local
study paths; the compact packet does not supply a complete offline environment.
