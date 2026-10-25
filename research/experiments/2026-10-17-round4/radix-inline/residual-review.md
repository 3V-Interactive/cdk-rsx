# Inline Radix auxiliary-corpus residuals

The three stable-memory regressions in standalone run `2026-10-17-035719` are
real measured tradeoffs, with equivalent requests and exact results. They query
a separately attached, fixed 32-key text/binary corpus. The size column names the
surrounding numeric main-map population; these are not ranges over 100000 keys.

The read-only [audit receipt](residual-audit.json) reconstructs the expected
unsigned-byte prefix/range results independently from each saved preparation.
All 72 relevant samples (54 control, 18 candidate) have identical preparation,
requests and complete outputs for each operation, with 26/20/15 returned pairs.
The source manifests differ only in the Radix implementation and its new native
test. Canister fixture, protocol, runner and BTreeMap oracle hashes match exactly.
The harness restores a populated snapshot before each case, prepares the corpus
outside timing, then checks the entire returned output after the timed call.
There is no observed correctness or oracle-equivalence issue.

| Operation | Returned pairs | Stable control 100k | Stable inline 10k | Stable inline 100k | 100k change |
| --- | ---: | ---: | ---: | ---: | ---: |
| `corpus32_prefix_branching` | 26 | 532090 | 513340 | 593322 | +11.51% |
| `corpus32_prefix_continuation` | 20 | 498308 | 484079 | 564061 | +13.20% |
| `corpus32_range` | 15 | 440194 | 429477 | 509468 | +15.74% |

These are whole-body instructions. Stable control values are identical at 10k and
100k. In the candidate, moving from 10k to 100k adds exactly 79982 instructions to
both prefix cases and 79991 to range; the same increments occur in the inner
counter. Retained-memory values remain identical between those population sizes
and improve by 2.82%, 2.32% and 2.02% respectively. All three stable cases improve
at the 100- and 10000-record surrounding populations.

The leading mechanism is placement-sensitive IC access cost, rather than more
logical traversal. The inline patch does not change radix topology, child
selection, range bounds or cursor traversal. Removing scalar value slots changes
subsequent node/prefix allocation addresses and packing despite unchanged node
sizes; the auxiliary corpus is allocated after populating the main map. The
approximately 80k step is consistent with one additional region-scale access
charge. As the IC research reviewer cautions, these counters alone do not identify
whether source-page overlap, destination/scratch access history or another
placement-dependent access accounts for it. No ordered address trace was run;
this is an explanation supported by the pattern, not an exact charge attribution.

The standalone candidate has one trial against the three-trial control. Keep the
regressions disclosed and judge the final composition with its matched repeated
suite. In particular, the separately proposed bound-access cache removes an
upstream module payload read and can change stable first-read/overlap history;
standalone percentage changes should not be added together or assumed to persist.
No candidate or benchmark source was changed during this review.
