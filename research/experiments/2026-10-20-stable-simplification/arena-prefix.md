# Arena initialized-prefix workspace experiment

This candidate starts at `c5750e15ceac98846bd6378da271b7d34cbf0b8b`, on
`stable-round3/arena-prefix`. Its exact paired control is
`0f7f0d31d4be54200bc879d695b77741820c11ef6a8a481c2793cbd905396a29`:
**887,044,844,143 complete Heavy16 instructions / 145 rounds**. The control is
the combined frame-record candidate. Frozen candidate
`f43d68e42bc4ce7c463ebb3dff3bce34a0863378` uses
**857,787,771,991 instructions / 138 rounds**, saving **29,257,072,152
instructions (3.29826303%)** with identical completed work. Retain this bounded
source change for final combination qualification.

## One bounded change

Arena's shared private `visit_combined` path serves both copied reads and scoped
`read_with`. It previously zeroed the full selected 256/1,024/4,096-byte stack
array even when the actual header/prefix/payload read was shorter. It now uses
the same bounded stack backing through `MaybeUninit<[u8; N]>`, checks
`total <= N`, initializes exactly `total` bytes and only then forms the
initialized mutable slice passed to `Memory::read`. This follows the already
reviewed codec prefix pattern from `c1e54919`.

The unused tail never becomes a reference, is never read and is never passed
to a provider. The code does not assume Memory accepts uninitialized output or
that Memory::read overwrites every byte on failure. A provider may inspect the
entire initialized input slice before copying. A failed or partially completed
read leaves valid initialized bytes. No `assume_init` of the entire backing is
used. The old slice bound remains an explicit assertion before pointer work.

Raw read byte spans and copies are unchanged, including the existing bounded
Arena prefix overread. Address/alignment, live generation, allocation class,
logical extent and provider-capacity checks remain on their original paths.
The callback still runs only after validation and inside its synchronous shared
provider loan. Large/empty reads, writes, allocation, reuse, ownership and
persisted layout are unchanged. There is no cache or new allocation policy.

The diagnostic partition on its separate earlier source found 638,382,854
instrumented Read/ReadWith self instructions. That category includes validation,
workspace initialization/copy and observer work, so it motivates this narrow
experiment without attributing all of that cost to zeroing. It is not a
prediction of this candidate's uninstrumented Heavy16 saving.

## Native and source review

All **32 stable-package tests and four compile-fail doctests pass**. Three new
focused tests inspect exact provider read spans and initialized input at every
256/1,024/4,096 boundary; exact copied output bounds; zero writes during reads;
nested scratch independence and callback errors; injected provider-read errors;
NULL/empty reads; overflow/bounds rejection; and stale generation rejection
after allocator reuse, including empty stale reads. The existing tests cover
reopen, resize, corruption, randomized live blocks, native rollback, context
loans and borrowed-slice escape rejection.

Independent IC source review confirms that the private callers already bound
header+at+len to 4,096 bytes; the local bound proves the unsafe allocation span;
the exact prefix is initialized before any slice/Memory call; no tail reference
or stale authority is introduced; and all existing validation stays intact.
Actual applicable lifecycle/combined qualification remains separate from native
tests and the matched complete workload result.

## Matched complete Heavy16

The canonical ordinary Wasm is
`0e09b0a57c4a72b839cd733dd788c71582007d0e8a0167356397a96d5f8c47cd`.
Its public Wire is byte-identical to the reference. The build source remained
fixed, and all 589 archived source contents plus 18 manifest outputs rehash
after the run. The automatic audit and independent IC review both pass all
50,949 trace rows, raw/gzip hashes, function totals, heap-page fees, exact work
and final drain. No diagnostic feature is enabled.

| Complete workload metric | c575 frame-record control | Arena prefix | Change |
| --- | ---: | ---: | ---: |
| Replicated instructions | 887,044,844,143 | 857,787,771,991 | -29,257,072,152 (-3.29826303%) |
| Heap-page instructions, included above | 48,454,880,000 | 48,124,160,000 | -330,720,000 |
| Finished replicated executions | 30,820 | 30,428 | -392 |
| Complete rounds, including maintenance | 145 | 138 | -7 |
| Physical peer calls | 4,494 | 4,359 | -135 |
| Workflow latency p50 / p95 / max | 69.0 / 79.8 / 82.8 s | 61.8 / 75.6 / 78.0 s | -7.2 / -4.2 / -4.8 s |
| Fleet Wasm capacity after drain | 269,484,032 B | 269,484,032 B | 0 |
| Fleet stable capacity after drain | 375,586,816 B | 377,487,360 B | +1,900,544 B |

The primary workload uses 857,782,913,851 instructions in 137 rounds. Its normal
maintenance tail adds 4,858,140 instructions and one round; all headline numbers
include that tail. The exact work vector matches: 18,000 admitted roots, 1,200
children, 19,200 completions, 594,000 visits, 202,800 task attempts, 180,000
endpoint messages, 360,000 wire items and 27,600 dispatches. All 1,024 sampled
canonical blocks verify. Rejections, traps and reoffered frames are zero.

`reactor_turn` falls from 690,447,919,235 to 660,574,374,994 instructions
(-29,873,544,241); timer-executor work rises by 1,627,857,283 and send callbacks
fall by 1,006,198,236. Complete page fees fall by 330,720,000, leaving
28,926,352,152 of the saving outside that fee component. These are whole
workload/function observations: the scheduling, batching, turn count and
allocation order can change when each turn does less scratch work. They do not
isolate a fixed per-read saving or explain the increased stable capacity.

This is one matched complete run against the c575 source. The result supports
this narrow initialization change on that source; separate Box or NodeTable
gains must be measured together before claiming a combined improvement. The
trace includes finished replicated executions and the maintenance tail, while
aborted DTS attempts and scheduler-only accounting are absent. Capacity is
grown logical memory, not live payload or resident RAM; latency uses simulated
IC time.

## Reproduction and output

Worktree and output are isolated. Outputs remain outside source under
`rrt/tmp/stable-round3/arena-prefix/`; the exclusive target is
`rrt/tmp/perf-round12/const-sha`. All required workspace members/configuration are
materialized before locked offline metadata resolution. Export target/temp
paths before sourcing the pinned environment so checksum/content freshness
applies:

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/perf-round12/const-sha
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round3/arena-prefix/tmp
source ver1/tools/env.sh
cargo metadata --manifest-path ver1/Cargo.toml --locked --offline --format-version=1
cargo test --manifest-path ver1/Cargo.toml --locked --offline -p cdk-rsx-stable
```

Canonical build and matched run, from the isolated source root:

```sh
python3 rrts/tools/build.py --app fourcans \
  --output /srv/shared/code/icrustmem/rrt/tmp/stable-round3/arena-prefix/build \
  --target-dir /srv/shared/code/icrustmem/rrt/tmp/perf-round12/const-sha \
  --pocket-ic /srv/shared/code/icrustmem/rrt/tmp/perf-round9/servers/1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c/pocket-ic \
  --reference-interface /srv/shared/code/icrustmem/rrt/tmp/store-round2/final/rrts-build/reactor_cell.wire.json
RRT_PIC_SERVER_URL=http://127.0.0.1:42653 python3 rrt/tools/run-heavy.py \
  --artifact /srv/shared/code/icrustmem/rrt/tmp/stable-round3/arena-prefix/build \
  --output /srv/shared/code/icrustmem/rrt/tmp/stable-round3/arena-prefix/heavy16 \
  --source-root /srv/shared/code/icrustmem/rrt/tmp/stable-round3/worktrees/arena-prefix
```

The compact `receipt.json` pins the native/build/run logs, build manifest,
source archive, post-run source verification, raw trace shards and audit. Its
SHA-256 is
`c5b61ca866048e1da991d6775aee1ef54be1af670884d9ba1cdeff330230898a`.
The control audit is
`rrt/tmp/stable-round3/combined-cache-heavy16/heavy16-audit.json`; the candidate
audit is `rrt/tmp/stable-round3/arena-prefix/heavy16/heavy16-audit.json`.
Only this report changes after the measured source freeze. No further build
or workload run is needed for the report update.
