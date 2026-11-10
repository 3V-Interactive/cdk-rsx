# Historical committed-memory claim completeness (batch 7 N4)

This note records the frozen N4 source and qualification below. Its generic
non-Control success contract and its missing chainability describe that
historical checkpoint. The current specialized view is Runtime-only and adds
same-execution metadata effects plus an owning two-claim/release consumer; see
[batch 8 B8-2](claim-chain-batch8.md). N4's Store/native examples and counts are
not relabeled as fresh qualification of the current source.

At N4, the complete actual `Pool::claim` body gained a second checked view: for a
non-Control owner, an admissible free interval wholly inside committed pages
implies `Ok`, the requested count and unchanged page count. An admissible interval
is nonempty, starts after the reserved prefix, is entirely free, and has a
representable aligned absolute page coordinate `start + alignment_origin`.
A successful bounded result preserves the
physical resource identities needed to return the caller's memory loans.

The original general claim view retains every previous error/effect/frame,
saved-format, boundary, zeroing and payload-handoff guarantee. The specialized
view independently checks the *entire same runtime body* under its successful-input
premise; strict erasure links both to the SDK method. Neither imports a trusted
whole-claim implication. Its caller consumes the specialized guarantees; the new
postconditions are not automatically attached to the original general view.

## Checked composition

- [SDK method](https://github.com/Neutrinomic/cdk-rsx/blob/409a7176096c06c2dd9b7e491e8dc630951e83b4/ver1/crates/cdk-rsx-platform/src/memory/page_pool.rs#L302)
  → [actual completeness view](../../proofs/page-pool/creusot/claim_completeness.rs#L75).
  Both views require the ordinary well-formed config, physical binding/readiness
  and saved-valid representation. The extra fit/non-Control premises describe
  intended successful callers; they do not assume the result.
- [Search laws](../../proofs/page-pool/creusot/claim.rs#L774)
  → the actual `next_free`, checked rounding and `first_occupied` calls. The
  `no_fit_before(cursor)` invariant proves neither next-free selection nor rounding
  crosses a candidate. Jumping to the first occupied page plus one cannot skip a
  fitting interval. Any remaining committed witness bounds the cursor/end and
  makes the actual growth branch unreachable.
- Historical [generic consumer](../../proofs/page-pool/creusot/claim.rs#L701)
  exports success, count/page bounds, physical readiness and permission identity
  frames. The [owned witness](../../proofs/page-pool/creusot/resource_admission.rs#L275)
  constructs a real mutable byte image, splits root/metadata/payload permissions,
  runs actual initialization, derives fit from the initialized free interval,
  calls that consumer and returns all loans. It independently retains the root.
  No arbitrary `PhysicalState`, provider capability or fit axiom is supplied.

A real owning caller caught an authoring omission in the first specialized API:
without byte-key/end-control identity frames, the metadata permission could not
return to its original guard. These frames now propagate through the producer and
consumer; no new premise or product repair was required.

The [native fixture](../../proofs/page-pool/native/claim_behaviors.rs) executes the
complete SDK Pool against a real fixed backing. It covers fragmented free space,
adjacent same-owner allocations, the sole final fit after an occupied page,
last-fit alignment with nonzero origin, a cross-owner-word interval, arithmetic
overflow and backend refusal. The independent bitmap/address oracle establishes
each positive candidate, returned Store bytes are zero, retained root bytes stay
unchanged, and positive cases record zero growth callbacks. The sole-fit example
has free page 1, occupied page 2 and free pages 3–4: a `used + 2` skip falsely
exhausts a two-page request. A refusing provider can leave an uncommitted logical
page free, so `Exhausted` does not imply that no logical free interval exists.

## Qualification

Frozen source: `46fd62c4af1ad6588b36d5ff764e1f4e63bd17c8`; SDK unchanged at
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Creusot revision
`65349025c67e69fcd7479f1f420fa5904f69bc27`, authenticated wrapper
`6jsb7a72jzazhdgzpil4sh0w75lk8a70-creusot-wrapped`, pinned Kani 0.68 comparison
producers and production Rust `1.101.0-nightly (7df81381d 2026-10-14)`
remain unchanged. Normal five-second,
1000-MB solver limits and search depth six remain unchanged.

| Run | Result |
| --- | --- |
| `creusot-20261105T200540Z-25efd4ad` | All 19 affected reports /114 independently inventoried main/imported goals /419 closed leaves |
| `claim-native-20261105T201034Z-3b0507bf` | Complete actual native Pool cases pass; exact sentinel, source/compiler/artifact/checkouts sealed |
| Tool regressions | All 442 verification-tool tests pass at the frozen source |
| Controls | All four new and both existing rejection controls pass at the frozen source |


| Control | Output ID | Accepted rejection |
| --- | --- | --- |
| Skipped candidate | `201033Z-d264d8e7` | 2 reports/2 goals; 1 closed leaf, 1 designated open |
| False exhaustion | `201305Z-b58c4bb1` | 2 reports/3 goals; 14 closed leaves, 1 designated open |
| False retained-root observation | `201546Z-bab113d2` | 2 reports/7 goals; 14 closed leaves, 1 designated open |
| New body erasure | `201810Z-383877d7` | Exact designated compiler rejection; no SMT claim |
| Existing claim erasure | `201930Z-abdbe9d6` | Exact designated compiler rejection; no SMT claim |
| Existing semantic control | `202049Z-c4864cc8` | 8 closed leaves, 1 designated open |

Control IDs abbreviate the common `creusot-20261105T` prefix. Every control
refreshes the seven native comparison/control producers. Final rechecks authenticate
all six source/staged/compiler-tool identities, complete selected reports and
expected diagnostics; original derived exclusions remain separate.

At that frozen source, reproduce with `python3 verification/tools/creusot.py run --scope
claim-completeness-support`, `python3 verification/tools/claim_completeness_native.py`
and `python3 -m unittest discover -s verification/tools -p 'test_*.py'`.
Each listed control is available through `creusot.py run --control NAME`.

The positive run freshly staged 33 files and printed **215 complete theories**:
195 checked files/767 main-and-imported goals, plus the unchanged **20 original
derived files/25 explicitly unproved goals**. Relative to the independently frozen
`0152845bb96feba5b7acbfc639c950c51e87436f` translation checkpoint
`creusot-20261105T183725Z-2d9177a1`, all 179 unaffected checked theories and all
20 isolated derived theories reproduce byte-for-byte. The sole changed old theory
is the strengthened concrete saved-image witness and is freshly checked in the
19-report scope. The 15 new reports are also included. Three unchanged scalar
cutpoints are deliberately replayed in that scope; counts must not be added as
disjoint populations.

The historical full-core qualification remains **`f4c23a0a`** at 180 reports,
657 goals and 2,615 closed leaves with 11 core +7 resource controls. The later
436-tool-test checkpoint at `1ddefde2` added no theorems. This lane does **not**
claim a new full-core SMT replay. Current source/staging/tool identities, exact
source erasure, complete inventory and original-derived isolation are checked.

The default core registry includes every new control. The independent failures
check a skipped fitting candidate, false exhaustion despite fit, a false retained-root
observation, and mutation of the new actual body; existing general-claim body and
semantic controls are replayed separately. Acceptance requires the designated
logical failure with all support/imported goals closed, or the exact strict
compiler erasure diagnostic. Unrelated errors and unexpected success are refused.

## Limits and failed approaches

At the frozen N4 checkpoint, the specialized exported contract did **not** include the general view's
`saved_valid(post)`, `exact_run`, exact owner/head/end-mark effects, Store zeroing,
clean-page updates or ordered zero-request/payload handoff guarantees. Its identity,
physical-readiness and page-count frames did not imply those omitted properties.
In particular, a second claim needed saved-valid input, so that view alone did
not provide a chainable repeated-claim API. Independently proving the two
same-body views does not mechanically conjoin their postconditions for one
execution. A checked combined contract or explicit same-execution composition
bridge was still required before a consumer used completeness together with all
allocation effects. This clarification follows the
[Opus frozen batch-7 review](../../../research/verification/reviews/opus-batch7.md); no contract is changed.

The generic bound is `B: ResourceBacking`; the only current implementation of
that proof-side trait is `BorrowedBacking` in `resource_admission.rs`. Production
`VecBacking`, `VecBounds` and `WasmBacking` are not admitted by this theorem.
The deductive owning seed uses one initialized three-page Vec image, Runtime
ownership, alignment one and the first free interval at the reserved prefix.
It establishes that concrete committed-fit premise and rejoins real loans.
Fragmented/adjacent, nonzero-origin/aligned, Store, cross-word, overflow and
refusing-provider examples are **native executions only**, not additional formal
owning constructions or general built-in-provider admission.

This remains **partial correctness on the existing native64 target**, under the
existing raw-pointer/physical-provider and pinned verifier/std TCB. The local
search variant is checked; imported scan/callback termination and a universal
termination theorem are not newly closed. No Wasm world authority, built-in Vec
relocation admission or general allocator ownership theorem is implied. The
native cases establish finite reachability, not universal VM semantics. Page-count
preservation and the discharged growth branch are distinct from a general event
trace theorem.

No SDK algorithm, persistent layout, proof-tool pin, solver limit or production
runtime code changed. The verification files are outside product builds; no new
instruction/Wasm measurement is claimed.

Early combined all-effects/completeness attempts translated but were cancelled
while normalizing very large main VCs; they are unqualified. Private predicates
and fewer snapshot conversions alone did not solve that. A split-before-compute
diagnostic also produced inadmissible empty proof nodes and was discarded; no
validator/config relaxation was made. The separate exact-erasure successful-input
view is the qualified decomposition. An initial owned-seed run closed 103/104
constructor leaves and exposed the missing permission identity frames described
above; that failed population is excluded from accepted counts.
