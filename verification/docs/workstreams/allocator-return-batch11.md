# Allocator final-page resource return — batch 11

B11-A starts at factory `c95e4ec5b0d82eb84187b0a608593aecadd28ad6`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Product code is unchanged.
Qualification of the frozen implementation and independent integration review
are pending. Precommit translation/proof/native diagnostics are not substituted
for a qualified producer.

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
