# Round 7: ordinary sequence cursor windows

Accepted against `cf3cede` after the [combined qualification](2026-10-17-round7.md).
The standalone wasm64/PocketIC screen below retains its own source boundary.
This is an internal cursor change for
Deque, HistoryRing and AppendLog; formats and the scoped/module/root API do not
change.

Ordinary `next` previously requested a separate slot lend per value. The candidate
copies the current live chunk suffix into an owned byte window and decodes only
the requested entry. It applies to ordinary `for`, `take` and `try_fold`, without
specializing fold or calling user code under a Store borrow.

- The window allocates lazily, only on the first nonzero-width step. Its requested
  capacity is `min(remaining, 32) * slot_width`: at most 2,304 bytes for bounded
  variable inline values, 256 bytes for `u64`, or 512 bytes for external descriptors.
  `reserve_exact` avoids geometric overreservation; the allocator may grant more
  capacity, so these are logical byte-window bounds, not a portable heap-peak claim.
  It keeps its high-water length across chunks, so each fill copies only the live
  suffix without repeatedly zeroing the same buffer. No whole-collection buffer.
- Prefetch copies bytes, without decoding later values, retaining references or
  fetching external payloads. External payload identity/length checks remain on
  the requested element. Zero-width values decode once per requested step.
- Raw and update-scoped cursors still admit identity/schema/owner and revision
  before using cached bytes; immutable queries retain their existing admission
  proof. Exhausted raw cursors still check revision; scoped iterators still fuse.
- Pages keep their existing exact selected-slot run reads. Any nonempty page
  invalidates the byte window before advancing, including when a later chunk's
  decode fails. Zero-length pages neither advance nor invalidate it.

The tradeoff is copying neighboring live slot bytes and allocating a small
buffer on the first step. Short-prefix controls are required alongside full
traversal results; wider codec profiles are not inferred from `u64` measurements.

## Qualification

Focused tests extend `sequence_windows` and `scoped_sequences`: lending/copying
backends in both placements; all chunk offsets; mixed step/page/zero-page calls;
zero-width, variable-inline and external codecs; lazy decode failures and
partial-page recovery; reference retirement after prefetch; and ordinary folds
that update unrelated state, stop early, or mutate their source.

The [recorded native gate](../../archive/artifacts/2026-10-17-round7/sequences/native-execution.json)
passed all 57 tests across ten targets. Independent cursor/lifetime review and IC
review passed the frozen source
`010b3621ab6ac68110c20aea6bdd87fc92c6f5bfc39c1b162939f648197bae78`.

The actual wasm64/PocketIC [111948 screen](../../archive/benchmarks/results/2026-10-17-111948)
covered all 588 cases for these three collections at 100, 10,000 and 100,000
entries in both placements. It is exploratory: one candidate trial versus the
three archived baseline trials, not a repetition-qualified result. The
[strict comparison](../../archive/artifacts/2026-10-17-round7/sequences/comparison/summary.json)
records 198 improvements, 264 ties and 126 regressions for both instruction
counters. At 100,000 entries:

| Operation | Retained body instructions | Stable body instructions |
| --- | --- | --- |
| Full ordinary iteration | 51.70–51.80M → 21.89M (−57.66–57.75%) | 61.73–61.83M → 21.34M (−65.43–65.49%) |
| Full ordinary `try_fold` | 50.60–50.70M → 20.69M (−59.11–59.20%) | 60.63–60.73M → 20.14M (−66.78–66.84%) |
| First 32 entries | −6.69–6.72% | −5.59–5.61% |

The worst absolute regression is +202 body/inner instructions; the worst relative
body regression is +200 (+0.208%) for Deque's empty end page at size 100. That
case's inner-loop increase is 1.743%. These small page/setup increases are
consistent with the larger transient cursor even when no byte window is filled.
All 35,280 recorded operation-memory fields tie.
Those retained/statistical counters do not measure temporary Rust heap peaks.

The screen uses `u64` values. Wider/variable/reference profiles have native
correctness and bounded-traffic coverage, not measured IC performance claims.
The [actual short-prefix companion](../../archive/artifacts/2026-10-17-round7/sequences-prefix/summary.json)
passed on the frozen baseline and candidate Wasms: 144 calls, 24 matched pairs,
and three exactly repeated trials at 100,000 entries. All 18 one-item cases cost
1,015–1,716 more instructions (+0.572–1.513% body; +0.869–12.585% inner). All six
32-entry cross-chunk cases improve by 7,604–11,126 instructions (−2.782–4.013%
body). Results, readback and recorded memory match. Its counter differences are inside the
inner interval, with unchanged body-minus-inner overhead. This measures early
stopping costs, not prefetched bytes or a charged-region mechanism. The final
[combined repeated result](../../archive/benchmarks/reports/bench-2026-10-17-114639-comparison.md) and actual IC
qualification passed; the standalone one-item observations are not combined-source
one-item measurements.
