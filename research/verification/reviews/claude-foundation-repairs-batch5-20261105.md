# Fifth-batch foundation repair reviews: Claude Fable 5.1

The independent read-only reviews below ran through the actual Claude CLI with
`--model claude-fable-5-1 --effort max`. Each returned an authenticated
`modelUsage` entry for `claude-fable-5-1` with nonzero output. Available tools were
Read, Glob and Grep; no compiler, solver, shell, nested agent or write capability
was enabled. Owner checks confirmed the frozen factory and SDK were unchanged
before and after each review. The SDK identity was
`409a7176096c06c2dd9b7e491e8dc630951e83b4` throughout.

The renewed whole-layer review used factory
`9a1ce49d6fddcc07d9aa940ad76f07fd4a79bb8b`. Its first narrow addendum used
`69a532817eec0b96238d11ead975bb7f67559200`, covering the fixture roles,
compiler-diagnostic isolation, actual derived-helper negatives, automated native
witnesses and pointwise-contract clarification. The final initializer/scope
addendum reviews `29d92b04`. Source identities supplied by
the owner are distinguished from reviewer observations in the reports.
The original [whole-layer review](claude-foundation-batch5-20261105.md) is
preserved separately. These reviews do not certify owner-run solver/control
results; those qualifications retain their own exact source identities.

## Owner reconciliation

N1 is repaired by `2e40898c` and freshly qualified on the pinned native compiler:
Index executes one native fixture and Perm executes both fixtures on every run,
then rechecks their records through translation and proof. N3's fail-closed
whole-crate gate has since been exercised by the native and component replays;
the subsequent complete `29d92b04` positive closes the repaired initializer and
all other admitted reports. Final control and formatting/task-equivalence
acceptance is recorded in the parallel report.
The `69a53281` addendum's only actionable item was stale documentation naming
`cloned_Option_ref_Run`; the current gate note now records the actual exact
`clone_Run`/`cloned_Run` pair. Later owner qualification notes also supersede the
reviewed text's pending-native status.

N2 remains a finite consumer and trusted-helper obligation: current allocator
indices use scalar operands, and the designated E0499 control checks reuse of
the same permission. No generic syntactic call-free checker was added. The
optional proxy-version working-directory hardening and positive-role coverage
assertion are not required to support the current concrete fixture claims;
initial compiler resolution remains explicit trust. A single-grower scan alone
cannot create or prove a nonduplicable Wasm/world capability. Concrete-law
implication wrappers, that actual authority, live payload transport and universal
whole-partition allocator composition remain next proof producers.

The authored reports below retain their original wording. Line numbers describe
the reviewed frozen sources. Owner-run proof evidence is recorded in the
[parallel report](../../../verification/docs/parallel.md), not supplied by these source reviews.

## Renewed whole-layer review at 9a1ce49d

Review complete. Everything below comes from reading the frozen worktree; I ran no compiler, solver, test or agent, so nothing here is solver qualification.

**Identity and scope.** Factory `9a1ce49d6fddcc07d9aa940ad76f07fd4a79bb8b`, SDK `409a7176096c06c2dd9b7e491e8dc630951e83b4`, read-only worktree `/srv/shared/code/newstack/playground/verification-20261105-05/claude-delta5`, reviewer `claude-fable-5-1` at max effort, tools Read/Glob/Grep only, upstream Creusot source consulted for the unpatched erasure checker.

**Bottom line.** I found no concrete implementation counterexample in the bottom layer and no current false theorem. The three frontend false-equivalence bugs are fixed by the committed patches as read, each with a designated control. The sealing and inventory gaps from the earlier reviews are closed in source. What remains are qualification gaps around the frontend's native witnesses, one mechanical tightening of the permission-place consumer boundary, a fail-closed risk in the pending whole-crate replay, and the honest Wasm admission frontier.

## Findings

**Prior findings closed in this source** (my earlier F1 to F5 and the Astra items):

- F1 zero-request export: `claim_proof` now exports the exact event, clean flags and `initialized_run` at `verification/proofs/page-pool/creusot/claim.rs:375-393`, backed by `zero_payload`/`grow_pages` ghost effects at `provider.rs:252-278,333-360` and the dirty-handout rule at `provider.rs:196-214`. I checked the zero range against production `page_pool.rs:342-348`: under `saved_valid`, `committed` equals the old physical count, so the exported interval is correct.
- F2 no `PhysicalState` inhabitant: `borrow_control` at `provider.rs:43-57` plus the real `Perm::from_mut` split at `resource_admission.rs:81-108` construct one from an actual exclusive byte image, with the shared root loan live across initialize, claim and install at `resource_admission.rs:116-151`. This is proof-side `BorrowedBacking`, not SDK admission, and the notes say so.
- F3 wasm32 header divergence: now an executed witness, `targets-config.md` table and `proofs/platform/targets/header.rs:6-32`. The native64 validator iff still must not be exported to wasm32 unchanged; the notes state this. Parity in `validate` remains a product design choice, not a defect.
- F4 config precondition: discharged by const assertions in `tools/target_configs.py:53-67` using the extracted `config_well_formed` body.
- F5 gate hygiene: source manifest `kani_obligations.toml`, `EXPERIMENTAL_UNQUALIFIED` for research suites at `kani.py:229-233`, backend-warning rejection at `kani.py:222-227`, all model controls automated at `creusot.py:478-480`.
- Astra items: fresh whole-crate goal inventory with the exact twenty original-source files and twenty-five goals classified unproved at `creusot.py:42-55` and `creusot_report.py:384-448`; metadata-only `Perm<*const [u8]>` with separate root loan; Kani tool-closure authentication at `kani_install.py:114-167`; producer records now seal metadata and both staged files and consumers reconstruct exact sources at `equality_bridge.py:232-285`, `global_bins.py:120-182`, `buddy_numeric.py:104-157`.

**Category 1, concrete implementation counterexample: none found.** I reread `page_pool.rs`, `transient.rs`, `wasm.rs`, `memory.rs`, `region.rs`, `stable_capacity.rs`, `runtime_heap.rs` on the paths the proofs leave open: empty provisioning, Vec relocation, `RetainedBounds` windows, the KEEP path, run geometry and release identity. Nothing new.

**Category 2, proof or acceptance unsoundness or material overreach: none material.** Items worth recording:

- **N1, low severity, high confidence, qualification gap.** The native evaluation-order witnesses that justify the index and callee repairs are hash-bound but never compiled or executed by any runner. `creusot_index.py:219` only includes `indexing_native.rs` in the input hash, and `creusot_perm_place.py:14` includes `perm_callee_native.rs` but not `perm_places_native.rs`. The semantic claim that the ANF order matches real MIR therefore rests on owner-manual runs. Smallest fix: a step in `creusot_index.qualify` that compiles each native fixture with the production compiler resolved as in `equality_bridge.production_compiler()` and requires its exact sentinel line, and add `perm_places_native.rs` to the perm-place inputs.
- **N2, low severity, high confidence, boundary tightening.** See the erasure section. Current consumers comply, but nothing mechanical prevents a `#[trusted]` raw-alias helper in an index position of an immediate `Perm::as_mut` place. The fixture itself contains such a helper at `perm_places.rs:34-37`.
- **N3, low severity, medium confidence, pending replay risk.** The whole-crate inventory rejects any Coma file outside the proof root for callers without an original-source classification, including goal-free files, at `creusot_report.py:436-439`. Whether trusted originals or `extern_spec!` modules outside a proof root, such as `native/copy_fill` in `provider_zero.py:70` or `coverage` in `allocator_refinement.py:104-106`, emit such files cannot be determined statically. If they do, those runners fail closed until classified. This is the right direction, but the fifth-batch component counts for those lanes predate the gate.
- **N4, informational.** `audit_checked_coma` at `creusot_report.py:344-358` admits exactly twelve helper names involving Config, Owner, PoolError or Run. It is page-pool specific; the allocator crate's `PageHeader` has no derives, so no gap today, and the manifest is correctly described as not a call-graph proof.
- **N5, informational.** `effective_why3_configuration` at `creusot.py:139-155` binds the config directory the tool is documented to use. Whether the pinned why3find also consults a home-directory legacy file is tool trust the runner does not pin.

**Category 3, remaining gaps and smallest next proof** are in the final section.

## Erasure frontend and the alias question

I compared both patches against upstream `erasure.rs` and rustc's index lowering.

- **Index patch.** Base place first, then index, then one `IndexCheck` carrying the array or slice type, then the projection, at `creusot-erasure-index.patch:90-110`; reads happen after all index effects at lines 49-55. This matches MIR's `lower_index_expression` order, including the nested case where the outer check precedes the inner index effect. Primitive `Assign` and `AssignOp` are now RHS-first at lines 66-69 and 79-81, which fixes a pre-existing upstream false acceptance for `*f() = g()` style bodies, not only the new index cases. Projection equality goes through `equate_value` at lines 117-125, so a premature array copy becomes an `ImmutVar` base against a `MutVar` base and is rejected. Non-array or slice `Index` nodes fail closed. I found no remaining order gap for arrays and slices.
- **Perm-place patch.** `permission_deref_args` at `creusot-erasure-perm-place.patch:30-49` admits only the pinned intrinsics directly under `*`, with a `VarRef` pointer bound as `VarValue::Value`. Immutable parameters qualify through `a_normal_form_pat` at upstream `erasure.rs:1274-1283`; `mut` locals and parameters stay on the `UnsafeBorrow` path. The callee expression is normalized exactly once before pointer and permission on both paths at lines 11-15 and 68-70, so the dropped `*calls += 1` acceptance is gone. Effects inside a Ghost-typed permission argument are retained because `a_normal_form_expr` normalizes the block before the ghost binding is skipped, upstream `erasure.rs:1213-1219`.
- **The alias question.** Materializing `&mut T` for the statement changes nothing observable for an execution that touches the pointee only through that place. An execution that mutates or reads the pointee from inside the index or field operand needs access to the same object. In checked code that access requires the same `Perm`, which `Perm::as_mut` already borrows mutably for the statement, so rustc rejects it with E0499 or E0502; the `alias-reuse` control at `creusot_perm_place.py:71-76` and its validator at lines 21-37 pin exactly that. A second `Perm` to overlapping bytes cannot exist in checked code because `Perm::new`, `from_mut` and `split_at_mut` all consume or borrow the parent. The only remaining route is a `#[trusted]` helper that dereferences a raw alias without a permission; its contract would already be wrong in any position, so the fragment introduces no new class of unsoundness. It does make the published scope depend on review of index operands. Current consumers use scalar operands only: `coalesce.rs:68` indexes with `bit / 64`, `buddy.rs:101-103` likewise. Smallest fix for N2: a token check in `allocator_refinement.audit_checked_source` that rejects any call inside the index or field operand chain of an immediate `Perm::as_ref`/`as_mut` place, and a sentence in `perm-place-frontend.md` stating that operands under an immediate permission deref must be call-free in checked consumers. A translation-only acceptance fixture of the trusted-alias case would document the boundary. No tighter patch restriction is needed for soundness of checked code.

## Wasm admission limit and next split

**The limit, stated precisely.** `ResourceBacking` observations at `provider.rs:11-20` are pure functions of the receiver value. `WasmBacking` at `wasm.rs:34-55` is a unit type recreated on every `pool()` call at `wasm.rs:56-60`, so any receiver-only `resource_pages` would be a constant. Combined with the trusted `grow_pages` postcondition `page_count(^state) == max(old, pages)` and `physical_bound(^backing, ^state)` at `provider.rs:255-264`, a successful growth would make the trusted contract unsatisfiable. An `impl ResourceBacking for WasmBacking` would therefore introduce an inconsistent trusted axiom, not merely an unproved one. The absence of that impl is correct, and this is an open admission boundary, not a current contradiction.

**Minimal honest interface.** Move the observation from the receiver to a nonduplicable ghost `World` carried inside `PhysicalState`, with `pages` and payload sequence fields, and restate `physical_bound`, `observed_pages`, `grow_pages` and `zero_payload` over that world. Keep `BorrowedBacking` as the one concrete instance where the world is the borrowed image. For Wasm, one explicit trusted leaf is unavoidable: the creation of the world token at `ensure_pool`, `wasm.rs:103-131`, asserting sole linear-memory authority and that `CONTROL_BASE` names the control page. Counting `memory.grow` sites does not prove that; grep shows the only sites at `wasm.rs:397-398`, but a build-time artifact scan in `cdk-rsx-wasm` that the compiled module's sole `memory.grow` lies in `ensure_memory`, plus the existing platform primitive model at `proofs/platform/kani/primitive.rs`, would make the premise checkable rather than asserted. A wasm32 export additionally needs the header-width normalization noted above.

**Prioritized bottom-up split.**

1. Fresh frontend and consumer replay on the new pinned binary, including N1's automated native witnesses and confirmation of N3's outside-file classification.
2. Discharge the generic concrete-law correspondence for `BorrowedBacking` with checked instance wrappers whose contracts are the four generic trusted laws specialized to the fixed backing. The checked shadows at `resource_admission.rs:17-35` and `borrowed_zero.rs:6-19` already carry the needed facts.
3. Universal strengthening of `release_metadata_proof`: the ghost `cell` at `coalesce.rs:38` appears only in ghost positions, so the loop invariant can be quantified over all cells without touching the program; the per-cell imports at `steps.rs:17-38` need forall versions.
4. Connect the Kani split fragment, counter prefix and bins to a Creusot `acquire_span`/`release_span` with a `PageSource` TCB in the `provider.rs` style; the Verus partition and bin models stay conditional until that representation relation is proved.
5. World-token admission as above, then `ensure_pool` as the first real client composing `initialize_proof`, the lifecycle lemma, `install_store_proof` and `recover_runtime_proof`.

The complete page-pool and native producer replay remains pending, and nothing in this review substitutes for it.

## Final source addendum at 69a53281

**Verdict:** all five deltas close their intended gaps in the current source, and I found no regression. The one actionable item is documentation drift: gate-hygiene.md still names the wrong helper for the `cloned` admission control. Two optional hardenings follow.

**Identities:** the session git snapshot shows HEAD 69a53281 on verification5-claude-addendum5, matching the requested factory prefix, and cdk-rsx/.git/HEAD reads exactly 409a7176096c06c2dd9b7e491e8dc630951e83b4. The worktree's own git metadata lives outside the sandbox, so I reviewed current file state only and could not diff the five commits. Statements that bodies, contracts and tool patches are unchanged are supplied facts, not verified here.

## Findings by delta

**1. Fixture roles, 145e0487.** The gate at creusot_frontend.py:58-72 returns authored source byte-for-byte for the `proof` role and otherwise flips exactly one marked module to `#[cfg(all())]`, after requiring the marker count to equal the declared module list, no pre-enabled marker, and one exact marker-plus-header per module. The markers appear only in the three fixtures, with counts matching the declared lists. Logical runs therefore compile only `proof`; translation-only modules are not compiled, so they cannot be translated or relabeled. The whole-crate inventory stays strict: creusot_report.py:436-445 requires the checked goal set to equal the expected set and, for Index, permission and frontend callers, zero outside Coma files. Translation and erasure cases never reach the inventory or prove path; they print only the "not logically proved" line at creusot_index.py:222-224 and creusot_frontend.py:250-252. Each translation module has its own positive case and its negatives select that module, with test_creusot_fixture_roles.py:40-41 pinning the rejection path prefix to the selected role. The frontend's generated Clone producer stays a checked report through `crate_reports` at creusot_frontend.py:79-83 for both the positive and wrong-tag cases, with proof root equal to the crate root so the whole crate is enumerated. No logical obligation is skipped.

**2. Alias diagnostic, a9fc1fa8.** creusot_perm_place.py:38-39 now slices the log from the sole `error[E0499]` header and reads locations only from that slice, then requires the resolved staged path and the single anchor line at :40-45. Closure still holds: exactly one primary error header via creusot_frontend.py:109-113, exactly one coded error with the E0499 text and the "first borrow later used here" label at :32-36, and exit code one at :30. The regression at test_creusot_perm_place.py:28-29 puts a warning with a different location ahead of the error; :37-41 refuses a wrong line and an extra E0308. The resource compiler controls carry the same isolation at resource_admission.py:102-109 with their own regression at test_resource_admission.py:87-98.

**3. Derived-helper negatives, 6020b7b6.** The mutation at resource_admission.py:68-71 inserts the snippet only after the single `actual_owner_witness` header, present once at resource_admission.rs:252, and adds no function, which test_resource_admission.py:114-126 checks against the method list. The flow at resource_admission.py:160-173 requires strict translation to succeed, runs the inventory with no prove step, and accepts only the exact message built at creusot_report.py:358 from the sorted leak list. Sorted order equals the declared tuple order for both controls, so the exact string comparison is sound. Any other failure, including a partial list with only `cloned_Run`, a different file, or a Why3 failure, fails closed per :78-79 and the tests at :128-147; an admitted helper raises at :173. The helper audit runs before Why3 printing per file at creusot_report.py:413-416, so it precedes the outside-file check. The positive run stages unmutated proof files.

**4. Native witness automation, 2e40898c.** native_witness.py resolves the compiler through the existing `production_compiler` with its override, then at :37-47 requires a regular executable, the exact pinned version string, a content hash, and re-resolution equality after the version call. Compilation at :105-109 uses edition 2024, the pinned target, unwind panics and a staged copy, and requires exit zero plus a regular executable artifact. Execution at :112-115 requires exit zero and stdout equal to the sentinel plus one newline. The source, compiler, checkout and sealed-file recheck runs before compiling, between compile and run, and after run. The receipt is sealed by hash into the in-memory ticket at :120-123, and creusot_index.py:142-143 re-verifies it after every translation and every prove step through `verify` at :54-80, which re-hashes sources, re-runs git and the compiler version, and requires the exact witness set, exact record keys, zero exit codes, six non-symlink artifacts with matching hashes, the executable bit, staged bytes equal to authored bytes, and exact stdout. Both runners pass all three native sources, including perm_places_native.rs at creusot_perm_place.py:14-19, and the witness sources join the hashed inputs at creusot_index.py:150-154. The eight synthetic tests cover drift at six points, malformed record hashes, compile and run failures, three sentinel variants, equal-content symlink replacement and runner wiring. The trust claim in index-frontend.md:73-83 matches the code: the compiler hash is recorded, not pinned, exactly as in the equality bridge.

**5. Pointwise clarification, 5920eded.** The contract at coalesce.rs:19-29 quantifies conservation over the single ghost `cell` parameter declared at :38, so the comment at :98-100 and allocator-refinement.md:102-106 describe the export accurately. Only comment and prose changed in what I read, and parallel.md:622-623 is consistent.

## Actionable items

- **Doc drift, low severity, high confidence.** gate-hygiene.md:168 says the `cloned` control rejects exactly `cloned_Option_ref_Run`, and :154-155 cites the same name. The code at resource_admission.py:55 and index-frontend.md:157 record `clone_Run` plus `cloned_Run`. Repair: correct the two sentences. Qualification: documentation checks only.
- **Optional hardening, low.** With a rustup proxy supplied through the override, the version check at native_witness.py:41 runs in the process directory while compile and run use the staging directory, so a proxy could in principle select different toolchains. The default path is the real toolchain binary and the equality bridge has the same shape. Repair: pass a fixed working directory to the version call. Qualification: the synthetic tests plus one fresh runner replay.
- **Optional test, low.** The roles test asserts every translation module is selected by some case but not that each has a rejection-free positive. Each does today by inspection.
- **Later note.** index-frontend.md:89-90 and perm-place-frontend.md:74 still say fresh automated qualification is pending; the supplied 2e40898c result can be recorded with receipt identities.

## Limitations

Read-only review with Read, Glob and Grep; no compiler, solver or test execution; no git diffs. The owner-run statuses for a9fc1fa8, 6020b7b6 and 2e40898c are supplied facts. The pending complete-core proofs and native matrices are not certified by this review, and nothing here extends the trust claim beyond initial compiler provisioning and captured binary drift.

## Final initializer and scope addendum at 29d92b04

The final actual CLI review used factory
`29d92b044390500f385f6a8516052210d1f7217e`, the same SDK pin and maximum effort.
Its returned `modelUsage` key was again `claude-fable-5-1`; owner checks confirmed
clean factory/SDK identities before and after. Read/Glob/Grep remained the only
enabled tools. The supplied exact diff covered only the frozen header snapshot,
checked pure header-assembly lemma, its explicit report registration and the
initializer/handoff/claim/all dispatcher. Both independent requested reviewers
therefore inspect the final core proof source, while solver acceptance remains
separate.

The inventory observation below is reconciled by source identity: `6020b7b6`
had 179 admitted files/655 main-imported goals; the new helper and its imported
obligation make the freshly printed `29d92b04` inventory 180 files/657 goals.
The earlier 179/657 records retain their older source/trait-import identities.
Historical counts are not relabelled as current runs.

**Verdict: no concrete bug or weakening found in the delta.** All four changed files in the worktree match the supplied post-image, and every item you asked me to verify checks out by reading. Frozen identity as supplied: factory 29d92b04, SDK 409a7176, tools 6jsb7a72jzazhdgzpil4sh0w75lk8a70. I did not run git, so worktree-equals-commit and diff-equals-commit-range rest on your check, not mine.

**5965 (page snapshot).** Only ghost text changed. The two new `snapshot!` lets follow the existing `original_words` pattern and are erased. The two `written` updates swap `page_count(**state)` for `*header_pages` inside `snapshot!`. Both `header_proof(0/8, observed_pages(...))` runtime lines appear as unchanged diff context. The `initialize_proof` requires/ensures, `initialize_without_growth`, `header_format`, `initialized`, the `extern_spec!`, the trusted list, `why3find.json` and `WHY3_MAIN_DEFAULTS` are all outside the diff. The new `page_count(**state) == *header_pages` assert is backed by `control_mut`'s page-count-preserving ensures in provider.rs.

**29d (header lemma).** `header_format_written` is `#[check(ghost)]` with an empty body and the single `well_sized` prerequisite. No trusted marker, no axiom, no self-reference, and it passes every audit regex (not `_proof`, no `.backing.`, no `ptr::`). Its ten `set` entries match the ten `header_format` conjuncts one for one, and match the ten `initialization_prefix_write` steps in the same order with identical index and value terms. With ROOT_BYTES 512 and HEADER_OFFSET 576 the indices are words 64, 65, 72 to 79: distinct, below the owner table at word 80, and inside the 8192-word `well_sized` length, so the lemma is non-vacuous. `Seq::set` is the Why3 builtin with no precondition. The caller already needed `well_sized(header_before)` for the first prefix-write step. Linkage is the existing `physical_words(**state) == **written` assert after the tenth step. The EXPECTED entry is added, and `goal_inventory` runs with the full EXPECTED regardless of scope, so a missing Coma file or main goal fails closed.

**20c1 (scopes).** `PROOF_SCOPES` is the single source for both selection and report validation. `scope_paths` reproduces the old tuples exactly: `handoff` equals the old `initialization` paths, `claim` is unchanged, `all` is `page_pool/proof`. `scope_reports('initializer')` yields exactly the 7 `initialize/` reports including `initialize_proof`. The string `initialization` is gone from creusot.py, and no doc, script or CI file invokes `--scope` on creusot.py. Controls remain all-only in both `run()` and `main()`. Focused runs no longer append the 11 controls. `inputs.json` and the PASS line still record the scope. The focused-run test would have failed under the old dispatch, and the initializer test's inclusion/exclusion assertions are independent of the implementation. `test_creusot_report.py` derives fixtures from EXPECTED, so no fixture is stale.

**Observations, non-blocking:**
- Low: five docs hard-code the 179-file inventory (resources.md, gate-hygiene.md, initialization-handoff.md, parallel.md, page-authority.md). The fresh inventory is now 180 files. Refresh after the full replay.
- Informational: the docs say 657 goals while your background says 655. Worth reconciling, but it is not touched by this delta.

**Limits.** This is a source reading, not solver evidence. Provability of the lemma and of the aggregation in the 364-line VC is inferred from term shape and constants. The full positive run and the 11 controls remain pending and uncertified, and they must retranslate the new lemma since it lives in a shared proof input.

## Final open-only control support at a7bcc7d6

The final host-only control repair is source
`a7bcc7d609ad4cdc908f9c513850bb041027dd04`, with unchanged SDK and tool pins.
Both actual paired controls qualify there: each has exactly two inventoried
reports/two goals, one closed existing ceiling-producer leaf and one designated
open negative-anchor leaf. No global validator or proof source was weakened.
The owner also freshly translated the default proof and required all 32 staged
hashes and complete printed goal sets to match the `29d92b04` positive baseline.
This review is source-only and does not supply those execution results.

The actual CLI again used maximum effort and returned authenticated `modelUsage`
key `claude-fable-5-1`; owner factory/SDK checks remained clean before/after.

**Verdict: no material counterexample found.** The on-disk `verification/tools/creusot.py` matches the owner-supplied diff. This is a source-only reading, not prover evidence, and the worker's fresh results are not mine to certify.

**What I confirmed by reading**

- **Exactly two controls are paired.** `MODEL_CONTROL_SUPPORT` at `creusot.py:83` holds only count-model and equality-model, both pointing at `counting/ceil32_model_checked`. `model_control_paths` at `creusot.py:353` yields two paths for those and one for every other model control, and the same `selected` tuple feeds both the translation and the prove invocation at `creusot.py:433` and `creusot.py:481`.
- **The support producer is real and independent.** `ceil32_model_checked` at `counting.rs:43` has an executable u128 body with an arithmetic postcondition and is itself the ceil-model anchor, so its contract is known to be prover-sensitive. The count-model mutation touches only the `bit_population` base case and the equality-model mutation touches only `same_fields` in `equality.rs:48`. Neither is referenced by the ceil producer. No tautology or self-proof.
- **Report consumption is tight.** `validate_negative_directory` at `creusot_report.py:281` requires exactly the two expected report files under the proof root, each report's goal set equal to the fresh Why3 inventory including imports, every non-designated goal closed, exactly one open leaf under the designated anchor main, and total closed leaves positive with total open equal to one. The inventory stays the full crate enumeration because `goal_inventory` is still called with the complete expected map.
- **Exit and diagnostics are exact.** The paired branch demands an int exit code equal to 1, rejecting bools and signals. It requires the only `Goal Coma.` line to name the designated goal and the only root error lines to be the single-unproved-file error and the launcher failure. In the Creusot source, `why3find_wrapper.rs:107` returns that launcher error without added context, and `main.rs:23` returns an anyhow result, so Rust prints the exact `Error:` line and exits 1.
- **Other behavior is unchanged.** The positive branch still uses `scope_paths` and `validate_directory`. The four non-paired model controls take else branches identical to the old code. The inputs manifest fields are unchanged. Callers in `equality_bridge.py:313` and the dispatch test only use control names.
- **The new test matches the code.** Each expected failure message in `test_creusot_model_control.py` corresponds to a `require` message on the path it exercises, and the argument slicing checks both invocations carry the same two paths.

**Residual notes, none material**

- The single-unproved-file string and the `Goal Coma.` line format come from why3find, whose source is not in the local tree. Prior passes already depended on their presence. The new exclusivity check can only fail closed if why3find emits extra lines.
- The log regexes scan translation output too, but translation must already have exited 0 before proving.
- The end-to-end unit test requires the real pinned tool path to exist at `creusot.py:392`, which is an environment dependency only.
- The reused failure message naming the equality model for all model controls is cosmetic.
