# R13 independent Schnorr profile, IC pricing and source review

Read-only reviewer lane at root f9892f331ff093f9cf934ec9d9491ce2c915e045.
Baseline is selected4c5fe56cefa64a2a58582f2b20b065508e99b038648cf870a194338334b80295,
using the actual final R12 profiles for independent N1/N100. No root source,
SDK, build/cache, compiler, server or runtime was changed by this lane.

## Complete attribution

`baseline-profile-review.json` independently reconciles every recorded block,
function entry and dynamic length charge. N1 has75 executed physical functions;
N100 has85. Both complete ledgers reconcile with zero observer delta and no
unexplained instructions. Source attribution queries only top200 blocks and
physical stack details are bounded/truncated; those limits do not erase charges
or limit entry counts. Leaf entry minimum1 is included in prices below.

**CSV selfInstructions already includes dynamic bulk lengths.** The following
self totals exclude callees. Static+dynamic is shown only as a decomposition;
do not add dynamic lengths to the displayed self total again. In particular,
kernel23.290M is19.733M static+3.557M length charges, not26.848M. This correction
was sent to root and both owners before freezing this evidence. Whole/body/page
views overlap and no control or page subtraction is used.

| N1 physical function | Complete entries | Self instructions |
| --- | ---: | ---: |
| Scalar Fp multiply |975|698,100|
| Scalar Fp square |882|475,398|
| Global-Z verify |1|120,544=87,098+33,446 bulk|
| Public Jacobian double |130|91,725=91,105+620 bulk|
| Global-Z generator add |29|18,020|
| Global-Z table construction |1|13,984=9,144+4,840 bulk|
| Width5 recoder |2|13,676|
| SHA256 two-block compression |1|9,839|

N1 whole2,039,363 comprises1,515,422 static+39,593 dynamic+4,348 API+480,000
pages. M/S alone is1,173,498,57.54% of whole. No coordinate inverse executes.
This is the fixture profile, not the mean of100 different separate updates.

| N100 physical function | Complete entries | Self instructions |
| --- | ---: | ---: |
| SIMD Fp multiply |22,713|32,661,294|
| SIMD Fp square |22,025|25,240,650|
| Dense16 kernel |7|23,290,497=19,733,329+3,557,168 bulk|
| Scalar Fp multiply |13,605|9,741,180|
| Scalar coordinate normalization |12,956|3,355,604|
| Width5 recoder |200|1,325,628|
| Complete homogeneous Q-table add |700|1,293,600|
| Scalar Fp square |2,385|1,285,515|
| Digits::new |100|1,190,924=1,036,124+154,800 bulk|
| Outlined select_word closure |7,082|1,118,956|
| SHA256 two-block compression |100|983,900|
| Outlined negate closure |4,934|897,988|
| Outlined from_lane_refs closure |3,580|647,980|
| Coordinate inverse, own instructions only |7|64,113|

N100 whole111,775,874 comprises106,474,593 static+3,987,578 dynamic+33,703 API+
1,280,000 pages. Vector M/S is57,901,944 (51.80% of whole); scalar Fp M/S is
11,026,695. The latter mainly serves fresh preparation/validation/inversion,
but a flat physical-function ledger does not separate their inclusive trees.
The inverse's64,113 is its own loop/call overhead, not its total cost: its leaf
M/S work appears in the scalar fields. Kernel self likewise excludes all field
callees. Complete-group add is12M; double is6M+2S in the current homogeneous
type. These operation counts were counted from the local pinned formulas.

There are6,378 queued affine conversions. The12,956 serial normalizations equal
2*(6,378+100 nonce conversions). Their535,752 total84-byte point-copy length
charge is separate from the statically prepaid100 per copy and surrounding
instructions. The generic GLV-specific old cost is26,562/record before small
wrappers:2*517 decompose+6*581 scalar Mul+6*679 reduce+4*649 mul_shift+
244*63 __multi3. Whole-endpoint __multi3 includes other users and is not expected
to vanish merely because this public preparation stops calling it.

## Ranked opportunities

1. Finish persistent SIMD accumulator blocks, then remove repeated canonical
   affine conversion on the exact trusted prepared paths. Persistent blocks
   target129 rounds of row unpack/repack and Point4 return copies. Root's
   transposed candidate implements this part; actual whole costs must decide.
   Separately, fresh NativeVerificationTable rows are canonically normalized,
   fixed G entries are canonical, and admitted even nonce Y comes from checked
   bytes. A private canonical-limb import at those known sites could avoid up
   to3.356M serial normalization work/N100 plus converted-point traffic, without
   adding a duplicate generator table. Generic from_affine must keep its current
   normalization: a valid AffinePoint can retain noncanonical Y after negation.
   Preserve all external byte/curve/even/scalar checks and test p-boundaries,
   negated typed points and exact wasm32-limb extraction. No prior-call cache.

2. Vectorize fresh Q-table construction using a private homogeneous4 carrier
   and the same complete RCB formulas, then the same within-call normalization.
   Do not mix homogeneous x=X/Z,y=Y/Z with public Jacobian x=X/Z²,y=Y/Z³.
   Existing700 scalar complete adds and100 doubles could replace four records'
   work per vector. With leaf716/539 scalar and1438/1146 vector, the field-only
   estimate is700*12*(716-1438/4)+100*6*(716-1438/4)+100*2*(539-1146/4)
   =3,259,000 units before packing, carry/linear operations and code/frame fees.
   Prefix/reverse normalization might also vectorize but is not included in that
   estimate. Keep one fresh inverse per admitted chunk, complete exceptions,
   full table rebuilding and raw-output tests. New scratch could add160k per
   newly touched writable64KiB region; no target allocation saving is assumed.
   Primary formula source is [RCB2015/1060](https://eprint.iacr.org/2015/1060),
   whose complete laws apply to prime-order short Weierstrass curves; the local
   projective source explicitly names Algorithms7/9. Existing projective and
   field bodies provide the exact local implementation/bounds reference.

3. A narrow IC-specific field experiment: use widening u32 multiplication for
   bounded rr0 reduction factors instead of full i64x2.mul. The installed field
   multiply/square each retains22 full i64x2 multiplies for eleven four-lane
   folds. Their masked u0..u8 inputs are<=2^26-1; final converted carries must
   retain the existing independent<=u32 proof. One Word narrow shuffle costs3,
   two extmul halves cost2 versus two full64 multiplies costing8. An optimistic
   net33 units per M/S invocation is1,476,354/N100. This is conditional: LLVM has
   folded previous constant forms back to full64 multiplication, and additional
   conversions/local traffic can erase it. Compare exact emitted leaf weights
   before any PIC run; preserve every existing magnitude/output bound and keep
   secret field arithmetic untouched. This is a smaller ceiling than layout
   and repeated normalization, not a recommendation for a new general backend.

4. For N1, co-locate or construct all hot public constants within an already
   paid G region, rather than only optimizing arithmetic. Saving one read-only
   region would remove80k,3.92% of this fixture whole cost, but every read of that
   region must disappear. Exact current first fault in RO27 is origin938764,
   fn1774/body161/raw0x2241d4, `v128.load1801888`, attributed to
   batch/src/lib.rs:188 `let mut state=CHALLENGE_MIDSTATE`. Its32 bytes occupy
   [1,801,872,1,801,904). This is not proof that moving only the SHA midstate
   removes the fee: the live scalar table/double code also references constants
   around1,820,432..1,820,832 in that region. Source-local constant placement or
   immediate construction must avoid generic secret/runtime edits and must be
   verified against every executed source block. Link padding can move G10
   across a region; no SDK/runtime/page-accounting change is proposed.

The new G10 screen is a concrete smaller N1 step: signed width10 reduces roughly
2*129*(1/9-1/11)=5.2 generator additions relative to G8 while512*84=43,008 bytes
still fits one64KiB region at the linked address. G12 remains appropriate for
bulk: G10 would add roughly361 generator jobs/N100, much larger than160k saved
read-only fees. These are density estimates, not performance evidence. The owner
measured G10 fixture1,989,967 whole/480k pages vs2,039,363 on4c5f, three identical
samples; N100 remained exact. Full qualification is root-owned.

Do not repeat the rejected four-attribute scalar inlining. Also do not interpret
the EFD's3M+3S+two fourth powers as a3M+3S executable doubling: the powers still
cost operations. Current2M+5S is the database's low-M a=0 Jacobian choice. A
3M+4S rewrite trades a square for a more expensive multiply before linear/copy
effects; cached Z²/Z³ similarly replaces S+M with2M per update. Neither has a
clear arithmetic win at current prices. [EFD](https://hyperelliptic.org/EFD/g1p/auto-shortw-jacobian-0.html)
provides formula assumptions and explicit operations, not IC costs.

## IC contract and source gates

PocketIC16.1.0 binary6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6,
catalog593a25a7fca34ea95347c764ae7d87034c3ae7267796490c3daef528cfe9d8f8.
The local read-only instrumentation.rs still hashes
da5f8f0637fe34d611755b5d89d6497458846aa15f8f9f148fa28318592c02da,
matching the archived compiled source. Scalar integer multiply/add/shift1;
vector32 add/sub1, shifts2, mul2; full i64x2.mul4; widened32→64 multiply1 per
half; swizzle1; shuffle3; Wasm64 loads/stores2; bulk base100+length; each region
access/dirty80k. Prices are prepaid IC units, not native latency. Source flags
alone are not SIMD evidence. Byte swizzle follows the existing
[WebAssembly SIMD semantics](https://webassembly.github.io/simd/core/exec/instructions.html):
each unsigned selector>=16 returns zero, supporting full-lane byte controls.

Source gates093ce61a(G10),3fa8619c(public split),31d49eff(transposed rows) and
9b49b597(SIMD split consumer), plus root's thin batch split delegate, pass
bounded review. The complete signed GLV rational envelope stays below2^128;
bit383 rounding and all limbs are retained. Signed128 byte order and width5/12
recoders preserve129 positions. Table/Point formulas, full XY relation and
external validation are unchanged. The root delegate removes duplicate runtime
GLV bodies while retaining generic/reference and329 integer-vector tests.

The transposed selector maps one whole u32 lane using consecutive byte indices;
inactive bytes zero, then Ylow1/infinity restore true identity. Gather OR has
exactly one source per active destination lane. Scatter bitselect preserves
every untouched limb/flag even when several unique IDs share a block. u16 packed
four-bit IDs are exact0..15. Private scheduler bounds/distinctness, collision
flushes and end-bit barriers remain unchanged. All four blocks reset per chunk;
only real prefix blocks double and only real outputs emit. Worker structural
oracle47,297 ordered plans equals sum P(16,k),k0..4;625 word selectors exercises
all aligned/zero controls, including high-bit limbs. Mock doubling is explicitly
not the arithmetic oracle; real curve suites retain512 complete equations and
136 partial prefixes. Canonical target alignment/copies/pages remain gates.

G10 canonical1d128e981ddf8083da94705bdfbfba01f13d5692c5e0f90ae1bdcddc5ffa7abe
has actual G base1,846,336; prefix end1,889,344 remains region28. The compiler
automatically inlined its single-use verifier into verify_single_at1791,
frame4656/body9029; W8 remains outlined for typed tails. Existing windows1023,
threshold512/step10 are emitted. All eight reviewed X ladder/inverse/caller/
drop/power bodies are byte-identical to4c5f with identical frames/wipes. The
combined GLV/layout artifact needs its own final emitted gate; that statement
does not extend the G10-only result to later codegen.
