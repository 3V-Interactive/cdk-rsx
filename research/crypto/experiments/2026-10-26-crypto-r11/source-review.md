# R11 independent source review

Reviewed private candidates against base
`f6d0b9ae25d4e7949636621399c9f5b791d33e56`:
Schnorr `c73f5ba36ca76da96e548beac883ed6195433efc` and
`c261ad5f88462df550f409d3b9ffde29f4a54e6d`; X
`7fe77e42cdfbf85439c401cfc6796a2be6279afd` and
`8ce53e034547526a51cd929878c4908332e25ec3`.
Bounded source review found no introduced contract, validation or arithmetic
defect in these four commits. This is not an exhaustive audit or formal
constant-time proof. Root source, build targets and servers were untouched.

The fixed32 BIP340 challenge starts from the SHA256 state after the exact
`SHA256(tag)||SHA256(tag)` block. Its remaining blocks contain `r||P`, followed
by the 32-byte message, 0x80, zeros and the big-endian length 1280 bits. This is
the complete 160-byte standard tagged-hash input. Word serialization and
`Reduce<U256>` are unchanged. Only a public length-equals-32 branch selects it;
all other lengths use the existing streaming hash. Every internal prefix caller
uses `challenge_prefix()`; no custom-prefix contract is silently discarded.
Standalone hinted singles avoid constructing that unused prefix. It is a fixed
protocol constant, not a retained incoming-key/result cache.

The single-verification path still validates item shape, checked P/R hints and
canonical s before its equation. P-only retains final identity/parity/x checks;
P+R retains comparison against the checked even nonce point. Batch transcript,
full-field weights, sampling, limits and complete fallback remain unchanged.
The three point-operation attributes change only public verification codegen.

Source/native receipt pins in `schnorr/crypto/tmp/r11-fixed32-review.json` were
verified. Its owner recorded 33 batch and 55 secp tests, including the official
vectors, fresh distinct cohorts and errors. The 16 printed raw digests were
independently recomputed here with Python hashlib over the complete standard
input and equal the native/Noble receipt values before scalar reduction. Other
lengths and padding boundaries are covered by the owner's streaming comparison;
no native timings are used as IC evidence.

All 13 normalized X arithmetic bodies equal the base and the pinned inline
receipt. When Wasm SIMD128 is globally enabled, selected mul/square receive
`inline(always)` without a per-function target-feature barrier. Other builds
retain their prior feature entry/normal inline hint. Arithmetic, closed R/2R
bounds, scalar clamp, peer decoding, output validity and global inversion
semantics are unchanged. Inlining still requires actual code-size, frame,
copy/spill and constant-time emitted-code review.

The selected-kernel PerFour inverse uses the same 254-square/11-multiply chain
with final exponent 2^255-21 = p-2. The source exponent proof was replayed and
equals the frozen parsed report. For every used positive N, the power helper
performs 1+2*floor((N-1)/2)+[N even] = N squares, using distinct input/output
borrows. Its branch/loop bounds are public constants. Every result remains in
the selected field's original R envelope; positive powers preserve zero.
Eleven chain fields, one helper field and caller output are guarded and erased;
the input/output field copies do not weaken those guards. This does not prove
erasure of native/JIT registers or compiler spills.

The X parent ladder/output/mask/API bodies and native log hashes were checked
against `inline-receipt.json` and `inversion-receipt.json`; both owner suites
record 38 passing curves/HPKE tests, including independent C408, RFC1000,
N100/N500/tails, mixed zero, RFC encodings and both inversions. Global's final
scalar inverse remains separate from this PerFour experiment. A passing native
cohort does not establish an IC instruction saving or live interoperability.

Pending qualification: inspect exact canonical Wasm frames, field/kernel call elimination,
secret-dependent control/address flow and erasure; require actual whole-call
N1 and bulk measurements plus bidirectional live interop. Each input's parsing,
hint checks, preparation and drop must remain inside its measured call. No
aggregate result, prior cache or divided bulk timing substitutes for the user's
requested unbatched operation. The root owner selects candidates from those
captures; this source review makes no performance selection.

Fresh individual follow-up: core
`61d941e36b622725e37e2f1b86f7c1012bbb377d` and checked Some(R) caller
`007d7c0e62289109404a1a6e6214aa2cd0a6a9eb` pass bounded source review.
The caller selects W8 after the same shape, canonical/even/on-curve P/R hint,
canonical s and standard challenge checks. The P-only route still calls the
existing complete-group implementation. Error mapping and complete failed-batch
fallback are unchanged; neither an aggregate nor a successful-result cache is
introduced for this single equation.

The helper decomposes full-field s and -e with the established GLV routine.
Generator signed width8/12 recoding preserves all 128 magnitude bits plus the
possible carry in 129 positions. Q uses the existing width5 recoder and fresh
zeroed rows. Generator/endomorphism indices use the established table ordering;
W8/W12 bounds address only their existing constant prefixes. Eight odd public
multiples and their endomorphism images are prepared inside every invocation.
Only fixed generator constants are shared, with no retained incoming key table.

The Jacobian accumulator reuses the unchanged identity/equal/opposite handling
and X<=6,Y<=3,Z<=2 magnitude contract. New final comparison requires both
X=Rx*Z^2 and Y=Ry*Z^3 modulo p. The X difference has magnitude <=8, the Y
difference <=5; products remain inside the established multiplication envelope.
There is no ECDSA modulo-order X projection or parity shortcut. Opposite-Y and
identity targets reject; zero s/e remain legal and the complete equation decides
the result. Every data-dependent recoder/index/point branch uses public
verification inputs; secret signing/key generation paths are untouched.

The fresh core receipt and all five source hashes were checked at
`secp-field/crypto/tmp/r11-field/schnorr-individual/receipt.json`, including the
native log SHA-256 `e61177cdbddc744b983d008cf8e88159a510a0881aa11d546d9a7cc33b3e824d`.
Its owner recorded 32 batch and 58 secp tests, all 19 official BIP340 vectors,
100 unrelated signers/variable messages, independent complete-group comparisons,
zero/identity/full-width/GLV boundaries and wrong/opposite targets. The tiny
production caller was inspected directly; no reviewer rebuild was performed.
Compiled caller validation/frames, actual fresh N1 and live bidirectional
interoperability remain separate root qualification gates.

Emitted G8 review uses immutable `r11-g8-candidate-20261026`, prepared SHA-256
`9b7ef0610882e786c29340a1ddb9b0c8bfdf95faf1e90e7db3f4ca21e97e31fa`,
against `r11-interop-baseline-20261026`, prepared SHA-256
`ebf6d34aa79eca8f9b0de9f2c12d6f90939033c70efe5a2b8a1104372eb0848b`.
The build owner verified 10,413 archived sources and 347 live Rust/Cargo hashes;
native results are 323 passes/one existing ignored. Six relevant archived source
files were independently decoded/hash-checked and exactly equal the frozen
commits above, including G8 caller `007d7c0e`, not the later live G12 edit.
All inspected raw function bodies equal prepared origin-map bytes and hashes.

The compiled single core is inlined into `verify_single_at` (1783); its frame
is 3,280 bytes versus baseline 656. Checked points, canonical scalar parsing and
challenge calls precede fresh native table construction. The emitted code keeps
two full GLV decompositions, two Q recoders, one public 129-position bit loop,
Jacobian double/four static add sites, and full `matches_affine` comparison.
The old P-only lincomb/final parity path remains. This supports the archived
validation/equation contract; it is not an exhaustive compiler proof. Native
table preparation remains in the call, and whole N1/live interop still decides
the user's individual-verification result.

X ladder (1673) has zero outlined field calls versus 20 baseline static sites.
Its only three conditional backedges still use public decode/bit/tail counters;
there is no `if` or `br_table`. The clamp and packed transition masks remain,
including the indexed vector load/left/signed-right-shift mask path. All 148
explicit q/t/transition zero-vector stores remain, but this alone is insufficient:

**G8 X erasure blocker:** the ladder frame grows 2,368 -> 2,688 bytes. Twenty
new vector stores at offsets 2,368..2,672 stage the final secret projective
coordinates outside the guarded region. Raw addresses `0x1f07c6` and
`0x1f07d9` then copy 160 bytes from frame+2,368 and frame+2,528 into the return
buffer. The 148 later wipe stores clear exactly frame[0,2368), then restore SP;
the extra frame[2368,2688) copy is not cleared. Baseline returned directly from
guarded q slots. This is a concrete new linear-memory copy, beyond merely
unproven JIT-register erasure. Root was notified and blocked selection of the
unfixed X candidate; its owner is preparing a caller-guarded output-parameter
correction. That correction requires a new mapped artifact/wipe check.

The PerFour inverse itself has no additional wipe finding. Its frame changes
3,200 -> 1,920 bytes; 66 static 160-byte bulk-copy sites disappear, and 68
static calls become six fixed-power helper calls. Counts are static, not the
254S/11M dynamic operation count. All 110 chain-vector wipes clear frame[0,1760).
The extra 160-byte guarded temporary receives ten zero-vector stores at each
of three inlined lifetimes, with no later nonzero write. Three outlined power
helpers (1603/1604/1605, N50/N5/N10) each have a 160-byte frame and ten final
zero-vector stores. Their branches use fixed public counters; the N5 boolean
is initialized to one then zero. The raw four-scalar Zeroizing drop (1602) is
byte-identical to baseline, with 128 explicit zero-byte stores. This verifies
the checked buffer stores, not arbitrary compiler/JIT registers or spills.

G8 body pins: ladder
`f4b14c46c05d8ae916ffe4d3696c50f6097d1acdba75aa9f8e654822a97d8994`;
inverse `31eaae58e14f10d037b38e1e7af39d013bd2fe885507005f88626f01aca6c310`;
single caller `92f32cd8d4620b14529d22eac654837098ab75126a9360c465944076d160ca7f`;
raw-scalar drop `92c8934f634aeb83b16e3f357352a0fe8a6d4ab1a57bd152afb0f0253ed1a1e8`.
Only private review evidence was written; no root source edits, builds, caches
or servers were used by this reviewer.

Correction source `f04f7a512eaaa7c24b7f20d3e30f5a22a6a90f84` passes preliminary
source review. `ladder` now returns unit and writes into a caller-preconstructed
`SecretFields([zero;2])` before its local guards drop. Its entire arithmetic
prefix was mechanically compared with `8ce53e03` and is unchanged; only final
output assignments replace the returned tuple. The caller's guard exists before
entry and remains alive through either inversion/output path. Receipt source
SHA-256 `5ce3653368b5c88049a23c293de2e787edd76eb5695d79b5186d29746d08ef10`
was checked. This addresses the observed staging cause at source; the corrected
artifact still must demonstrate direct guarded destinations and no new unwiped
stack region. The unfixed G8 artifact above remains rejected for X selection.

The first correction artifact, `r11-fixed-candidate-20261026`, was published as
prepared SHA-256 `faa640836c1817dcf0ecf89d229160ef457f2189f539adefb98a4c21eb867d8c`.
Its source/functional checks pass, but the compiled erasure gate still fails:
ladder 1673 now has a 2,528-byte frame and reuses one 160-byte staging region
at frame[2368,2528) for both whole-Fe assignments. Copies at raw `0x1f06ff`
and `0x1f079e` transfer x then z from that region. The unchanged 148 final
zero-vector stores still cover only frame[0,2368). Body SHA-256 is
`9b55caf7c94304af903077e4c556750ea6ec4fd1ab7dd400aae78717236e7ef3`.
The caller's guard itself is correct: both agreement functions pass frame+160
as the output array, then unconditionally clear its twenty vectors at offsets
160..464 after the inversion-mode join and before the 128-byte scalar drop.
Thus the remaining failure is the ladder's aggregate-copy scratch, rather
than a missing caller drop.

Second correction source `065af1cc2e21a4043cbf495016d9c6ff1f4209e2` changes
only those two assignments into ten fixed interleaved vector stores to the
same caller-owned fields. Source preliminary review passes; actual absence
of the 160-byte compiler scratch remains a new-artifact gate.

Reusable bounded extraction is saved privately in `review-x-wipes.py`, with
`review-wipes-g8.json` and `review-wipes-fixed1.json` receipts. The script checks
raw/prepared body equality/origin hashes, frames, tail-copy contexts and literal
zero-store ranges; it writes only with explicit `--out`. Its linear local-value
tracking is deliberately not a general taint/control-flow/stack-bound proof.
The reviewer separately checked zero definitions, branch counters and the
caller mode-join/drop order. Script SHA-256:
`1ec1aad5166947f230255acf1839e28f19469809b63a25158603b6fb84278f68`.

Final corrected artifact `r11-final-candidate-20261026`, prepared SHA-256
`b451c7c3eaf1b8520cead143bbce9a68f99b37da771ecae5dddcd6108acb7eb3`,
passes the bounded compiled erasure gate. Its archived X parent exactly equals
`065af1cc`, SHA-256 `560a840d9dedd2031d6c393879e4fc5173e51fea44289b6acae7a42158d019c5`.
Ladder 1673 body SHA-256 is
`c2a9218ef9b5ebc93eb25ab37f1cf73c86b4410b41188d87486340fcb968f3ca`.
Twenty direct v128 stores write output-argument 2 at offsets 0..304; there are
zero bulk copies, zero calls and no aggregate return staging. All 148 local
zero-vector stores still cover the complete secret region frame[0,2368).

The final frame is 2,512 bytes, rather than 2,368: its remaining 144 bytes are
public decode storage, not a secret spill. The four-record decode loop reads
public argument 1 and writes four 40-byte field values at frame+2352+counter,
with public counter 0/40/80/120. All 33 direct accesses above offset 2368 occur
in decode/packing before the first secret-dependent mask loop at raw
`0x1e80ea`. No secret-round or return-stage access uses that high region.
These source/ABI-specific contexts and all twenty direct output stores are
preserved in `review-final-detail.json`; this classification was manually
corroborated, not inferred merely from the frame size or wipe count.

Both caller bodies are byte-identical to the first-correction artifact:
agreement functions 1672/1675 retain the unconditional twenty projective-vector
wipes at frame offsets 160..464 after the mode join, before the unchanged
128-byte scalar drop. Inverse, all three outlined power helpers and the raw
scalar-drop bodies are also byte-identical to the already inspected versions.
The ladder retains its three public-counter backedges and vector masks, without
`if`/`br_table`; original field bounds and arithmetic source remain unchanged.

Final gate receipts are `review-wipes-final.json` SHA-256
`da48e20d500d2b901bc1624aae40ebea0f6986c6340002bc4ff163bf6b1f3502`
and `review-final-detail.json` SHA-256
`3228549c671a2d87d0b030e1e3369ff4a98fb8c8c352f003d249a4543d7721d6`.
The two earlier artifacts remain rejected for X selection. This final gate
covers the inspected Wasm buffers/control flow, not arbitrary JIT registers,
general taint propagation or an exhaustive security audit. Actual whole-call
costs and the matched live interoperability matrix remain the owner's evidence.
