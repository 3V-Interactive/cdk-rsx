# Store allocation initialization handoff

Factory starting point `430ec47887efde032f48b5e6735d3697017f0758`; SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Product source is unchanged.

Integration candidate: the current source has merged the resource checkpoints
through `762a5578`, with named loan/rejoin changes from `31da3c2a` and `caa70c62`.
`PhysicalState` now belongs to the private parent proof module; pure provider
views are transparent to its children without public mutable fields. Its bound
ties clean flags to the actual receiver payload view. The fixed native fixture
has one admission tree with an optional Store claim, real reads after returning
the backing, and a three-page dirty owner witness. Strict erasure/translation
passes, and fresh goal enumeration finds 169 files and 638 main/imported goals.
**Combined proof qualification is pending; this inventory is not a proof result.**

The `f416d821` focused attempt completed with 38 closed reports and two failed
mains: claim had 14 open leaves (325 closed), and the owning Store client had
11 open leaves (215 closed). It is not qualified. The next candidate removes
the forwarding Store wrapper: a checked admission lemma supplies its premises,
and the real owning client calls the actual claim shadow directly. Claim now
exports exact old-payload zero/outside-range effects and the final payload
owner frame. Checked metadata-binding and single-byte extraction lemmas keep
those compositional facts local; their strict translation and focused diagnostic
proofs close, with combined source inventory and qualification still pending.
Recovery's byte-identity and payload-owner frame fix is included from `fd759e21`.

The normal-budget `a82aa209` attempt enumerated 171 files and 634 goals, then
closed 40 scoped reports. Claim retained nine open leaves (355 closed); the
owning client retained three (221 closed). It is not qualified. The next
candidate isolates min/prefix-window normalization, conservative clean-fact
weakening and payload-relative/whole-image reindexing as checked small lemmas.
The exported zero-run view now includes its actual payload length, and byte
extraction includes its index bounds. Existing real clients already retained
those bounds; this is interface hardening, not a demonstrated access bug.

The `8a4b2a32` ordinary-budget attempt closed 44 scoped reports and retained
four claim leaves (374 closed) plus two native-client leaves (229 closed).
Both native leaves are the explicit pre-installation marker facts; its actual
byte reads, ownership rejoin and whole-image payload frame close conditional on
those facts. The `c81d9222` candidate adds a checked prefix-threshold lemma and
precise final-effect cutpoints. The small prefix producer closes one report,
one goal and one prover leaf after independent 176-file/645-goal enumeration;
the actual consumers still require the combined union qualification.

The combined `cc9f9c04` run enumerated 179 files and 657 goals, closing every
file except claim (374 closed leaves, four open). The native owning client and
initializer are complete in that source. Subsequent claim-only gates keep the
same full-source erasure, comparison producers, fresh goal/import inventory and
ordinary five-second/depth-six budget. `85ad519b` retained three leaves
(377 closed); `dfae2f78` retained one final clean-page forall (353 closed).
Those are failed, unqualified claim attempts. The byte-content quantifier is
now private to the provider, and the existing checked prefix helpers export
sequence effects directly. The remaining candidate separates trace,
initialization and clean-frame contracts without weakening their Ok/Error
cases or adding a trusted algorithm.

Earlier full/claim-focused candidates left five and seven new payload leaves
open and are not qualified. An experiment exporting private-field equations
in logic postconditions generated invalid imported Coma (`ERROR_UNBOUND_*`),
which was rejected before proving. It is removed. The shared private owner and
transparent read-only views replace that experiment. No field setter, assumed
constructor or logic postcondition was introduced to conceal those failures.

## Intended exported contract

The candidate erasure-checked `Pool::claim` contract exports its exact zero-request
history. Successful Store allocation appends exactly one request iff its run
starts before the original committed count. That request is the half-open byte
range `[run.start * PAGE_BYTES, min(run.end, old_pages) * PAGE_BYTES)`.
Runtime allocation, a Store run entirely in newly exposed pages, and rejected
claims append nothing. Rejections also preserve the cleanliness bookkeeping.

The intended complete source proof derives initialization of every page of a just-returned
Store run: the previously exposed prefix is covered by that exact clear, and
the rest by successful zero-filled growth. It does not require any incoming
page to be clean. The existing narrow physical grow/zero primitives retain their
explicit unsafe `Backing` semantics; adding a ghost predicate does not prove
their implementations or bind actual payload bytes by itself.

All bookkeeping lives inside the ghost-only `PhysicalState`. `clean` is a
conservative zero-content model while exclusive payload authority is retained,
and `zeroes` is an immutable history of zero requests. A successful Runtime
claim marks its returned pages dirty. The checked `handoff_payload` similarly
forgets cleanliness before any claimed run is handed to arbitrary application
code. The `store_claim_handoff` client first consumes the just-returned Store
initialization guarantee and then invalidates the continuing flags. There is
no promise that a live Store allocation remains zero after its caller writes.
The native owner fixture retains a separate actual payload loan and applies this
discipline. Production Wasm authority, relocation and typed Nyxus payload
permission transport remain separate handoffs.

Metadata borrowing, count updates and metadata memset frame the clean model
and event history. The arithmetic covers reused runs, newly grown runs and
runs crossing the original committed end, including dirty incoming pages.
No runtime table, scan, bit, journal or per-write bookkeeping is introduced.

## Actual native clear

The separate [native zero shadow](../../proofs/provider/creusot/zero.rs) retains
the exact `VecBacking::zero` body, `self.0[bytes].fill(0)`, under strict erasure.
For an arbitrary valid native byte range it proves unchanged length, zero bytes
inside that range and exact preservation everywhere else. Its concrete dirty
three-page witness clears only the middle page; an empty-range witness preserves
all bytes.

This proof explicitly imports a standard-library `Copy` slice-fill contract.
That is an additional named standard-library trust leaf, not a proof of
`core::slice` specialization, the compiled memset or Wasm/IC zero semantics.
The shadow uses actual range indexing and exclusive Vec/slice borrowing; it does
not substitute a convenient loop for the product algorithm. Connecting this
native wrapper to a relocating provider resource, or proving the Wasm raw zero,
requires their own resource/target refinements.

The current shared-fill native suite is qualified at factory `d0758ceb` on the
immutable `ap3x2k9hb7915iqbfda2k113hqjs5fbg` Creusot tool: three reports,
11 freshly enumerated goals and 11 closed prover leaves. The false neighboring
byte control retains exactly one designated open leaf (23 closed), with all
11 inventoried goals present; the altered fill byte produces exactly the
expected erasure rejection. This is a component result, not qualification of
the combined Store allocation producer/client.

## Reproduction and controls

```sh
python3 verification/tools/creusot.py run
python3 verification/tools/provider_zero.py all
python3 -m unittest discover -s verification/tools -p 'test_*.py'
```

The common runner adds omitted-zero-call and changed-zero-range erasure controls. A separate
`dirty-handoff` model control falsely asserts that a positive handed-out run is
still initialized; only its designated semantic assertion may remain open.
The native zero runner rejects an altered fill byte by strict erasure and a
false neighboring-page mutation claim by its exact semantic control. Its fresh
translation/import/Why3 inventory precedes every proof, and reports, staged
sources, product inputs and pinned binaries are rechecked at consumption.
Missing imported goals, changed inventories, new assumptions and unrelated
negative failures are refused by runner regressions.

These source proofs retain native64 little-endian, explicit physical-memory,
exclusive-access and partial-correctness assumptions. They do not establish
actual Wasm/IC execution, production physical capability construction, borrowing across
await, the production compiler, or complete Nyxus ownership. Generated solver
output stays ignored and is removed after preserving qualification notes.
