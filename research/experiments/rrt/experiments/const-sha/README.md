# Fixed rotations in const SHA-256: initial compile screen

This isolated build-time experiment starts from main `f776794d`, without the
NativeMap or descriptor-cache candidates. It copies the registry's exact
`sha2-const-stable 0.1.0` source into research; it never edits the Cargo registry
or product crates. The candidate changes ten internal fixed rotation expressions
to explicit shifts and OR. For every used unsigned word/count, `0 < r < BITS`,
so `(x >> r) | (x << (BITS - r))` preserves the exact rotation. Rounds, schedules,
constants, byte order, padding, update behavior and digest width are unchanged.

The pinned nightly routes rotation through the generic funnel-shift fallback
(`core/src/intrinsics/fallback.rs:207–225`), including its precondition and zero
shift path. Avoiding that path is the hypothesis; no compiler profile claims an
exclusive cost attribution. The graph evaluator, framed ContractHash construction,
graph limits and all product source remain byte-identical to the base. This does
not repeat the rejected paired value/object graph-evaluation experiment.

## Cheap measurements

Twenty-four independently checked const digest outputs pass: SHA-256 at 18
lengths around padding/block boundaries through 1,000 bytes, split updates, and
five other SHA-2 variants affected by the shared macro. Python hashlib supplies
the independent expected values. The standalone vector compile fell from 0.707
to 0.388 seconds in one initial pair; this is only an indicative CTFE probe.

The actual-root fixture copies every existing quickstart domain/root module
byte-for-byte and adds a native printer. It compiles the ordinary root macro,
native endpoint descriptor and persistent schema, then prints root and module
value/object contracts, standard abc and framed hashes, graph limits and fresh
`root::candid()`. All outputs match exactly between arms. Both framed cases are
also checked independently, including domain length, little-endian integers,
Some/None depth framing and child digest bytes. Limits remain 256 active edges
and 16,384 descriptor visits; acceptance/traversal code is unchanged.

One successful dependency warmup is excluded. Before every measured build, Cargo
cleans Store and the root fixture in the same exclusively owned target. Both
required artifacts report `fresh=false`. The pinned native canonical profile,
16 jobs, checksum freshness, content fingerprints and incremental=0 are equal.
No Wasm is compiled and no runtime benchmark is measured.

| Order | Hash implementation | Native compile wall (s) | Total child CPU (s) |
| --- | --- | ---: | ---: |
| 1 | Control | 9.333 | 13.194 |
| 2 | Fixed shifts | 8.279 | 12.353 |
| 3 | Fixed shifts | 8.328 | 12.407 |
| 4 | Control | 9.781 | 13.886 |

Median wall time falls **9.557 → 8.304 seconds (−13.11%)**; median total child CPU
falls **13.540 → 12.380 seconds (−8.57%)**. There are two samples per arm on a
shared host. This is a small root compilation result, not a heavy application
projection or a runtime instruction/throughput improvement.

The [packet](evidence/cheap-root/receipt.json) preserves all timings, commands,
compiler messages, exact hashes/DID, 303 immutable guarded inputs, selected-source
identities, source contents and provenance. The selected build copy is restored
to the byte-exact control after the run. The first warmup failed because the
native printer treated `root::candid()` as a String rather than Result; correcting
the printer's expect is the only fixture correction. Its failed logs and
11.235-second cost are preserved/excluded, alongside the 9.332-second successful
warmup. No algorithm or product code was changed for that correction.

The registry package declares MIT OR Apache-2.0 in its preserved manifest; its
packaged empty LICENSE.md and upstream README are preserved as supplied.
[Provenance](provenance.json) records the exact package archive and file hashes.
The [upstream audit](../../const-sha-license-provenance-2026-10-19.md) verifies
the pinned fork and records the missing notice; no complete license notice or
copyright text is claimed.
The full upstream SHA-2 family is retained here only to test the shared macro.
A selected product implementation should carry only the needed SHA-256 surface,
with attribution and exact behavior, rather than shipping unused algorithms.

## Scope and next gate

This is an unselected research prototype. The next actual Fourcans **native-only**
pair has completed: fresh Store/app build wall time falls 273.141 → 139.613
seconds (−48.89%), with byte-identical native shared library, four contracts,
fresh DID and fourteen generated files. The [report and packet](../../const-sha-four-native-2026-10-19.md)
separate the diagnostic printer and excluded first attempt. There is one larger
pair on a shared host. Full graph/static regression tests, product packaging,
Wasm builds and runtime improvement are not claimed.

To replay the cheap probe, source `ver1/tools/env.sh`, set `CARGO_TARGET_DIR` to
the exclusively owned `rrt/tmp/perf-round2/targets/const-sha` absolute path, then
run `python3 rrt/research/experiments/const-sha/run-root.py`. The driver deliberately
cleans only Store and its copied fixture in that target; do not share the target
with another build. `control`, `fixed-shifts` and mutable `selected` are experiment
inputs, not parallel supported product implementations.

`run-four.py` replays the larger pair with the same environment/target. Its output
directory must be absent so an earlier packet cannot be overwritten. It builds
the actual Fourcans library with a temporary CLI dependency patch; application
source and workflow definitions are never copied or edited.
