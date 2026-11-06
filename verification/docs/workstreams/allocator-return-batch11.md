# Allocator final-page resource return — batch 11

B11-A starts at factory `c95e4ec5b0d82eb84187b0a608593aecadd28ad6`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Product code is unchanged.
Qualified code factory: `130d79279cbb7a89810b04ff4f72ca77d5d58ea8`, same SDK.
Root independently reconsumed all twelve original artifacts before this
notes-only closure. Precommit diagnostics remain distinct from this producer.

## Checked implementation and owning caller

The [runner](../../tools/allocator_return.py) selects the complete final-release
prefix of production `release_span`: actual page recovery, largest-bin lookup,
live-count decrement, zero-count branch, optional page unlink, exact one-page
PageSource return and early return. It excludes the nonfinal coalescing suffix.
The generated source specialization changes only the generic provider to the
concrete checked ReturnSource and names this fragment `release_final`.
Strict erasure checks that shadow and the complete actual `unlink_page` body.
Canonical reconstruction independently binds original SDK input and staged files.

The two admitted native64/little-endian states have one reserved [0,512) region
and exactly one issued span: order0 [512,768) in singleton page-bin7, or order7
[32768,65536) in singleton page-bin6. The remainder is the specified free forest.
The ordinary Heap `<2,1>` and band0 are formal scope. This is not a theorem
about constructing those states through arbitrary allocator histories.

A real PageImage supplies disjoint permissions for its typed 88-byte header,
424-byte reserved padding and 65,024-byte MaybeUninit payload. The private,
non-Copy SoleSpan carries all three loans. No other allocation capability is
issued by this caller. The scalar `live_spans == 1` is therefore not used to
manufacture physical ownership. Actual unlink and the checked source-exact
PageSource collector move the complete resource into returned slots once,
with the exact base/count. Current and ultimate permission identities travel
together; ending the loans rejoins the original PageImage.

Contracts preserve every modeled initialized value and initialization state in
the complete padding and payload, all named header fields except the required count
change, unrelated heap metadata and a separately owned arbitrary neighbor
slice. They do not assert bit-pattern identity for unreadable uninitialized
padding. The owning caller covers removal from both admitted bins; the absent-bin
branch is not claimed from an inconsistent artificial seed.

## Explicit trust and scope

Three narrow complete contract/body pins remain visible:

1. `page_parts_proof` extends the earlier parent-raw projection leaf to include
   the reserved padding. All three fields originate through one parent pointer;
   no whole-image reference is reopened while these loans remain live. Native
   size/alignment/offset checks and a matching projection witness bind the
   layout. This remains a Rust native layout/provenance/aliasing leaf.
2. The unchanged earlier `page_add` leaf supplies same-page byte/MaybeUninit
   offset correspondence. It grants no allocation or return law.
3. `page_base_import` retains the exact production address-mask body for offsets
   512 and 32768. Each full qualification refreshes actual-source Kani positive
   and false-origin controls with both reachable offsets. This does not make
   Kani and Creusot share a proof kernel or prove general Rust provenance.

The PageSource collector's resource transfer and metadata body are checked,
not trusted. Two original trait-refinement goals remain explicitly unproved
and unused. Source audits forbid unchecked original algorithm calls, new trust
leaves, ignored bodies and manufactured assumptions. Complete printed Coma
obligations are independently enumerated before proving. Audit re-enumerates
from an exact fresh raw-Coma copy without modifying completed artifacts.

Built-in providers, general bins/classes/histories, physical growth, native-to-
Wasm refinement and IC semantics remain outside this export. The lower class0
offset now matches the last span used by the slab path, but typed Slab-to-full-
page permission construction and the complete slab/facade history remain
separate composition obligations.

The native complement executes complete unchanged acquisition and release with
a non-Copy RAII physical page owner. Twenty-four ordinary/hinted × order0/order7
× byte-pattern cases check both admitted forest seeds, exact origin/one return,
all 65,448 initialized bytes outside the header, null heap lists and exactly one
final deallocation. This is finite native evidence, including hinted domains;
it does not expand the ordinary formal theorem.

## Qualification and controls

Freeze clean code before running:

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/allocator_return.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_allocator_return
```

The driver requires the preprovisioned corrected Kani, immutable Creusot and
existing pinned production compiler. It performs no installation or repair.
Kani keeps all default safety checks, unwind4 and the normal 90-second cap.
Creusot keeps the existing 5-second/depth6 proof settings; Rust's local macro
recursion limit512 only permits expansion of the explicit contract attributes.

Semantic controls independently assert a wrong returned origin, duplicate
return, changed reserved padding and changed neighboring data. Each false claim
is guarded to the lower geometry so the unchanged exact-one-open-leaf gate
classifies one designated failure; both geometries remain in the true theorem.
Three strict
body controls change decrement/unlink/return, and a move-control must reject a
second use of the actual SoleSpan capability field with E0382. All other reports/imported goals
must close; a body rejection is not a semantic proof. All invocations retain
canonical argv/cwd and a fixed full environment-key population, clean source,
complete imported tool/source closure, original actual exits and artifact seals.

The printed artifact map supplies the original output and reviewed seal for:

```sh
python3 -B verification/tools/allocator_return.py audit \
  --output /absolute/original/output --seal-sha256 ORIGINAL_SEAL_SHA256
```

The initial frozen cohort at `a13d6490` admitted the origin pair, native24 and
five-report/60-goal positive, then correctly stopped when its first unguarded
false claim produced two open leaves, one per valid geometry. A separate
isolated-cache compiler diagnostic named `ticket.caps` as the exact E0382
target. The control guard and exact diagnostic reader are repaired before the
next frozen cohort; no earlier receipt is relabeled as that later execution.

Unqualified preparation found four normal-cap whole-page Kani attempts: full
fresh acquisition with broad/narrow byte queries, and supplied-state mutable
image/raw-allocation carriers. They export no result and are not active proof
callers. The narrow raw pointer producer itself passes quickly. Deductive
preparation exposed three Guarded loan invariants; explicit stable tokens and
resource resolution close them without assumptions. Earlier Rust syntax,
macro-expansion and snapshot preparation failures remain harness-only findings.
Generated logs/results stay ignored for root review and later cleanup. No SDK
runtime change or new confirmed runtime defect; the runtime-fix counter stays 2.


## Independently reviewed result

The original complete driver exits **0**. Actual origin Kani positive/negative
exits are0/1, retaining both reachable offsets and exactly the designated false
origin. Native compilation/execution exits0/0 for all24 finite cases. Positive
Creusot translation/search exits0/0: five complete reports,60 independently
inventoried goals and60 closed prover leaves. Each of the four semantic controls
translates0/searches1, with exactly one designated open leaf and all other
imported/support leaves closed. The three strict erasure controls and the exact
`ticket.caps` E0382 move control each exit1 as designated. These latter controls
are correspondence/ownership rejection evidence, not additional semantic proofs.

Original ignored paths below share the prefix `verification/tmp/allocator-return-`.
The complete map `allocator-return-final2-map.json` has SHA256
`77cc03bbf26ca8c404fd97feabca1db126213acf63b894feb1a7993be1090ce0`.
The original log `allocator-return-final2.log` has SHA256
`6cbed0273a11731f026e02b63d7299e57d7d40ab46b6e04be4c339b195fa80b7`;
`allocator-return-final2-driver.json` records actual exits and summary inventories.

| Check | Original output suffix | Checkpoint seal SHA256 |
| --- | --- | --- |
| Origin positive | `20261106T223606Z-kani-9a9faeca` | `cc5e807403fdcf97b466a6ff8d2bda5aeb1db5cd0eac444c17bbbaf04fe511af` |
| Origin negative | `20261106T223628Z-negative-3a9575ea` | `cd4224cae73369ff83a42b000aa9ccc9a81886e2396d8afb6adc586777be6195` |
| Native24 | `20261106T223651Z-native-b34acf6f` | `7b5ae06ebcdb8712415e6b7f549344b8e696f29d45b8a0420efa80e93fe113ca` |
| Owning return | `20261106T223716Z-creusot-7e12538e` | `bcb47ca6a0025f37a6b76b4a4bde6544d0ebc124910dfbea10a519cf705e634a` |
| Wrong origin | `20261106T223941Z-wrong-origin-d3f61ffc` | `eb8c46502483aef0ed8ac26593bd422bc8aa1997adecd3cf9369f87dd6ac53b2` |
| Duplicate return | `20261106T224304Z-duplicate-6fc3c160` | `03355e7b32c07352bd39e893292337aaed95a12c5e55c969fc8ba44decd02920` |
| Padding frame | `20261106T224627Z-padding-53ea10d5` | `47c6813f3a0ea54b0e40280d1d75a1139411eec080e6cdf277e66ea8a630bb35` |
| Neighbor frame | `20261106T224950Z-neighbor-92df971f` | `606d0bd97486831b95c052c3d9e9572ac8411777b36c317f3e74dad56150653b` |
| Count erasure | `20261106T225310Z-erasure-count-50284382` | `6a5e02264231ceb213cc58fa2d2d7f9cde963c415f6aac7b2a838552430bb86c` |
| Unlink erasure | `20261106T225429Z-erasure-unlink-9a8c38cd` | `15c700b22d369853b9b9e4dc4f8e714dcf12ee434c89e9f40dd46d5919e62cc6` |
| Return erasure | `20261106T225550Z-erasure-return-fc5b992e` | `6bc7e7aa960bb49bd86731697871cdca343c03bd04b85fe26320966c7070e375` |
| Non-Copy owner | `20261106T225710Z-double-owner-fc46b624` | `f6d6700de54f06a6866a4495540ae92a6f4cb2e6a397702bf14ca9d53ddf419d` |

Root re-enumerated exact fresh raw-Coma copies, canonical reconstruction, complete
source/import/tool closure, argv/cwd/environment bindings and original actual
exit/report/control classification. This audit ran no new solver or compiler.
The projection/native target and conditional supplied forest remain the precise
scope described above; no arbitrary provider construction, full Slab history,
Rust memory-model or compiled-Wasm/IC theorem is inferred.

All15 focused admission/trusted-item tests passed at the qualified code identity.
Documentation/index/whitespace checks pass for this closure. Factory and SDK were
clean during qualification; no owned A proof jobs or held allocator-return lease
remain. Evidence is preserved for integration cleanup; no generated evidence is
committed. The SDK and runtime-defect counter2 remain unchanged. Historical code
and artifact identities remain authoritative after this Markdown-only closure.
