# R12 independent Schnorr review and ranked ideas

Base `21a7c93054a3e70ba25b143781ea140913225051`, SDK
`33f54b62b46a6693ff6e193a752e052eaa124884`. Measurement baseline is immutable
`r11-final-candidate-20261026`, prepared SHA-256
`b451c7c3eaf1b8520cead143bbce9a68f99b37da771ecae5dddcd6108acb7eb3`.
This lane edits only private review evidence, never runtime/source/build caches
or servers. Advice below preserves exact independent sG-eP=R equations, complete
external validation and full XY nonce comparison, legal zero s/e and fresh
incoming-key preparation. No probabilistic aggregate or signer/result cache.

The fresh N100 profile is `crypto/bench/results/r12-profile-independent100-20261026`:
whole 165,961,312, body 161,744,487, page charges 960,000. Its owner reports zero
observer overhead/unexplained ledger charges. Field multiply contributes
70,046,280 over 97,830 entries, square 59,628,492 over 110,628 entries: 716/539
priced units including entry minimum 1. Static baseline disassembly independently
reproduces their 715/538 original-operator body weights. These are complete
profile-attributed charges, not native wall times or isolated endpoint savings.

Rank 1, fresh scalar preparation: the current NativeVerificationTable computes
eight odd Q multiples with complete arithmetic, then batch-normalizes with one
field inverse per incoming key. The scalar worker is replacing this with a
private global-Z/isomorphic-curve table, while retaining original curve types
outside that implementation. It can remove approximately 254 squares and 11
multiplies per key (about 145k priced field-body units before accounting for new
preparation/scaling work). This is an arithmetic estimate, not a measured gain.
Simple Jacobian full additions alone are not automatically cheaper than the
existing complete formula; the mixed-add/global-Z construction is the useful
part. Generic projective-table additions also trade away mixed-add efficiency.

Primary reference: libsecp256k1 commit
[`1b4181f93f7a53639223ced4c347d0d0d2c2ff9c`](https://github.com/bitcoin-core/secp256k1/tree/1b4181f93f7a53639223ced4c347d0d0d2c2ff9c),
[`ecmult_odd_multiples_table`](https://github.com/bitcoin-core/secp256k1/blob/1b4181f93f7a53639223ced4c347d0d0d2c2ff9c/src/ecmult_impl.h#L64)
and [`gej_impl_add_zinv_var`](https://github.com/bitcoin-core/secp256k1/blob/1b4181f93f7a53639223ced4c347d0d0d2c2ff9c/src/group_impl.h#L691).
The first uses an isomorphic curve and Z ratios to prepare odd multiples without
an inverse; the second adds an ordinary generator-table point with a known Z
scale for 9M+3S rather than ordinary mixed 8M+3S. The source remains MIT licensed.
Fetched exact source SHA-256: ecmult_impl.h
`4fba54d427015fe9e552732c281e4b33083b8340a5383875e1f03af2b2bf234e`;
group_impl.h `8ec8e7eb698346114cdeef81a769c55ba8e54764d7f183a56e887c0125e1eb71`.

Independent review invariants for this adaptation: if C=Z(2P), L is the last
isomorphic-table Z and D=C*L, aligned Q coordinates represent x(Q)*D^2,y(Q)*D^3.
Generator addition may use az=acc.z*D for its U/S calculations, while resulting
Z is acc.z*H, without applying D again. Identity accumulation needs scaled
generator XY and Z=1. Final full nonce comparison uses R.x*(acc.z*D)^2 and
R.y*(acc.z*D)^3. The beta endomorphism commutes with this scaling. Every main
accumulator identity/equal/opposite case must remain handled. During preparation
C is nonzero because validated secp256k1 has no finite order-two point, and H
is nonzero because odd multiples 1P..13P cannot equal ±2P in the prime-order
group. Private transformed coordinates must never masquerade as validated
original AffinePoint values. These orientations were sent directly to the owner.

Rank 2, independent four-lane arithmetic: group four separate verifier equations
in the existing SIMD field, retain four accumulators and four final XY results.
First use fixed groups as a correctness control. For N100, all doubles are dense
but sparse wNAF additions can waste most lanes. An optional public scheduler can
pack nonzero mixed-add jobs across all records, with four distinct destination
IDs, while preserving each record's double-then-add phase before its next bit.
Addition order may change within one public equation; no equation coefficients
are combined across records. Prepare every Q table inside the call, including
normalization, and retain scalar tails/error semantics. Point4 return/assignment
copies and gathering costs must be inspected in emitted Wasm. The worker owns
this separate lane; no shared Jacobian/source edits were made by this reviewer.

The occupancy warning is material, not just a constant factor: present vector
M/S bodies cost 1437/1145 versus scalar 715/538. A vector mixed add therefore
costs about two scalar mixed adds. A naive separate-term union of four fixed
wNAF streams averages about 1.2–1.3 active records per addition at G8/Q5.
Mixed additions can become more expensive despite dense doubling savings.
Cross-record job packing is the path to the dense roughly-twofold arithmetic
ceiling; neither four lanes nor a target flag imply a fourfold whole-call win.
These approximate occupancy calculations were sent to the implementation owner;
actual cohorts and complete calls must establish the result.

The frozen quad implementation already improves this case by draining each
record's next G/Q job into its fixed lane, rather than issuing four separate
term-union additions. Its generator width is 12. The warning above describes
the naive design, not a measured result for this candidate. Root authorized
the bounded quad screen first; larger scheduling changes await that evidence.

Rank 3, verifier-private scalar 75-product multiply: feasible, but its ceiling
is modest. Current Wasm64 GFp already selects the 10x26/u64 backend. Its emitted
multiply contains 111 i64 multiplies: 100 convolution products plus 11 reduction
constants. Square already contains 66: 55 symmetric products plus 11 constants.
Thus a 55-product source square does not newly remove 45 executed products.
The established SIMD adjacent-pair Karatsuba identity can save 25 scalar products
but needs signed differences and reconstruction. Its arithmetic-only estimate
is about 22 native-priced units per multiply before local/copy effects: roughly
2.15M units over the observed N100 multiply population, about 1.3% of whole cost.
A single new 40-byte bulk copy costs 140 plus its surrounding instructions and
can erase this saving. Exact compiled bodies and complete calls must decide.

Keep this kernel isolated from generic/secret FieldElement operators. A private
public-field module plus crate-private 10x26 limb bridge can expose public_mul
and public_square only to PublicJacobian/verification code. Input magnitude <=8
and output magnitude 1, exact 19 convolution coefficients and old carries must
remain proved. Signed difference products fit i64, but E+O can exceed i64::MAX:
do not perform reconstruction by blindly casting that sum to signed arithmetic.
Unsigned wrapping_sub of the signed two's-complement result is valid only with
the existing exact nonnegative <2^64 coefficient proof. Native tests must execute
the actual new raw kernel, not merely a native fallback. Coordinate with the
scalar owner: its global-Z child does not edit shared PublicJacobian/GFp, but
would require explicit routing to benefit from a separate public-field kernel.

Rank 4, GLV/scalar bookkeeping only if the profile justifies it. __multi3 is not
called by the two GFp kernels: both are straight-line native u64 operations.
In b451, WideScalar::mul_shift_vartime has 16 static __multi3 calls and
WideScalar::reduce_impl has 14. decompose_scalar calls two mul_shift routines and
three scalar multiplies. Any targeted public scalar rewrite must preserve exact
rounding, full-width GLV signs/carries and legal zero scalars, and stay outside
secret scalar arithmetic. Its measured share bounds the possible whole win.

Lower priority, intra-point SIMD: field-operation dependency rounds and packing
make this less clear than four-record SIMD. For example, mixing two squares and
one multiply into one vector multiply costs a full vector multiply and discards
the cheaper square identity; gathering/extraction can consume the nominal gain.
Only pursue a concrete dependency schedule with priced moves/carries included.
Large duplicated SIMD generator tables are also unattractive: reuse the existing
compact immutable G prefixes and measure exact page admissions/stack/heap shape.

Formula reference: the
[EFD a=0 Jacobian database](https://www.hyperelliptic.org/EFD/g1p/auto-shortw-jacobian-0.html)
lists the established double, mixed and full-add families. Its M/S operation
counts are algebraic comparisons, not IC instruction predictions. Runtime
pricing remains pinned PocketIC 16.1.0 binary `6a9a75ad...`, catalog `593a25a7...`,
matching instrumentation.rs SHA-256
`da5f8f0637fe34d611755b5d89d6497458846aa15f8f9f148fa28318592c02da`:
scalar i64 multiply/add/sub 1; exact widening extmul 1 per half; full i64x2.mul 4;
Wasm64 scalar/vector loads and stores 2; shuffle 3; bulk copy/fill 100+byte length.

Candidate source and bounded emitted reviews are recorded below. Remaining
selection gates include all point/scalar/hint/message checks, exact
per-record verdicts through mixed failures/tails, native independent oracles,
fresh N1 plus N100 whole/body/pages and matched bidirectional live interop.
Unchanged secret X and unrelated algorithms should retain source/body hashes
where relocations permit; distinguish call-index shifts from arithmetic changes.

Frozen source review: scalar
`44a24b98439313c9ae1ec59cbc00495335a3d624` and independent SIMD
`a72a349122e8b07d839d37a547de0074ead86254` both pass bounded preliminary
source review. No introduced validation, equation or field-bound defect was
found. This is not an exhaustive audit or compiler/constant-time proof.

The scalar table's seven ratios are Z[i+1]/Z[i]. Backward multiplication uses
ratios[i] for row i, producing exactly L/Z[i], including the first row Z=1.
Table scale is C*L; G additions and both final R coordinates use that same
orientation. Generator-on-identity uses scaled XY and Z=1. Finite generator
addition scales only its temporary az, then uses the original accumulator Z
for the output, so the common scale is not applied twice. Endomorphism images
retain that scale. The private coordinate types do not cross into ordinary
AffinePoint constructors. Zero s/e, identity results and opposite-Y targets
remain exact full-equation cases. The constructor's impossible C/H failures
return false rather than admitting an invalid table.

Bounds remain those of the existing formulas: X<=6,Y<=3,Z<=2; mixed H<=8,R<=5.
Each ratio-product multiplication has operands <=1 and <=8, then square/cube
outputs have magnitude one. Aligned XY and beta images have magnitude one.
Generator az and final corrected Z are multiplication outputs of magnitude one.
Final X/Y differences stay <=8/5. The proof of nonzero preparation ratios uses
only the already validated prime-order nonidentity P, not a weaker parser.
Main-loop identity/equal/opposite branches remain implemented independently.

The SIMD helper assigns one immutable record to each physical lane. At every
bit all four double, then each lane drains G0,G1,Q0,Q1 in order before the next
bit. Different term kinds can share a vector operation; no destination or term
is combined between lanes. Negative bits are rebuilt each wave. Exhausted lanes
use true affine identity inputs, whose established point formula preserves their
accumulator. Final masks require a finite accumulator, finite nonce, full X and
Y equality, and nonidentity original P. Zero s/e remain legal. All field/point
arithmetic is the existing checked four-lane implementation, with final
comparison differences <=8/5. Typed identity P uses a finite dummy Q only for
preparation and is explicitly masked out of the result.

The packed four-key factory calls begin, appends four freshly admitted keys,
then finishes before any lookup. Old Ready rows cannot be reused; every row
and digit array is overwritten, even if a caller reuses workspace storage.
One field inverse normalizes all four keys' odd multiples. The new outer API
preserves each single API's shape -> P/R hint -> s -> challenge order and its
row-local error index zero. Malformed/P-only rows do not stop later records;
admitted P+R rows are grouped across their original indices, results are mapped
back exactly, and remaining1..3 rows use the scalar exact equation. Initial
count/output-capacity failures leave outputs unchanged; suffixes are untouched.
This is composition of single-record admission limits, not aggregate acceptance.

All source and native-log receipt hashes were independently checked at
`single/crypto/tmp/r12-single/global-z-receipt.json` (33 batch/60 secp tests,
official19, fresh100, full scalar bits, all odd signs/lambda images, high field
nonce X) and `independent-simd/crypto/tmp/r12-independent-review.json` (37 batch/
58 secp, 512 complete-group equations, official19, exact errors/tails through500,
Noble100 with66 true/34 false). Native workspace size 12,248 is a host fact only;
the canonical target's storage_bytes(), stack frames and page charges remain
measurement gates. No reviewer native build or server was run.

Root's combined integration was read: default checked Some(R) and admitted SIMD
tails use global-Z G8. A separate never-inline endpoint helper is selected only
for N>=4 and uniform present P/R hints, preserving the N1/P-only frame. Workspace,
descriptor/result vectors and their drops remain inside the timed call; the
reported fixed storage_bytes() excludes those vectors/transient frames and must
not be presented as total peak memory. Per-row errors and every verdict are
retained, individual_checks advances by N, and aggregate scratch accounting is
additive on failure fallback. Exact emitted mapping, target workspace bytes,
unchanged X/control bodies, live errors and full whole-call costs were retained
as separate canonical gates rather than inferred from native timings.

The optional scalar follow-up `4aa5344db027705b5c928806273792b91647a727`
also passes source review: exactly four inline(always) attributes on double,
add_generator, matches_original and Table::new, with no arithmetic, API or
validation change. Removing attributes and whitespace gives the original
44a24b98 source. Its source SHA is
`5ead1912e7bf8874bd55ba158c2e4239d1a96cecb665e134abdd8a15fc28a255`.
The initial combined screen below uses 44a24b98, not this follow-up. Inlining
may remove public coordinate/table return copies but can increase code or stack
costs; it has no assumed win before canonical measurement.

Canonical emitted review passes on `r12-combined-candidate-20261026`, prepared
SHA-256 `02dcf876dc9892d277ee023c7abb193d5143c925dfe48465ea1efa545df20b19`.
The archived global-Z source is exactly the reviewed 44a24b98 hash
`5868fa95641071db84a9e1b42f9bb51fc202d7529b66eb7303e1acc06bb72e83`;
the quad source is exactly the reviewed a72a3491 hash
`cfe8fc15f68dd45a1e6730624bb2f0bd4135064513d02cd138be011305c7cb8d`.
The integration archive also pins the new caller and benchmark helper. Raw and
prepared body bytes match their origin receipts for every extracted function.
Owner native329 and full source-freshness receipts remain separate evidence.

Global-Z verify is function1772, frame4096; Table::new2135, frame5056;
add_generator2158, frame656; matches_original2159, frame160. Their compiled
call paths contain no coordinate-field inverse. Table construction retains the
seven mixed steps and ratio-product alignment; the final matcher retains four
field multiplications and one square, with X failure returning false before
the Y comparison. The copied established double may be deduplicated to the
PublicJacobian::double symbol; this does not change the private scaled types.
Static bulk-copy sizes expose a possible attribute-only opportunity: verify
has 1400x1,124x5,120x4 bytes; construction has120x8,124x1,1280x1,1400x1;
generator addition has one124-byte return copy. These are static sites, not
dynamic copy totals or measured savings.

The independent quad is function2153, body30,743 bytes and frame5328. Point
formulas are inlined into it. Its field helpers contain actual Wasm SIMD128
unsigned/signed widening products, rather than an inference from target flags.
There is one outlined field-invert call in the fresh four-Q preparation.
The main scalar-bit loop retains per-lane job cursors and complete identity
handling; final vector X and Y zero tests retain finite/nonce and original-P
identity masks before emitting four separate booleans. No496-byte Point4 bulk
copy survives. Its44 static copies are84x25,80x3,120x8,840x1,774x2,1344x1,
232x4, in preparation/equation/table handling. There is no claim that their
static counts equal execution counts.

The never-inline benchmark helper is function157 with frame10,656. Its literal
10,592 is added to report.workspace_bytes at raw0x281c1. This independently
agrees with two Wasm64 DWARF declarations (size0x2960, alignment8), not native
12,248. The API wrapper frame is480. Dynamic descriptor/result allocations,
their drops and fixed workspace initialization occur inside the helper. No
cumulative stack bound or complete peak-memory claim follows from these
individual frames. The N1/P-only source gate remains outside this helper;
actual report/call counts and page charges belong to the measurement receipt.

Both ordinary scalar GFp helpers and the existing SIMD field multiply/square
are byte-identical to b451. Scalar multiply still contains111 i64.mul, square66;
SIMD multiply has50 unsigned and25 signed low-half widened products and the
same high-half counts, square55 unsigned in each half. Each vector helper also
retains22 full i64x2.mul for folding constants. This confirms the original
field arithmetic and the priced-copy concern; it does not establish whole-call
speed by itself.

The reviewed secret X source files are identical to b451. Its ladder body
`c2a9218ef9b5ebc93eb25ab37f1cf73c86b4410b41188d87486340fcb968f3ca`,
scalar drop and three fixed-power bodies are byte-identical. Ladder frame2512,
no calls/copies,148 final literal-zero vector stores over[0,2368), and the
previously classified public144-byte frame tail are retained. Inverse frame1920
differs only in six resolved function-call indices; its wipe sites and fixed
loops match. Each caller frame1232 differs only in36 resolved call indices and
five static-data relocations: the same40-byte F::ONE and a panic Location with
identical filename, length, line and column. The relocated data bytes were
read from active data segments, not assumed equal from source alone. Caller
guard writes,20 projective zero stores and the128-byte scalar-drop call remain
in the same control-flow sequence. This is a scoped preservation check of the
prior qualified wipe contract, not a general compiler taint/constant-time proof
or a claim that every frame byte is zeroed.

The G table moved from1,843,968 to1,845,520. Its G8 prefix occupies128x84=10,752
bytes and remains wholly within64KiB region28 in both artifacts. Thus a new G8
prefix straddle does not explain any N1 page-charge change in this candidate.
No alignment edit was made. A future repr(align(16384)) on the whole immutable
2048-entry table can add8192 trailing padding plus up to16383 leading bytes;
it is not merely a leading-padding change and requires actual admission costs.

Bounded machine-readable evidence is `review-compiled-combined.json` (SHA-256
`4e161d789da1dd42f63dedb63d0ab7f41e75d142177b5a5675ac716ff8dee835`),
`review-x-combined.json`, `review-x-relocations.json` and
`review-x-static-relocations.json`, with selected disassemblies named by raw
function index. Scope is source invariants, selected function/body mappings,
static opcode/copy/frame facts and bounded X parity. Functional interop,
invalid/mixed/error/tail execution and exact whole/body/pages are measured
independently; no new reviewer build, server or performance experiment ran.
