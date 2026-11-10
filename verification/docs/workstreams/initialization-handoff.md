# Store allocation initialization handoff

Factory starting point `430ec47887efde032f48b5e6735d3697017f0758`; SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Product source is unchanged.

The repaired-frontend initializer checkpoint at `29d92b04` closes seven reports,
43 freshly inventoried main/imported goals and 412 leaves. The complete fresh
source inventory is now 180 admitted files/657 goals, with twenty original-derived
files/twenty-five goals separately unproved. The full `29d92b04` positive closes
all 180 reports/657 goals/2,613 leaves; the complete common/resource/zero control
matrix also passes at its recorded `29d92b04`/`a7bcc7d6` identities. The older
claim and failed-union identities below retain their scopes.

The actual Store allocation producer is qualified at factory `6f45aa71` on
immutable Creusot `ap3x2k9hb7915iqbfda2k113hqjs5fbg`: one claim report,
52 freshly inventoried main/imported goals and 400 closed prover leaves. The
ordinary five-second/depth-six run passed strict source erasure, all seven
comparison-producer suites, the complete 179-file/657-goal source inventory,
and source, staged-source, binary and imported-library rechecks. This is a
**claim-scoped result**; it is separate from the later complete qualification
above.

The checked contract now composes dirty reused pages, zero-filled growth,
Runtime handout, metadata mutation and actual payload views. All added state
is ghost-only. `PhysicalState` belongs to the private proof owner, and its bound
ties receiver identity/count and clean facts to actual bytes. The native client
constructs genuine disjoint root/metadata/payload loans, calls the actual claim
shadow directly and reads its returned backing before rejoining the owner.
That client and the initializer closed in the earlier `cc9f9c04` whole-core
attempt; those historical results must not be relabeled as a fresh merged run.

Proof composition was simplified with checked sequence-effect lemmas,
unchanged contracts split into separate postconditions, and an opaque private
clean-to-byte quantifier. The final trace bridge proves only reflexivity of
`Seq<(usize, usize)>::ext_eq`: the local equality cutpoint and the exported
sequence equality use different Why3 encodings. Its independent producer
closed one goal/one leaf before the actual claim replay. No high-level
algorithm, incoming clean predicate or zero-body theorem was assumed.

Failed intermediate attempts are retained here as source history, not proof
qualifications. Every count below is closed/open main leaves; the scope
column distinguishes a whole-core attempt from selected consumer replays.

| Factory | Scope | Claim | Native owner client |
| --- | --- | --- | --- |
| `f416d821` | selected consumers, 169-file inventory | 325/14 | 215/11 |
| `a82aa209` | selected consumers, 171-file inventory | 355/9 | 221/3 |
| `8a4b2a32` | selected consumers, 175-file inventory | 374/4 | 229/2 |
| `cc9f9c04` | whole core, 179 files/657 goals | 374/4 | closed |
| `85ad519b` | actual claim | 377/3 | not replayed |
| `dfae2f78` | actual claim | 353/1 | not replayed |
| `907d4d84` | actual claim | 352/1 | not replayed |
| `2b70bbf2` | actual claim | 354/1 | not replayed |
| `5848aaaf` | actual claim | 355/2 | not replayed |
| `df385744` | actual claim | 344/2 | not replayed |

A bounded 30-second diagnostic on the unchanged `2b70bbf2` success postcondition
also timed out; it was not accepted as a proof or used to increase the tracked
budget. An earlier private-field export experiment generated invalid imported
Coma (`ERROR_UNBOUND_*`) and was rejected before proving. Private owner scope
and transparent read-only views replaced it without exposing mutable fields.

## Final initializer assembly

The repaired immutable frontend is `6jsb7a72jzazhdgzpil4sh0w75lk8a70`.
At `6020b7b6`, the complete positive attempt closed 178 of 179 reports and
verified every one of its 655 main/imported goal identities. The initializer
alone left one main leaf open (361 closed/one open; 395 closed/one open with
imports). Exact task inspection identified the first `header_format` assertion
after ten prefix writes, before the free-table loop. The required write and
page-count effects existed behind nested mutable-loan resolutions.

`5965b3b1` freezes the expected page count for the ghost accumulator and adds
checked cutpoints. Its first owner invocation used the old `initialization`
scope, which selected claim/provider handoff instead of the initializer. That
owned process tree was cancelled before acceptance. `20c1baed` removes the
ambiguous label: `initializer` selects the actual initialize namespace,
`handoff` selects claim/provider, `claim` selects the exact claim producer and
default `all` selects the complete proof. Tests cover both selection and report
namespaces. Focused runs perform only their named proof; full/default runs and
the controls command retain all eleven common controls.

The correct `20c1baed` initializer run remained unqualified, with 363 of 364
main leaves closed. Its page-count snapshot equality closed; the remaining
leaf was pure ten-write header aggregation. `29d92b04` separates that sequence
fact into `header_format_written`, a checked ghost producer requiring only a
well-sized input. Its ten distinct in-bounds updates match the header predicate
and actual write accumulator. The caller still proves the physical-word and
page-count links. The new report is mandatory in the inventory. No production
body, existing contract, trust declaration, solver budget or physical premise
changed.

Fresh focused qualification at `29d92b04` passes seven initializer reports,
43 independently printed main/imported goals and 412 closed leaves, all seven
native producer suites, strict body erasure and source/staged/tool/config/import
rechecks. It uses the existing five-second/1000-MB profile and depth six.
Both independent maximum-effort source reviewers inspected this final delta;
their [Astra](../../../research/verification/reviews/astra-foundation-repairs-batch5-20261105.md) and
[Claude](../../../research/verification/reviews/claude-foundation-repairs-batch5-20261105.md) conclusions
are separate from solver evidence. The later complete 180-file/657-goal positive
and control acceptance is recorded in the [parallel report](../../../research/verification/qualifications/batches1-5.md).

## Exported contract

The erasure-checked `Pool::claim` contract exports its exact zero-request
history. Successful Store allocation appends exactly one request iff its run
starts before the original committed count. That request is the half-open byte
range `[run.start * PAGE_BYTES, min(run.end, old_pages) * PAGE_BYTES)`.
Runtime allocation, a Store run entirely in newly exposed pages, and rejected
claims append nothing. Rejections also preserve the cleanliness bookkeeping.

The source proof derives initialization of every page of a just-returned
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

The historical shared-fill native suite qualified at factory `d0758ceb` on the
former `ap3x2k9hb7915iqbfda2k113hqjs5fbg` Creusot tool: three reports,
11 freshly enumerated goals and 11 closed prover leaves. The false neighboring
byte control retains exactly one designated open leaf (23 closed), with all
11 inventoried goals present; the altered fill byte produces exactly the
expected erasure rejection. This is a component result, not qualification of
the combined Store allocation producer/client. Fresh `29d92b04` qualification
on repaired immutable `6jsb7a72jzazhdgzpil4sh0w75lk8a70` repeats all three
reports/eleven goals/eleven closed leaves and both exact controls.

## Reproduction and controls

```sh
python3 verification/tools/creusot.py run
python3 verification/tools/provider_zero.py all
python3 -B tests/verification/run.py discover -p 'test_*.py'
```

The common runner adds omitted-zero-call and changed-zero-range erasure controls. A separate
`dirty-handoff` model control falsely asserts that a positive handed-out run is
still initialized; only its designated semantic assertion may remain open.
The four new page-pool controls (omitted zero call, changed zero range, dirty
handout and missing payload bound) passed at historical factory `f6808c90`,
each with fresh comparison, source and import gates. All four also pass in the
fresh `29d92b04` control replay; the historical claim-only result remains separate.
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
