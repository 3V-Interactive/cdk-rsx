# Physical stable-provider reuse: bounded IC capture

The actual feature build and short IC capture passed. Source commit
`b4147b38b132ab8cc946cf198e913a4dc2152335` remains isolated on
`stable-round4/page-reuse` under `worktrees/page-reuse`. Main was not edited. All relative evidence paths below are rooted at
`/srv/shared/code/icrustmem/rrt/tmp/stable-round4/page-reuse/`, outside this
sparse worktree.

The diagnostic extends RRts Common's existing `stable-profile` /
`CountedMemory` instrumentation through the opt-in `stable-page-reuse` feature.
It observes successful platform provider calls below Arena's working cache;
no SDK message-entry hook, memory schema, allocator, collection implementation,
application method or Wire contract changed. Ordinary artifacts compile out
these wrappers and the new table. Eight focused native tests and the Fourcans
feature integration check passed; see `native/` logs.

## Measured scope

`capture/capture.json` contains one four-canister heavy mix stopped deliberately
after eight explicitly driven 600 ms rounds. There are 32 nonempty synchronous
`controller_turn` observations, turns 0–7 for each canister. Setup/install/peer
updates happen before those eight driven workload rounds. The workload is
partial (`finished=false`); this is neither a complete-work performance run nor
an observation of every IC execution or fleet-wide totals.

Capture resets before each observed controller turn and ends after Store frame
finalization, including dirty segment flush, before wake arming. Receive handlers,
peer completions and other endpoint work outside that scope are excluded. The
existing first-16 limit remains. Logs were fetched after every driven round:
there are no missing log indices, traps or tracker truncation. Maximum tracked
regions in one observed turn: **9 of 4,096**.

| Across the 32 observed turns | Read | Write |
| --- | ---: | ---: |
| Successful physical provider calls | 1,020 | 1,539 |
| Physical bytes | 4,177,920 | 4,048,196 |
| Sum of per-turn unique 64 KiB regions | 195 | 208 |
| Repeated 64 KiB region occurrences within a turn | 825 | 1,331 |
| Calls crossing a 64 KiB boundary | 0 | 0 |
| Zero-length calls | 0 | 0 |
| Logical Storage calls | 150,132 | 54,736 |

The sum of per-turn read/write overlap counts is 183. Unique counts restart
per turn; the table does not describe 195/208 distinct regions across the run.
All observed read calls were aligned 4,096-byte cache fills. The repeat arithmetic
is exact: `195 + 825 = 1,020` read occurrences and `208 + 1,331 = 1,539` write
occurrences. There were no crossing calls, so occurrences equal nonempty calls
in this capture.

For one busy observed turn (cell 0, turn 1), 89 reads / 364,544 bytes and 95
writes / 312,678 bytes touched six aligned 64 KiB regions in each direction.
The region-ID counts `(reads,writes)` were `0:(10,16)`, `1:(16,16)`,
`2:(16,16)`, `3:(16,16)`, `4:(16,16)`, `5:(15,15)`. That gives 83 repeated
read-region occurrences, 89 repeated write-region occurrences and overlap six.

**These repeats mean requests to the same aligned 64 KiB region.** They do not
prove the byte ranges overlap or that a 4 KiB source page was reread. They do
not establish redundant work, a benefit from a larger cache or repeated IC
first-access/dirty charges. The read path can bypass mapping for wholly untouched
4 KiB source ranges, including different ranges in the same region. Logical
Storage/provider ratios are not cache hit rates: the layers perform different
header and allocator work. No fee conversion, native heap trace or performance
comparison is made from the instrumented instruction field.

## 4 KiB follow-up: native tests only

The current source adds a separate `granules4k` JSON object. This extension has
passed 14 focused native tests; it has **not** been built as Wasm or measured on
IC. The 32-turn `b4147b38` / `c267fe40` capture above is unchanged and contains
no 4 KiB novelty fields. Its measurements cannot establish these new categories.

For each successful nonempty provider read, the new counters classify against
successful provider reads **or writes** already observed in that controller
turn, before adding the current request:

- `wholly_novel_reads`: none of the intersected aligned 4 KiB granules was
  previously read or written in the observed interval, and all are tracked.
- `prior_overlap_reads`: at least one intersected granule was previously read
  or written. A known overlap remains certain if another part is untracked.
- `unknown_reads`: no known overlap was found, but part of the range is
  untracked. The observer makes no novelty claim for that request.

These classes partition nonempty successful provider reads:
their sum equals `api.reads - api.zero_reads`. Zero-length requests remain
separate and touch no granule. Rejected provider calls never alter history.
Writes update history only after success and affect later read classifications.
Five bytes crossing a 4 KiB boundary intersect two granules; overlap with either
one makes the whole request an observed prior-overlap read. Distinct granules
inside the same 64 KiB region can each be wholly novel in this observed interval.
Novel granules need not contain zero bytes. Earlier work in the same IC execution
may be outside this interval, so none of the classes establishes true IC first
access or mapping-bypass eligibility.

`granules4k.bytes` is 4,096. `read_touches` / `write_touches` count intersected
granule occurrences; `unique_read`, `unique_write` and `read_write_overlap`
count distinct tracked granules. `tracked` is their union. Omitted occurrences
appear in `untracked_read_touches` / `untracked_write_touches`, and `exact` is
false once any occurrence is omitted. Distinct counts and known novelty/overlap
classifications then give lower bounds; remaining read classifications are
unknown. Already tracked regions retain complete local granule history.

Two `u16` masks reuse each existing 64 KiB region ID, increasing its padded slot
from 24 to 32 bytes. There is no second table allocation or initialization pass:
additional table memory is **65,536 bytes**, for a **262,144-byte** table total,
plus the small counters/output. `capacity=65536` is an upper bound of 16 granules
within each of the same first 4,096 tracked regions; a sparse access pattern can
reach the shared region limit with fewer granules. Huge ranges still use the
bounded region table/prefix path. Existing 64 KiB metrics are unchanged.

The native tests cover different granules in one region, ordered read/write
history, crossing reads, exclusion of a rejected crossing write, per-turn reset,
overflow unknowns and known overlap with an untracked suffix, as well as the
original cache/finalization/boundary/overflow cases. Log:
`native/granules4k-tests.log`. No additional target build is required for these
documentation updates; root will build the integrated feature separately.

## Bounds and provenance

The measured `b4147b38` artifact admits at most 4,096 distinct absolute region IDs into a fixed 8,192-slot
196,608-byte transient heap table per active capture, plus counters/output.
Counters distinguish read/write calls, bytes and zero-length requests. Overflow
retains known counters, reports omitted region occurrences and sets `exact=false`;
unique/repeated/overlap/histogram summaries then become lower bounds. Huge requests
walk a bounded table and prefix. Output includes five histogram buckets and at
most eight tracked IDs with their observed read/write call counts. The feature
has measurable observation overhead; it is excluded from ordinary performance
artifacts.

Canonical artifact: `build/reactor_cell.wasm`, SHA-256
`c267fe40ba334575586a4b89c80adbde7ae7f4dff3a870d593686709d0c74629`.
The canonical build used the pinned compiler, content/checksum Cargo freshness,
locked offline dependencies and fresh native Wire descriptors, then prepared and
checked the wasm64 artifact. The exact selected ordinary public Wire reference
matched (`publicWireEqual=true`), without `instruction-profile` or an added
query endpoint. The selected custom PocketIC server SHA is
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.
Both harnesses resolved their installed `@dfinity/pic` 0.16.1 and
`@icp-sdk/core` 6.1.0 clients through explicit links to the existing pinned
node_modules. Version/package-lock records are preserved in the capture.

The before/after manifest guard verified **618** source/output records. Runtime
helper, runner, manifest, client and lock hashes were also checked unchanged.
`selected-source-comparison.json` compares all 596 selected-control source
records: 589 match exactly; six intended feature/counter/lock files and the known
stable README differ; no source is missing. Production cache/allocator/application
sources match the selected control. The instance and server were cleaned up after
the evidence was written, and the shared build target lease was released.

Raw and reproducible evidence:

- `build/manifest.json`, `build.log`: canonical build and artifact guards.
- `capture.mjs`, `capture.log`, `capture/capture.json`: bounded runner and capture.
- `audit-capture.py`, `summary.json`: arithmetic, scope, histogram/top and hash audit.
- `native/profile-tests.log`, `native/fourcans-feature-check.log`: native checks.

The historical build command is recorded in `build/manifest.json`; the runtime
command and hashes are preserved by `capture.mjs` and `capture/capture.json`.
The external runner selects its checkout at runtime. The current worktree has
advanced for the native-only follow-up, so the older artifact's live-source guard
will reject it. Keep the historical manifest/capture/source archive unchanged;
rerun only with the correct frozen historical source or a fresh canonical build
of the integrated feature. The 4 KiB extension has no actual IC evidence yet.
