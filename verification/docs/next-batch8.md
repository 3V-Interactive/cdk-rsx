# Verification batch 8 proposal

Assessment: 5 November 2026, factory
`4e8875c746b7126da51d3e0eb508dddbe4704463`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`.
Four agent source audits plus an integrating review cover the foundation and
upper-layer handoffs. The [research packet](../../research/verification/experiments/2026-11-05-after-batch7/README.md)
contains source anchors, candidate contracts, controls, obstacles and fallbacks.
This is a proposal and status reassessment, not an implementation/proof run.
Its authorized execution and qualification are tracked in [batch 8](../../research/verification/qualifications/batch8.md).

## Status after batch 7

Local actual-source proofs, explicit resource pilots and admission are much
stronger. The main missing work is **same-execution composition and ownership**.
No complete allocator, engine, Store, upgrade or Ashroot theorem is claimed.

| Area | Recorded checkpoint | Next missing connection |
| --- | --- | --- |
| Proof assurance | Corrected authenticated backend; strict source/report gates and repaired native artifact checks | Selected target-config and standalone Verus entrypoints still need the common receipt/artifact protocol |
| Page authority | 25 actual methods; separately checked committed-fit success and frames | One contract that preserves validity, exact run effects and unrelated free space for a second real caller |
| Physical providers | Dense callback checks and fixed native resource construction | Actual VecBounds admission, sparse byte callbacks, later native relocation and Wasm world construction |
| Buddy | Actual metadata/split/coalesce conservation; owning native acquisition witnesses | Same-page header/payload ownership through complete selection/split/rebin |
| Slabs | Actual local transitions, all-class geometry and separate 34-VC partition | Real cell/free-word embedding, populated lists and exact live token consumption |
| Allocation/Nyxus | Failure/fast paths; selected ordinary-Heap successful resize | Full entry and hinted receiver, uninitialized byte state, then actual `grow_zeroed` consumer |
| Stable domain | Scalar bounds/capacity and bounded actual byte effects | One supplied physical authority through real provider/adapter lifetime |
| Hylix | Checked dirty intervals and normal/Err/query sequencing | Actual resident/dirty-index coherence, then pool pins and Arena publication |
| Minima | Target witnesses, tested correction and native coverage | Owner/generation transitions and one physical-page partition across both destinations |
| Store/upgrades | Encapsulation, compiler/runtime guards and lifecycle tests | Checked binding/epoch caller, tree ownership, admission-before-interpretation and owner-local conversion |
| Ashroot/protocols | Checked admit/charge and owning caller; tests/benchmarks | Exact index delta, full graph callback/cursor invariant, frame/decoder and durable workflow proofs |

The historical full core stays **180 reports / 657 goals / 2,615 leaves** at
`f4c23a0a`; batch-7 claim, resize, slab and planner scopes keep their separate
identities. The later translation/replays are not a fresh full-core SMT run.
Twenty original-derived files/25 goals remain unproved and isolated. Counts
from overlapping producers/models/native executions must not be added into a
coverage percentage. See [batch-7 accounting](../../research/verification/qualifications/batch7.md).

## Recommended ten workstreams

These are bounded first contracts, with explicit later consumers. Runtime
representations and hot paths should stay unchanged. Use the installed verifier
set; do not repeat the whole-page/cache/history timeouts unchanged.

| ID | Priority / first useful export | Dependencies and explicit boundary |
| --- | --- | --- |
| B8-1 | **P0 — Close two narrow runner gaps.** Target-config paths and standalone Verus bind clean checkout, original immutable inputs and prestaged cases; recheck tools and consumed artifacts using existing helpers. | Independent host-only change. Target native/Wasm artifacts need exact pre-use binding; Verus stays mathematical-only. Preserve controls and scope; no new registry or implicit setup. |
| B8-2 | **P1 — Chainable committed Runtime claim.** The same actual-call contract guarantees Ok/requested count under admitted committed_fit, preserves saved validity/start/page/key bounds, establishes its exact run and frames other runs/free intervals. | A real caller derives its second committed fit from the first frame, claims again and releases. Reuse checked marking/search cutpoints; start no-growth Runtime. Store zero/handoff remains separate. |
| B8-3 | **P1 — Actual VecBounds and sparse byte callback.** Bind contains/check_range to a validated owned whole-page sparse image with separate metadata permission, then transport the byte/root loan through actual callbacks. | Query-only admission first; retain exact empty-range semantics. Direct byte staging is a feasibility route, not an established dyn bypass. End metadata loans before payload callbacks; ordinary Err retains callback writes. No moving-growth/Wasm proof. |
| B8-4 | **P1 — Owned existing-bin acquisition.** Complete actual selection/removal, checked split, pointer construction and rebin produce one exact noncopy MaybeUninit-capable payload token from the same page as its header, framing old live payloads. | Supply owned page, valid reserved/live/free buddy forest and bin embedding. Native order-six/seven seeds complement the proof; singleton-bin first is acceptable. Fresh provisioning/search completeness/final return remain later. |
| B8-5 | **P1 — Slab embedding and populated list frames.** Connect actual free words/cells to the partition; keep reserved stride separate from requested-byte loan. Release consumes the live loan before link-word writes and frames neighbors. | Start with existing contiguous classes zero/fifteen, a two-cell nonmonotone chain and populated local list. A valid supplied slab span permits a conditional seed; creation/final return consume B8-4 and later release. |
| B8-6 | **P1 — Full direct resize with byte state.** Check full branch selection for ordinary and hinted receivers. Success preserves copied byte state and retires the old token exactly once; failure preserves its token/byte state. | Both old capacity and new storage may be uninitialized. Nyxus uses `HintedHeap<3,2>`, while N7 proves selected ordinary `<2,1>` arms. Nonzero direct `grow_zeroed` follows this backend contract, not vice versa. |
| B8-7 | **P1 — One stable-domain lease.** Transport a supplied noncopy byte authority through actual stable provider, Minima sharing and one Hylix adapter; no early provider return. | Start native and host-authority-conditional, with explicit Rc/RefCell/primitive laws. The IC stable-world origin stays a separate premise; no runtime ownership registry. |
| B8-8 | **P1 — Hylix resident/dirty coherence.** Actual marking and non-last removal preserve uniqueness, dirty positions, ranges and payload/pin frames; actual finish consumes the result. | Two initialized scoped resident buffers first. Account for an eviction victim already removed from the resident map. Pool allocation, general cache-byte coherence and actual Arena publication remain later. |
| B8-9 | **P1 — Minima owner and page partition.** First check owner-table and physical-slot retire/reuse transitions, then compose one claim_pages execution into collection/linear disjointness. | Keep the two generation tables distinct. Require valid free-prefix/slot partition, saturation exclusion, framed neighbors and move-only page tickets; the loop consumes B8-7. Keep table growth separate; no whole Rc/Vec history unroll. |
| B8-10 | **P2 — Store binding/epoch seed.** Actual resolve checks return only the current admitted live pointer; conversion/reuse invalidates the old binding in a real caller. | Preserve private canonical identity construction and directory slot-width invariant. Metadata resolution is not physical dereference permission or a complete module privacy/tree theorem. |

For detailed contracts and negative controls, see
[assurance](../../research/verification/experiments/2026-11-05-after-batch7/assurance.md),
[physical](../../research/verification/experiments/2026-11-05-after-batch7/physical.md),
[allocator](../../research/verification/experiments/2026-11-05-after-batch7/allocator.md),
[engines](../../research/verification/experiments/2026-11-05-after-batch7/engines.md), and
[upper layers](../../research/verification/experiments/2026-11-05-after-batch7/upper.md).

## Queue with four workers

Keep at most four workers plus the integrating agent, including reviews. Use
isolated implementation worktrees and private mutable targets/caches for the
actual next batch; this research changes only separately owned Markdown.

1. Start B8-1, B8-2, B8-3 and B8-4. Freeze shared contracts before consumers edit.
2. As workers finish, start B8-5/B8-6 from explicit supplied-span/run premises
   and B8-7's lease seed. Completing production Wasm construction is not a
   prerequisite for every clearly conditional native proof.
3. B8-8's metadata seed and B8-9's owner seed can proceed independently; cache
   byte coherence and the page-partition consumer wait for their actual
   resource/generation contracts. Then start B8-10 and reserve review capacity.
4. Refresh only the exact producers imported by a new consumer. The broader
   historical stable-I/O/lease suites were not all replayed by batch 7's narrower
   stable-capacity/stable-bytes cohort. Preserve their old identities until a
   selected current-profile import is freshly qualified.

A timed-out or unsupported first contract is a recorded frontier. Switch to a
named small fallback or ready reserve task; do not count it as closure of the
original scope, raise budgets by default or trust an unproved whole algorithm.

## Ready reserves and design frontiers

These supply useful parallel work if a primary lane reaches a frontend barrier.
They are not silently included in the ten exports above.

- **Exact Ashroot index replacement:** prove the actual old/new `apply` step
  against explicit storage/projection laws, with a real caller. Equal keys
  preserve input storage exactly; a uniform remove/add row invariant requires
  coherent old indexes. Proving zero maintenance needs an erased trace or
  strict-body control, since extra remove+insert can preserve the final set.
  Then cover uniqueness and batch swaps. Full table/FK integrity needs the
  actual backend/Store bridge and custom-index author contracts.
- **Planner closure:** consume the existing checked admission helper in one
  actual edge transition, then the scan/cursor loop. During traversal nullable
  and deleted rows may overlap; account for their union and prove final
  disjointness only after the real filter. Preserve immediate Restrict, sticky
  callback refusal and exact budgets; complete immutable graph enumeration is
  an explicit law, not supplied by the trait signature.
- **Tripwire window / codec / FixedVec leaves:** prove actual scalar bounds,
  origin and initialization contracts with a small source/storage caller.
  Custom Source can fail after partial destination writes or return another
  initialized slice; exact publication origin is a separate obligation. External
  `ic_wire`, generated parsers and arbitrary codecs are not proved by a facade.
- **Smaller assurance improvements:** positively prove canonical invalid controls
  for the older buddy/global-bin models, or remove the narrow `Run::eq`
  cross-verifier trust leaf using strict erasure. Automatic helper selection is
  an optional pre-report pilot, not a new generic call-graph framework.
- **First owning SharedSlice<u8>:** normal-return construction/prefix initialization, immutable
  loans, clone count and exact final release under an admitted allocation
  contract. Generic destructors, panic paths and standard-container structure
  remain later work.
- **Growth and target design:** finish quiescent native relocation separately
  from pinned growth; construct one erased linear-memory Wasm world capability;
  keep it distinct from stable-memory authority. A current Wasm64 artifact
  witness is useful target qualification, not a semantic-refinement theorem.
- **Admission/upgrades/runtime:** check emitted startup ordering against the
  actual generator/transform, then one owner-local conversion and child adoption.
  Reactor delivery debt, Rechain accepted-prefix/replay, Takt scheduling and
  executor/call cleanup need their own invariants. Cryptography/compression and
  whole workflow correctness are not inherited from allocator proofs.

## Acceptance and performance policy

Each task needs actual source linkage (including strict `--erasure-check=error`
for checked shadows), its owned-resource origin or named
predecessor, a constructed valid caller, complete independent obligation
inventory and exact false/body controls. State all target/width/history bounds,
stdlib/primitive laws, mutable callbacks and unsupported features. Prove each
necessary fact for the same call; independent views cannot simply be conjoined.
No fresh proof is claimed by this source research.

Use erased annotations/ghost state and compilation-time obligations. Add no
product allocations, per-entry scans, ownership registries, local journals or
runtime checks just to satisfy a verifier. Real implementation fixes remain
separately reviewed and qualified with appropriate matched instructions, latency,
completed work and memory, including relevant Heavy16 controls and an IC source
reviewer. Keep Nyxus and Hylix controls distinct. User-facing issue reports retain
only the confirmed runtime-fix counter, without operational descriptions.

Keep conversion inside one synchronous upgrade with DTS, owner-local policies,
IC-owned rollback and no view/loan across await. No continuation migrations or
partially migrated application mode is proposed. Keep only authored notes and
reproducible proof/test source; generated results stay ignored and are removed
after review. Research authorizes no verifier installation or update, push,
external upgrade or deployment.
