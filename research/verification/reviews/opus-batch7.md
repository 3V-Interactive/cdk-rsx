# Opus 5.5 frozen batch-7 review

**Reviewer:** Claude Opus 5.5, actual CLI model `claude-opus-5-5`, maximum effort.
**Frozen factory:** `8ee4fa6bde3d2c779b1f891d357d5430da5d4018`.
**Frozen SDK:** `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`.
The integration owner authenticated the completed CLI result/model invocation
and clean frozen snapshot. The reviewer used only Read, Glob and Grep: no edits,
Git commands, compiler, prover, installation, canister or subagent. It accepted
HEAD/cleanliness from that authenticated snapshot and identified SDK contents;
it did not independently read Git HEAD. This authored summary preserves the
useful findings, not the raw response/evidence.

The review read root/workspace instructions, foundation/batch planning and nine
batch-7 notes plus their cited proof/runner/product sources. It reconstructed the
changes since `fbf8d31a` from notes/source, **not a Git diff**. It did not inspect
N2 patch internals, N9 context/support harness bodies, N5 fixture internals, N3
sparse/frontend sources or test bodies. N7 and the concurrent backend-admission
runner were excluded. No new proof, test, performance or execution result follows.

The reviewer found no false checked theorem in the inspected N1/N3/N4/N6/N9/N10
scopes and accepted the existing Minima correction. It nevertheless identified
an invalid N3 proof-client alias interpretation and important contract/admission
limits. Those qualifications must accompany the verdict.

## Findings at the frozen source

1. **Integrated reporting was stale.** `parallel-batch7.md:15–20` left qualified
   lanes queued/active; `:41–42` incorrectly described the integrated tree as
   making no SDK change. The README sounded as though all ten items were complete.
   Non-N8 qualifications retained SDK `409a7176`, with no fresh integrated replay
   recorded at `16bbcc1f`. Preserve each lane's qualification/SDK identity and
   name any replay or mark it historical. The SDK delta is limited to Minima
   storage; source exclusion is not itself a fresh tool receipt. Callback/Hylix
   runners hash all verification-tool files, so merged replays get new identities.
2. **N4's two claim contracts do not yet compose.**
   `claim_completeness.rs:82–90` exports success, count/page bounds and physical
   frames, but omits the general `claim.rs:313–393` view's `saved_valid(post)`,
   `exact_run`, owner/head/end effects, zeroing, clean-page and ordered handoff
   guarantees. A second claim needs saved-valid input. Independent proofs of
   the same body do not automatically conjoin both views for one execution.
   The [claim note](../../../verification/docs/workstreams/claim-completeness-batch7.md) and
   [authority map](../../../verification/docs/page-authority.md) must state that limitation before reuse.
   A combined checked contract is the useful next proof milestone.
3. **N4 provider/reachability limits need prominence.** The theorem requires
   proof-side `ResourceBacking`, currently implemented only by `BorrowedBacking`.
   Production VecBacking/VecBounds/WasmBacking remain unadmitted. The real formal
   owning seed (`resource_admission.rs:277–343`) initializes a three-page Vec
   image and reaches only first-fit Runtime/alignment-one admission. Broader
   fragmented, aligned, Store and origin examples execute natively. The 19-report
   scope and 195-file complete translation inventory are consistent, but are not
   a fresh full-core SMT replay.
4. **N8 target/substitution precision.** The native64 crate test also passes at
   baseline; the Wasm32 paired witness distinguishes the correction. The witness
   uses Global allocation and constructs Root metadata directly, rather than
   proving Arena format/provisioning. `minima_owner.py:70–73` needed exact-once
   checks binding allocator/import substitutions to actual SDK declarations.
   See the [Minima note](../../../verification/docs/workstreams/minima-batch7.md) for the correction and
   target evidence; this review adds no runtime defect or measurement.
5. **N10 key-model and caller premises.** Trusted BTreeSet membership is stated
   through deep models (`stdlib.rs:11–21`). Nonempty visited/rows correspondence
   needs an injective key deep model as well as faithful Rust equality/order;
   "lawful equality" alone is too vague. The inventory checks only admit/charge,
   without a deductive caller establishing the empty-state premise and repeated
   insertion. Add a small `u64` client. Also reverse-check the source bytes after
   stripping the strengthened generic bound inserted into erasure targets.
6. **N6 control/statement limits.** Failure to prove `partition(invalid)` or an
   invalid step can reflect solver incompleteness. Add positive proofs of each
   mutant's invalidity, then keep the independent wrong-assertion controls.
   Similar control reasoning applies to buddy-partition/global-bins models.
   Native list effects cover singleton/empty lists; pop assumes bump equals
   capacity. Ghost-chain to actual pointer/index embedding remains a premise.
7. **N3 proof-client and read-origin issues.** Uniform read data did not
   distinguish requested window origin. Use distinct/arbitrary bytes plus exact
   offset checks. Raw-derived external shared neighbors coexisting with the
   callback's whole-buffer mutable reference are not valid loan evidence under
   Stacked Borrows; Kani supplies no aliasing model. The final owned-buffer byte
   check supports the frame observation, not that external-reference claim.
   Sparse callback ownership and `VecBounds::contains` remain formally open.
8. **N1 admission wording/TCB.** `run_receipt.verify_staged` rechecks the listed
   files; the staged inventory is complete when sealed, not continuously proven
   free of added files. Native compiler checks pin a launcher hash/version but
   not the driver library and target sysroot as Kani's installed-tree admission
   does. These are host/tool trust limits, not SDK runtime defects.
9. **Other precision.** N5 is an honest native-only seed; its native receipt
   should not describe symbolic Kani windows. N9's inspected production scalar
   effects match the stated seed, without arbitrary cache/publication ownership.
   N2's provisional compound-array/member correction was already known
   insufficient; it had to remain quarantined. The historical `29d92b04`
   2,613-leaf and `f4c23a0a` 2,615-leaf headlines describe the same goal population
   with different splitting, not increased coverage.

## Meaningful remaining proof scope

| Layer | Next producers/consumers still needed at review time |
| --- | --- |
| Page authority | Chainable completeness+effects contract; growth-success completeness; exhaustion with provider-refusal caveat; scan termination; production backing admission starting with VecBounds. |
| Physical memory | Sparse callback ownership despite `dyn RetainedBounds` frontend barrier; native growth/relocation; Wasm world and RuntimePages authority. |
| Buddy allocator | Deductive acquisition with live-span token; orders 0–5/multiple pages/fresh PageSource; release and final provider return. |
| Slabs | Ghost-chain embedding into real cells/indices; populated-list link/unlink; buddy-backed span creation/retirement. |
| Minima | Owner/generation histories; physical page retirement; collection/linear disjointness; exclusive stable domain plus Nyxus metadata. |
| Hylix | Resident/dirty coherence; pooled slots/Rc pins; Arena/Store publication and cold path. |
| Ashroot | Full planner invariant/FnMut graph callback; actual storage bridge; index-replace delta. |

Trust remains in patched Creusot/Why3/provers, Kani/CBMC, Verus, Perm/stdlib
specifications, eight page-pool primitive bridges and equality imports, and N10
stdlib/key-model laws. Kani's std/alloc/TLS/raw-pointer model is not a Rust aliasing
proof. Formal checks target native64 little-endian; Wasm32 examples compile/execute
but do not establish target refinement, and the raw wasm64 attempt lacked `core`.
PocketIC binary hashing does not prove IC-source provenance. Receipts authenticate
host admission, not verifier soundness. Git storage, ambient ancestor Cargo
configuration discovery, external loader/system behavior and non-adversarial
concurrency remain environmental trust boundaries.

## Later integration disposition — separate from the frozen review

This section reflects root `6594b158a9c26e2cc87a7ae2654f6122b2348fc1`, not new
Opus inspection or requalification of the frozen findings.

- **N3 authoring repair:** `b63946f8` integrates safe subloans formed inside the
  admitted mutable capability, arbitrary read data, exact origin checks and a
  separate wrong-origin control. Native compiler/execution controls pass at their
  recorded repaired source. The [callback note](../../../verification/docs/workstreams/native-callback-batch7.md)
  withdraws the external-loan interpretation and explicitly leaves fresh
  corrected-backend solver qualification pending.
- **N6 model repair:** `93f24ec8` integrates positive mutant-invalidity theorems.
  The [slab note](../../../verification/docs/workstreams/slab-chain-batch7.md) separately records 34/34
  model VCs and five designated controls at `bd79b40c`; the historical native
  component results are not relabelled or widened to populated lists.
- **N8 source binding:** `b3634f6a` adds exact source checks for witness
  substitutions and clarifies native-versus-Wasm32 regression and direct fixture
  construction. It does not alter the already reviewed SDK correction.
- **N2/backend:** root integrates conservative removal of the two speculative
  C+X rewrites and separately reviewed ordinary backend admission (`c8e6133e`,
  `70abb1b8`). The frozen provisional candidate is not retroactively qualified;
  consult the [admission review](kani-backend-admission-batch7.md) and
  [backend provenance](../../../verification/docs/workstreams/kani-provenance.md) for current artifact
  gates. This document runs no backend and establishes no new solver theorem.
- **N7:** `6594b158` integrates the separately qualified
  [conditional direct resize](../../../verification/docs/workstreams/resize-success-batch7.md), which the
  frozen Opus session did not inspect. Its selected-path/initialized-storage
  boundaries remain in force.
- **N4 documentation:** the linked claim/authority notes now list the missing
  exported postconditions, same-execution composition gap, proof-side backing
  restriction and formal-versus-native witness population. No proof is changed.

The integration owner handles the shared status table, README and any fresh
integrated replay separately. N1 compiler/staging limits, the N10 premises/client,
and all wider ownership/target consumers above remain open unless another
source-qualified report explicitly closes them. Historical full-core identity
remains `f4c23a0a` (180 reports/657 goals/2,615 leaves); this review adds no goals.
