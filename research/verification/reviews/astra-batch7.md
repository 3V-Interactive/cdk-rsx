# Independent Astra review of batch 7

5 November 2026. Astra review at maximum effort, against factory
`8ee4fa6bde3d2c779b1f891d357d5430da5d4018` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Historical qualifications below
retain their original factory identities and SDK `409a7176` where applicable.
This is source review and read-only examination of retained evidence. No compiler,
prover, canister, runtime test or benchmark was launched. N7 and the concurrently
authored backend-admission runner are outside this frozen review.

**Two admission findings require repair before the corresponding fresh claims.**
No additional product defect was identified. The remaining inspected results
support their stated conditional, component or native-only scopes; they do not
compose into a complete allocator, physical-world or durable-engine theorem.

1. **N2: the candidate offset guard is insufficient.** The frozen
   [patch](../../../verification/tools/cbmc-nested-offset.patch), lines 6–21, only rejects an
   indexed expression whose immediate array operand is another `ID_index`.
   In upstream `820ff0f`'s `src/util/pointer_offset_size.cpp`, patched lines
   781–792 and 913–924, a member expression can conceal the enclosing indexed
   object. Both constant-plus-variable rewrites still select an inner subobject
   without establishing that the remaining variable offset stays inside it.
   The existing sixteen-case C matrix does not cover this composition. Reject
   both speculative `C + X` rewrites and retain the byte-extract fallback; a
   deeper syntactic index search would still lack the necessary range premise.
   Keep the separate multiplication/divmod rules unchanged by this repair.
   Expand the paired native/C checks to compound array/member layouts and
   qualify the exact resulting backend before lifting the LINK quarantine.
   The integration owner independently confirmed the residual discrepancy in
   both provisional solver builds. This review did not execute a reproducer.

2. **N5: native execution lacks a compiled-artifact binding.**
   [buddy_owned.py](../../../verification/tools/buddy_owned.py), lines 109–132, rechecks source,
   staging, compiler and installed tools, but never captures or rechecks the
   executable produced by compilation. The native result therefore lacks the
   artifact continuity already required by the callback/Hylix native runners.
   Require a regular executable, seal it after compilation and before execution,
   recheck it after execution, retain its digest with the result, and add an
   independent altered-artifact rejection. Preserve `1ffe2a96` as the historical
   native run identity and qualify the repaired runner afresh. The same
   before-execution capture rule applies to the C diagnostic and Minima native
   target path; their frozen runners first record that artifact after execution.
   This is an evidence-binding defect, not an allocator or Minima runtime finding.

The integrating owner is repairing these findings. Repair-source review and fresh
qualification remain separate from the frozen assessment above.

| Workstream | Source/evidence examined and accepted boundary |
| --- | --- |
| N1 receipts | All 24 retained receipt/staging sets under the receipts worktree match their historical source blobs, including the failed wasm64 attempt and separate target-config replay. The actual positive/negative reports agree with the note. `run_receipt` seals original metadata and staged inputs and checks clean checkout identity; the eight runners invoke its post-action checks. This strengthens admission, not verifier soundness. Overlapping native producers remain overlapping. |
| N2 lowering | The actual diagnostic preserves the production prefix, six Rust clients, MIR/GOTO/C inventory, independent false postconditions and reachability interpretation. It remains explicitly unqualified. Finding 1 blocks treating its initial candidate matrix as backend qualification. |
| N3 callbacks | Complete SDK module staging, dense harnesses, partial-image rejection, native sparse fixture, local assertion manifest and exact frontend/borrow-control checks were reviewed. Its generated outputs had been removed after the worker preserved the note, so no independent raw-result recheck is claimed here. Dense byte effects do not supply sparse format admission, generic alias/provenance, moving Vec growth or Wasm authority. |
| N4 committed claim | [The complete specialized body](../../../verification/proofs/page-pool/creusot/claim_completeness.rs), lines 75–228, is separately linked by strict erasure. `no_fit_before` and the checked rounding/skip lemmas derive success from a committed candidate; the result itself is not assumed. [The owned witness](../../../verification/proofs/page-pool/creusot/resource_admission.rs), lines 275–343, constructs and splits real byte permissions, initializes, derives fit and rejoins the loans. Retained theory inventories and reports at `46fd62c4` reconsume as 19 reports / 114 main-and-imported goals / 419 closed leaves. Existing raw/Perm/provider/std assumptions and partial correctness remain explicit. This is not a new full-core replay or general termination theorem. |
| N5 buddy | Actual full `acquire_span`, one std-owned aligned page, complete seed bins/partition, returned-pointer origin and safe disjoint payload loans are exercised natively. The admitted six existing spans have no proved allocation history. Final native receipt/staging sets match `1ffe2a96`, subject to finding 2. Formal timeouts remain unqualified; no physical allocator contract is available for N6 to import. |
| N6 slabs | The Verus chain/live/bump history invariant, all-77 geometry and Kani source components are distinct results. The component generator expressly omits pointer/index embedding and binds its selected statements by complete source hashes. Actual cells are separately owned words; their correspondence to an owned span remains a consumer premise. The retained final model has 29 closed VCs, with each of five controls leaving only its designated assertion open; the final component and two source-control reports match the documented populations. Repeated model checks are not additional coverage. |
| N8 Minima | The exact SDK diff changes `Root::validate` and one regression. The complete u64 owner bound precedes narrowing and uses the same immutable owner-table borrow; foreign rejection stays first. Both retained final evaluated-source/artifact pairs match their receipts. The four matched completed-work populations reproduce the documented counter differences of 0, 1, 1,024 and 4,096. These are existing Wasm32 body-counter observations with Global metadata allocation, not application latency, memory qualification, Wasm64 execution or a general owner/mapping proof. The actual ownership probe remains unqualified. |
| N9 Hylix | Complete context/WorkingSet staging, the conditional Storage fixture, local dirty-range proof, local manifest and independent controls were reviewed. Removed worker outputs were not independently rechecked. The claims concern the supplied callback/fixture and scalar state; arbitrary callbacks, resident-map/dirty-list coherence, pooled-slot ownership and actual Arena/Store publication remain open. Ordinary Err finalization, discard and trap/IC rollback remain distinct. |
| N10 Ashroot | Actual `admit`/`charge` bodies and strict-erasure controls were reviewed. Retained printed-theory inventories reconsume as 2 reports / 27 goals / 27 leaves; the false postcondition leaves exactly one designated main leaf open with 71 closed leaves. The 22 derived files / 40 goals remain excluded. Trusted BTreeSet/Vec/Result contracts, faithful key order/equality models and storage/callback purity are premises. Finite full-planner tests do not prove arbitrary cascade closure, index replacement or engine integrity. |

N4's fresh specialized contract must be consumed through that checked view; its
new postconditions are not automatically added to the older general claim view.
For N6, the separate model's initialized-prefix lengths are not proofs of physical
byte contents or actual client writes. For N10, lawful logical ordering alone
must not be mistaken for a proved correspondence with an arbitrary Rust `Ord`
implementation: that correspondence belongs to the stated trusted library/key
contract. No current result closes these later composition obligations.

The SDK diff from `409a7176` to `16bbcc1f` contains only the Minima file above.
This review adds no runtime correction; the integration owner's correction count
remains two, comprising the earlier native-image correction and the Minima
correction. Source inspection and archived counter reconsumption add no new
instruction, latency or memory result. Generated evidence remains untracked.

Final source check: factory HEAD and SDK HEAD still matched the reviewed pair,
both tracked trees were unchanged, and this note was the only added file.
The documentation checker passed 1,603 local links in 253 Markdown files.
