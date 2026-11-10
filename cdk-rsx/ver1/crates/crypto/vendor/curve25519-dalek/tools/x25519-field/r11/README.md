# R11 X-only candidates

Base f6d0b9ae25d4e7949636621399c9f5b791d33e56. No shared field/lanes,
public API, SDK, manifest or runtime changes. No speed claim before actual IC.

Candidate 1 gives X-only mul_into/square_into inline(always) when Wasm SIMD128
is already globally enabled. Without the global flag, their existing per-function
target_feature entry and normal inline hint remain. Native attributes retain
the existing normal inline hint. All arithmetic bodies are byte-equivalent after
comment/format normalization; the source receipt pins each body and whole file.

The qualified R10 artifact globally enabled SIMD128 but outlined both kernels.
The candidate attempts to retain intermediate values across kernel boundaries;
Wasm code size, frame/spills, explicit guarded erasure and actual complete-call
cost still need inspection. Always-inlining is not itself proof of a saving.
Native correctness uses serial32, overflow/debug assertions, direct u128 field
and Python bigint/bound checks, RFC7748/1000 iterations, C408, N100/N500/tails,
RFC9180 and fresh upstream HPKE. All38 tests pass. The a24 proof command now
prints by default and writes only to an explicit --out, preserving frozen receipts.

Candidate 2 reuses selected output-parameter multiplication/squaring in the
PerFour inverse. It keeps the same positive p−2 addition chain (254 squares,
11 multiplies). Repeated squaring alternates output and a guarded field,
requiring at most one result copy per fixed power instead of returning a new
Fe on every iteration. The chain uses11 guarded fields; the power helper uses
one guarded temporary; the caller guards its inverse output. Every owned
buffer is explicitly erased. This does not promise register/spill erasure.

The source exponent checker verifies every source instruction and power count,
exact final exponent, output/input borrow separation and fixed helper shape.
The selected field's existing closed R envelope applies after every operation.
Zero remains zero because all powers are positive. The same38 native tests
pass, including full PerFour/Global C408, RFC1000, N100/N500, mixed-zero/tails
and HPKE. Ladder/output/transition arithmetic and the entire global branch
suffix are mechanically unchanged from candidate1. No API selector was added.

`invert-proof.py` reproduces the chain receipt; `inversion-receipt.json` pins
source and native results. This candidate changes full PerFour calls; Global
still uses its existing scalar final inverse. Its actual PerFour whole-call
cost, code size, frame/temporary spills, wipe stores and codegen remain gates
for root's canonical artifact; native timings do not establish a gain.

The compiled G8 inlining artifact exposed a320-byte return staging area outside
the ladder's old wiped frame region. The focused follow-up makes ladder return
unit and accept &mut[Fe;2] output. Its caller constructs SecretFields([zero;2])
before the call; final x2/z2 assignments occur before local guard drops. This
removes the Rust aggregate-return staging requirement without clearing bytes
outside an owned object. Arithmetic/clamping/masks/rounds and inversion are
mechanically unchanged, and all38 native tests pass. The source receipt records
the before artifact/body/frame and bounds; root must verify actual new emitted
stores/copies/frame and both local/caller guard wipes before qualification.

The first rebuilt output-parameter version still staged each whole Fe Copy in
an unwiped160-byte buffer. A narrower follow-up replaces exactly those two
assignments with10 fixed interleaved vector stores per output. It does not
write beyond any Rust object or alter arithmetic, control/masks, caller guard
construction or inversion. The source-equivalence receipt pins the failed
faa64083 artifact and confirms the isolated change; all38 tests pass in a new
64MiB private target. Actual compiled scratch elimination/wipe coverage remains
a root gate, recorded in `ladder-vector-output-receipt.json`.
