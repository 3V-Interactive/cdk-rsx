# Structural controls: baseline review and scouts

The initial fixture commit is Newstack `4c49aaf1cc5514f4b70795616f1573dd93f0c92e`,
SDK `51f050bae1ea43114c95bd21010355bf67163220`. Its source is preserved in the
`playground/ashroot-overhead-20261103/baseline` worktree. These diagnostics do
not qualify its complete API matrix.

Native corpus checks passed every applicable Ashroot ordinary case on Nyxus,
Hylix and Minima. Both direct layouts exposed a fixture error: plain `remove`
returned SetNull effect counts instead of the public alias's deleted-only
result. The actual state changes were correct. Original failed receipts remain;
the Nyxus diagnostic excluding only that known case is explicitly incomplete.
An attempted singleton diagnostic was invalid because the harness requires a
substantial corpus; its invalidity is recorded with its retained output.

Counters also exposed shared implementation costs that cannot be called
unavoidable structure work. The corrected controls retain Minima directory
entries, avoid workspace loans for provider-only operations, hold a table state
once for nonforeign batches, and bulk-clear tables with no possible incoming
relationship. Unique names use a map, and equality seeks avoid redundant bound
comparisons. Versioned recipes capture projection/storage/source-row helpers;
target-only owning and value helpers have separate files and V2 recipes.

The corrected case corpus is
`0cc2fc174be1c0650756bd61a393f9bc59573b59d697e9fe863f316aacc8d267`.
Prepared components run in every compiled image but remain a separate category
from integrity-preserving APIs. This permits a same-image comparison with a
common startup envelope. The previous corpus hash and role classification are
retained in the maintained corpus metadata. A native oracle hash bug omitted
the owning payload length; it was fixed before this initial fixture commit.

## Initial IC scouts

The frozen checked image passed independently verified selected cases on the
pinned PocketIC 16.1.0 binary. One initial server startup failed due to inherited
host loader variables; subsequent Node runs clear `LD_LIBRARY_PATH` and
`LD_PRELOAD`. That startup failure performed no application measurement.

These are exploratory results from the initial source, not the final complete
overhead report. Every instruction number includes its page charges.

| Nyxus case | Population | Ashroot | Selected direct control |
| --- | ---: | ---: | ---: |
| Four-index insert | 32 | 841,049 | 839,554, split full integrity control |
| Four-index insert | 1,024 | 1,163,818 | 1,161,985, split full integrity control |
| Leaf remove with effects | 32 | 519,433 | 428,179, split full integrity control |
| Leaf remove with effects | 1,024 | 1,162,976 | 1,071,474, split full integrity control |

Within the **same checked image**, the prepared primary-plus-four-set insert
at 32 rows cost 839,193 instructions versus 841,049 through Ashroot. Both had
800,000 included page instructions and the same page ranges. The 1,856 gap
includes validation, coordination and the repeated primary search; it is not
an across-the-board percentage. Native counters independently show 71 versus
49 ID comparisons at 1,024 rows for Ashroot versus direct/composed insertion.
The four-index removal comparison is 53 versus 31 ID comparisons.

The scout paths are `tests/tmp/ashroot-overhead-scout-02` (same-image components)
and `tests/tmp/ashroot-overhead-scout-03` (selected full controls). Their copied
matrix files, custom subset case files, manifests, snapshots and raw traces
remain separate from the maintained full corpus. API/frame counter intervals
can include memory/system charges incurred inside the interval; they are not
pure CPU operation counters. Finished traces remain authoritative.

These measurements justify reviewing safe entry fusion and a statically
unreferenced single-row deletion path. Product code remains unchanged during
this control qualification phase. Further SDK primitive gaps, such as Hylix
key iterators decoding values and Minima removal decoding a discarded return
value, remain explicit gaps rather than an asserted theoretical optimum.
