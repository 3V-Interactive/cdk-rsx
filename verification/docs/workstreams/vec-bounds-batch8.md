# Native sparse byte admission (B8-3)

This work checks the actual query-only `VecBounds` adapter from SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. It changes no SDK code, layouts,
production checks or runtime instructions. The SDK receiver stays `Copy`; it receives no
`ResourceBacking`, payload authority or growth model.

## Contract and owning caller

The checked shadow of `RetainedBounds::contains` preserves its exact executable
body under strict erasure. It accepts an ordered byte range inside the view’s
page extent, derived from the actual Vec by the owning caller, when that range
lies wholly inside the 512-byte root or its projected payload pages are all
Store-owned. Windows containing control bytes, Runtime bytes or free holes are
rejected. End-at-root and empty ranges retain
exact production semantics: an empty range at a page boundary touches no owner;
an empty range inside a payload page still queries that page. Arithmetic uses the actual
64-KiB page and production metadata table geometry.

`Pool<VecBounds>` uses the same checked packed-owner query helpers as the generic
page-pool proof. A checked provider admission lemma derives the concrete
BorrowedBacking bound inside its existing transparency scope from the real
caller’s pointer, count, lengths and initial all-false cleanliness sequence. It
adds no axiom, saved-image assumption or resource model. Three small pure lemmas
isolate installation owner-word geometry, a concrete refusing page and one
Store-page acceptance case. A real metadata-only `Perm` binds the actual Copy
receiver base;
the root and payload permissions remain separate. A four-page owning caller
constructs the byte Vec, derives its page count from its actual length, obtains
a real whole-image permission, splits root/metadata/payload, executes checked
initialization, marks one Store and one Runtime run, validates the resulting
saved authority, installs Store and executes exact admitted/rejected queries.
This constructs a reachable valid image using actual private implementation
helpers; it does not prove a complete public allocation history.

## Trusted boundary and target

The target is native 64-bit little endian. Imported core proofs retain their
explicit raw-pointer and provider/stdlib premises. The new concrete raw read
bridge has the byte-for-byte production `read_unaligned` body and requires the
separate metadata token at the correct origin; this primitive semantics is
trusted. Staged algorithm methods are comparison targets: the checked query
calls checked shadows, and the runner refuses unchecked whole-`contains` callees.
The actual `control_ptr` inside the exact raw-read body belongs to that declared
primitive boundary. The query proof additionally declares the usual mathematical law of
`usize::div_ceil(rhs)` for nonzero `rhs`. This is an explicit standard-library
arithmetic premise, not an assertion that existing `ceil32` qualification covers
64-KiB division. Rust/Creusot permission and slice primitives, compiler correctness,
raw provenance and the host architecture remain trusted boundaries.

Neither query admission nor a returned `Copy` descriptor grants a payload
reference. The query theorem creates no callback or payload loan. There is no
Vec relocation, Wasm RuntimePages, growth, release or arbitrary-history theorem here.

## Direct byte callback route

The narrow source extraction retains the actual `VecMemory` declaration,
`bounds`, `check_range` and both `with_retained_bytes(_mut)` implementations.
Only the two relevant `Memory` trait methods enter this context. Strict-erasure
frontend translation succeeds, avoiding the previous `dyn RetainedBounds` region
frontend barrier. The runner labels this **unqualified frontend feasibility**;
it emits no producer ticket and does not solve/accept a callback contract.

The remaining physical bridge must relate the actual `Vec::as_ptr` observation
to the real owner token, prove `VecMemory::bounds`/`check_range`, end metadata loans
before the payload callback and prove exact input-window values, callback result
passthrough and byte frames. A normal callback `Err` preserves its writes; only
the host's trap boundary provides rollback. No trusted whole-`contains`, whole
`check_range` or whole-callback contract is added to the qualified query suite.

A finite native complement executes actual initialization/claims and reopen
validation, checks exact root/Store/Runtime/free/empty/overflow byte queries,
compares all bytes after an ordinary error-returning mutable callback and checks
that rejected mutable access never calls its closure. This is native execution,
not a generic callback/alias theorem.

## Qualification

At frozen factory `f9c97ac7d2a50e378b1b660585dbee1ce98162da` and the SDK source
above, the complete selected positive passes: **31 reports, 200 obligations, 1,093 prover leaves, zero open**.
The fresh whole-crate inventory includes the original core and all new reports;
only the 31 selected report bodies are claimed in this run.

The approved shared proof change is one erased assertion closing the validator’s
boundary prefix at `BOUNDARY_WORDS`. It changes neither its contract nor its
executable erasure. A separate exact validator run using the common runner’s
locally registered scope passes **1 report, 33 obligations, 171 prover leaves**.
This repairs the previously open nested-loop closing leaf at validation.rs218;
it does not relabel historical full-core evidence.

The false physical-origin control passes with all 31 reports/200 obligations,
1,094 closed prover leaves and exactly one open leaf. A separate diagnostic
replay locates that leaf at the real permission-origin assertion in the owning
caller (line 63), rather than a later query precondition. It replaces only the
actual query descriptor pointer with the same image’s payload origin.

The false root-boundary and root-frame controls also pass with all 31 reports
and 200 obligations, exactly one open leaf each, and respectively 1,094/1,093
closed prover leaves. Diagnostic replay locates the boundary failure at caller
line 65 and the frame failure at its final `image[0] == 0x5a` assertion (line 93).
The executable-body control is rejected by strict erasure at exactly the
`VecBounds::contains` shadow. The direct-byte frontend and finite native
complement both pass with the separate qualifications above. All **67** selected
runner/report/diagnostic/receipt tests pass.

Final outputs are retained for independent review only under the ignored
`verification/tmp/` of `playground/verification-20261105-08/bounds`:

| Check | Result directory |
| --- | --- |
| Positive | `vec-bounds-20261106T003712Z-positive-5f03ef46` |
| Exact validator | `creusot-20261106T003338Z-41167641` |
| False physical origin | `vec-bounds-20261106T004517Z-origin-eb167a6c` |
| False root boundary | `vec-bounds-20261106T005329Z-boundary-ade2f877` |
| False root frame | `vec-bounds-20261106T010132Z-frame-eed2844b` |
| Executable body change | `vec-bounds-20261106T010914Z-erasure-e9e8e4e1` |
| Frontend feasibility | `vec-bounds-byte-frontend-fb5a1bfe` |
| Finite native execution | `vec-bounds-byte-native-97a14ee5` |

`vec-bounds-final-pipeline.log` names each successful phase. The diagnostic-only
`vec-bounds-{origin,boundary,frame}-location/debug.log` files locate the three
intended rejected claims; they are not additional positive producer tickets.
These paths describe the frozen historical builds above, not a fresh build at
any later merge or source relocation.

The query crate has **21 unproved original/derive files and 26 goals**: the
core's 20 files/25 goals plus `VecBounds`' one generated `Clone` file/goal.
That extra derive is classified, not proved or silently dropped. The checked
Coma guard also rejects `VecBounds` derived program helpers and dynamic trait
constructors. A real Rust mutation calling `bounds.clone()` from the checked
client must fail that admission guard before any proof search; the ordinary
client uses Copy and does not call this unproved Clone. The
[physical review follow-up](../../../research/verification/reviews/physical-review-batch8.md) records the fresh guard
translation and its narrower qualification.

The runner captures the whole staged crate's fresh goal inventory, classifies
original/derive obligations explicitly, and verifies every selected main and
imported obligation rather than counting only main goals. Positive selection is
15 new report files and 16 explicit imported support reports. Independent false
origin, root-boundary and root-frame controls target the owning caller. The body
control changes the actual root-return branch and must fail strict erasure at
exactly the selected `VecBounds::contains` shadow. Process timeouts, source drift,
unsupported diagnostics and unrelated failures cannot count as expected rejection.

Run `python3 verification/tools/vec_bounds.py validator` and `all`, then
`byte-frontend` and `native`. Runner staging/audit tests are in
`tests/verification/test_vec_bounds.py`.
The [runner](../../tools/vec_bounds.py),
[actual query shadow](../../proofs/provider/creusot/vec_bounds_query.rs),
[owning caller](../../proofs/provider/creusot/vec_bounds_witness.rs) and
[checked admission](../../proofs/provider/creusot/vec_bounds_binding.rs) stay
outside product builds. Generated output remains ignored beneath
`verification/tmp/` for review only.

Historical development: the first accepted frontend at `2b24c069` was explicitly
unqualified. The first complete solver pass at `1174d03a` closed the query adapter
and selected support reports, but failed 13 owning-caller leaves; it admits no
completed suite theorem. Local proof visibility/resource cutpoints were repaired
before requalification. Later incomplete passes at `ee842a18` left six caller
leaves; concrete backing projections and the existing initializer/owner-frame
producer calls address those exact leaves. An incomplete `bbe0adae` pass closed
307/310 caller leaves; the provider-local cleanliness predicate, packed owner
geometry and explicit refusal witness were then separated into checked
cutpoints. The `eb8df949` pass left Store-page acceptance and the validator closing
leaf open; the final acceptance lemma and approved shared ghost cutpoint resolve
them. No runtime issue was demonstrated.
