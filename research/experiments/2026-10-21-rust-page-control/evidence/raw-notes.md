Publication navigation: [file manifest](raw.manifest.json), [evidence packet](raw.tar.xz), [offline verifier](../verify.py). The exact original note is packet member `raw/notes.md`. This presentation copy remaps local Markdown links to the manifest; its commands and paths retain original provenance. See [publication errata](publication-errata.md) for qualifications.

# Standalone Rust wasm64 page control — 2026-10-21

Source base: `95dc786efb730dc840a4419c5ee408dbe7b82cee`. The isolated source is in
`worktrees/raw/raw-page-probes`; frozen copies are under `source-and-tools/` and
each artifact's `source/`. No SDK or neighboring repository was changed. The
user's `game_of_compute_and_memory.md` was not read or changed.

`results.json` is the common report: six exact artifacts, 63 successful scenarios,
five single-call rejection tests and four bounded instruction profiles. Every
successful scenario includes a first call, one untraced warmup and 32 separate
physical calls. The audit verifies all 137 traces and 2,121 execution rows,
expected row counts, exact installed hashes, no dropped/truncated rows, memory
detail availability and complete instruction counters. The extra 33 rows are the
preserved first harness run, which failed after its successful first scenario.
Every owned PocketIC session has a shutdown receipt. The trace manifests retain
the exact page ranges, sequences, attempts, dispositions and decimal counters.

These are lower bounds. Raw endpoints omit the SDK root, retained-memory checks,
frame hooks, authorization, lifecycle, scheduler and executor. `raw_empty` ignores
all input and emits zero raw bytes. `raw_validated_empty` accepts exactly zero raw
bytes; neither endpoint accepts the normal six-byte Candid encoding for no
arguments. `candid_static_unvalidated` emits a valid canonical Candid `()` reply
but never checks its input. `candid_exact_empty` accepts exactly `DIDL 00 00`, a
strict canonical encoding check that is narrower than a general Candid decoder.
No benchmark drops required validation and labels it equivalent.

## Empty and tiny calls

Totals include every guest instruction, system API charge and tracked heap page
charge. Page numbers below identify aligned 64 KiB heap regions; they are not
4 KiB logical stable pages or host RSS. No stable memory is used.

| Endpoint, 64 KiB shadow stack | Total instructions | Page instructions | Accessed / dirty regions |
| --- | ---: | ---: | --- |
| Raw unchecked empty | 506 | 0 | none / none |
| Raw validated zero-byte input | 1,016 | 0 | none / none |
| Static Candid empty reply, unchecked input | 81,313 | 80,000 | `[1,2)` / none |
| Exact canonical Candid empty input + static reply | 242,363 | 240,000 | `[0,2)` / `[0,1)` |
| Static eight-byte raw reply | 81,413 | 80,000 | `[1,2)` / none |
| Eight-byte ordinary local literal | 161,431 | 160,000 | `[0,1)` / `[0,1)` |
| Eight-byte volatile-initialized stack reply | 161,459 | 160,000 | `[0,1)` / `[0,1)` |
| Validated eight-byte raw copy/echo | 162,455 | 160,000 | `[0,1)` / `[0,1)` |

First and all warmed calls are identical in these cases. The installed WAT shows
`raw_empty` consists only of the `msg_reply` import call, with no shadow-stack
access. The ordinary local literal becomes one linear-memory stack store, while
the explicit static reply causes the host append import to read the static page.
Wasm locals and `__stack_pointer` global manipulation alone do not access this
linear-memory stack.

Four bounded observer-on profiles exactly match the observer-off totals and
fully reconcile with zero unexplained instructions. The raw-empty profile has
6 static + 500 API instructions; strict raw-empty validation has 16 static +
1,000 API; static Candid reply has 13 static + 1,300 API + 80,000 heap-page; the
eight-byte local literal has 31 static + 1,400 API + 160,000 heap-page. These are
explicit profile categories, not an estimate obtained by subtracting a no-op.

The rejected input tests preserve semantics: raw validated-empty rejects one
byte and 1 MiB at 511 instructions with no touched pages. Wrong-length canonical
Candid input rejects at 518 with no touched pages. A six-byte malformed Candid
request copies to the stack and traps at 161,047 / 160,000 page instructions.
These five single-call rejection tests are separate from successful means.

## Placement controls

The minimal 64 KiB stack artifact has `__stack_pointer=65536`, static Candid
bytes `[65536,65542)`, tiny static bytes `[65542,65550)`, `__data_end=65550` and
`__heap_base=65552`; its actual memory64 minimum is two growth pages. Its SHA256 is
`0fa0b6dabd72061090b86c2c952aabc088f8a776bbd0341bd6481adfb402c10f`.

The packed artifact changes only the linker's stack size to 65,520 bytes. Its
stack is `[0,65520)`; the exact input buffer is `[65512,65518)` and static reply
is `[65520,65526)`. Those byte ranges are disjoint but all occupy region zero.
`__data_end=65534`, `__heap_base=65536`, actual memory64 minimum one growth page.
Canonical validation + reply now costs **162,363 total / 160,000 page
instructions**, one dirty region, on the first and all 32 warmed executions.
Static reply alone remains 81,313 / 80,000, and raw empty remains 506 / zero.
Packed SHA256:
`b13c2cc0183d21341a6c6c39bc721d9ceac21b1154fe3b32397fde0906e2cd3b`.

Additional 256 KiB and 1 MiB stack controls, plus independently shifted static
data at byte 1,048,576, move the exact observed region indices without changing
the costs when the same number and kind of regions are touched. The combined
report records each artifact's exported globals, data addresses, function-level
physical byte ranges and actual traced region ranges. This is an explicit layout
control for the exact artifact, not a generally safe promise that more code/data
will preserve the placement.

## std and allocator control

`std64k` links std and exports an actual allocating `Vec` endpoint. Every direct
raw, validation, static and stack endpoint above has exactly the same total and
page ranges as the no_std artifact. Linking std does not itself require hot-path
linear memory in these direct exports. The allocating eight-byte Vec endpoint
does touch three accessed/dirty regions `[0,3)`: 480,000 page instructions,
482,435 total on first use and 481,686 on all 32 warmed calls. This uses the
standard allocator, without the SDK's allocator or persistent runtime contract.
Its actual linker anchors are retained in the artifact's WAT and report.

## Region and stack controls

The arena begins at byte 327,680, aligned to 65,536; arena size is 196,608 bytes.
Reading bytes 393,214 and 393,215 accesses one region: 80,514 total / 80,000
page instructions. Reading 393,215 and 393,216 crosses the boundary: 160,514 /
160,000. Writes cost 160,514 / 160,000 for one region and 320,514 / 320,000
for two. Every first and all 32 warmed separate calls reproduce those fees.

Thirty-two volatile reads inside one physical call to one address cost 80,634 /
80,000; 32 writes cost 160,634 / 160,000. Repeating accesses to both sides of the
boundary costs 160,762 / 160,000 for reads and 320,762 / 320,000 for writes.
WAT retains the intentional loads/stores; repeated same-call access does not pay
the region fee again, whereas every new physical call does.

Sparse 16-byte and 65,536-byte shadow-stack frames both touch only one region and
cost 161,648 / 160,000. A sparse 131,072-byte frame touches two regions and costs
321,648 / 320,000. Only first and last bytes are initialized and returned in the
sparse probes. Dense zeroed-and-returned frames use real `memory.fill`; 64 KiB
costs 3,503,470 / 160,000 and 128 KiB costs 7,005,806 / 320,000. Reply-copy work is
part of these complete totals. WAT proves frame reservation and touching, rather
than relying on source array size as proof.

## Capacity, input size and queries

Raw no-op remains 506 / zero and fixed arena read remains 80,510 / 80,000 at
0.5 MiB capacity, after an untouched raw `memory.grow` to 64.5 MiB and after all
64 MiB are densely written in an earlier untraced population call. Growing one
MiB costs 811 / zero on the first and all 32 repeated calls; the separate growth
sequence ends at 34.5 MiB. This storage is exclusively above the linker's memory
end and cannot overlap stack/statics; it is raw grown storage, not live
allocator-managed objects. Nothing is reset, recycled or silently deallocated.

Reading one byte per each of the 1,024 grown 64 KiB regions costs 81,928,988 total /
81,920,000 page instructions, range `[8,1032)`, identically for untouched zero and
populated storage. No population execution was traced. Memory values are capacity,
not live allocations or RSS.

Ignored raw arguments of 0, 8, 65,536 and 1,048,576 bytes all give the same 506 /
zero raw no-op. This does not measure decoding or copying those inputs; ingress
cycle costs remain separate from guest instruction totals.

Each query scenario has one first physical row and **32 actual repeated physical
rows**, not just 32 API calls. The query arguments are distinct eight-byte LE64
nonces: 1 for first, 2 for untraced warmup and 3 through 34 for repeated calls.
The unchecked endpoints ignore those bytes; changing them prevents identical
query cache keys. The common report sets query `requestSha256=null` and records
this exact pattern: the per-run JSON's original hash describes the unused empty
input template, not the varying query payload. Query no-op is 506 / zero. Query
read and query write each cost 80,510 / 80,000, access `[5,6)`, no dirty regions;
their disposition records discarded query state. Update writes charge both
access and dirty tracking. Mutation rollback across a trap is not tested here.

## Build and measurement receipts

All six artifacts use the pinned physical
`ver1/.rustup/toolchains/nightly-2026-10-15-x86_64-unknown-linux-gnu` compiler and
read-only existing registry sources under the main repository's physical
`ver1/.cargo-home`. Targets are private per variant. No package/vendor/SDK sources
were changed. Build commands, full `rustc -vV`, feature flags, sources and hashes
are captured in `artifacts/*/build.json`. This is the SPEC-authorized standalone
raw build exception, not a canonical SDK prepared canister.

Actual commands were `python3 raw-page-probes/build.py VARIANT`, then
`node raw-page-probes/measure.mjs baseline baseline-complete`, `std`, `access`,
`stack`, `placement`, `queries`, `args`; `node raw-page-probes/memory.mjs`;
`node raw-page-probes/negative-profile.mjs`; and
`python3 raw-page-probes/summarize.py`. Build artifacts are deliberately frozen:
the builder refuses to replace an existing receipt. Rust flags include
`-Ctarget-feature=+simd128,+bulk-memory`, `-Cpanic=abort`, `--stack-first`, exact
`-zstack-size`, and explicit stack/heap/data-end exports. std is source-built
with `-Zbuild-std=std,panic_abort`; no_std with `-Zbuild-std=core`, offline.

WABT `wasm2wat --enable-memory64` verifies the actual `(memory i64 ...)`, exports,
data placement and intentional instructions. LLVM 19 `llvm-readobj --all` crashes
on these memory64 modules; its output/failure is retained and is not relied on.
Each installed module hash is checked against its exact retained Wasm. The
read-only shared measurement client uses PocketIC binary SHA256
`2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`,
normal application limits and auto-port owned servers with no external viewers.
Every session shuts down in `finally`.

The initial `baseline/` attempt completed raw-empty's 33 traced physical calls
then called the unavailable pic-js `deleteCanister` API. Its failure and shutdown
receipt remain. The fixed harness delegates canister cleanup to instance teardown
and completes all cases under `baseline-complete/`. This reporting error did not
change the measured Wasm or raw traces. No commits were made.
