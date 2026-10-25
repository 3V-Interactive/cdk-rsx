# Intermediate Main `f8c8d2fa`

This is the completed intermediate cohort before the selected allocator
no-growth fast path. It is historical evidence, not the current result.

- [Write comparison](writes/comparison.json) and [every write pipeline](writes/functions.csv): 127 lower, 29 higher instruction costs.
- [Existing 426-case comparison](existing426/coverage.md): 34 lower, 367 equal, 25 higher; ordinary controls and heap fees unchanged.
- [Frozen inventory](freeze.json) pins the original copied files.

`README.md`, `write-report.md` and `render.py` are byte-preserved snapshots from
their original locations. Their relative links and rendering paths retain that
original context; use this index for navigation. The
[selected study](../../README.md) owns the current result and the reason for the
later shared allocator change.
