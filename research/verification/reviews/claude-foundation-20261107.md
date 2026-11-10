# Claude Fable 5.1 review of the CDK verification foundation

Actual Claude Fable 5.1 (`claude-fable-5-1`), **maximum effort**, reviewed
factory `8574e2d2a6c571454fbcdcfad550b9502cad41f9` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` on 7 November 2026. The user
explicitly selected Fable for this review. CLI 2.1.316, initialization,
assistant responses and the final nonzero-output model-usage record identify
that model; the process exited zero after 971.5 seconds.

Only Read, Glob and Grep were available and used, with restricted permissions,
customizations/MCP disabled and no nested agents. Owner-captured factory/SDK
identities and clean status matched before and after. No compiler, verifier,
test or installation was run. This is independent source criticism, not a new
proof qualification or reconsumption of deleted historical evidence. Reported
batch results remain attached to their original source identities.

The reviewer text below is retained unchanged. The owner qualification afterward
records source checks of its recommendations; an external review is not an
instruction to change runtime code. No new runtime defect was confirmed and the
cumulative fix counter remains **2**.

## Reviewer assessment

The owner-captured identities are factory `8574e2d2a` and SDK `16bbcc1f2`; I could not run git, so they are disclosed as owner-reported. This was a read-only source review: no proof, test or compiler ran, no hash was recomputed, and the owner's batch-13 pass, 65 audits and test counts are treated as historical source-documented results.

**Verdict.** The ten batch-13 lanes do what their scope notes say. I traced each lane's staged program back to the production body it names and found exact-byte selection, reversible specialization checked at run time, pre-run obligation inventories, designated negatives, and fresh goal enumeration before proof search. No claim I examined promotes a bounded, projected or native result to a general theorem. No new runtime defect is confirmed; the counter stays at **2**. The program's weakness is structural rather than local: the lanes prove real theorems about real bodies, but each against its own executable projection of the same lower seams, so nothing yet composes allocator, engine, Store and upgrade. A second, fixable weakness is that policing of authored proof premises is per-runner and uneven.

## Findings

1. **Medium, admission consistency: unchecked-premise gates differ per lane.** `nyxus_slabs.py:45` blacklists six tokens; `minima_mapping.py:51-53`, `ashroot_stable_rows.py:118` and `ashroot_schema_integrity.py:35` regex-check Kani assume/stub/contract macros; `migration_builder.py:186` and `tree_migration.py:167` forbid trusted/assume/extern_spec words. `store_childmap.py` has no premise gate at all, and its checked file legitimately contains an `extern_spec!` leaf at `projection.rs:73-79`. `store_dirty.py`, `store_records.py` and `tree_deletion.py` rely on file pins only; `tree-deletion/support.rs:96` uses `kani::assume` for bounded probes, which is benign because every bound is nonzero. Mitigations exist: required covers must be satisfied and registered assertions must be Success, so total vacuity is caught, and Creusot's goal inventory catches a trusted-away goal. What is not caught uniformly is a domain-narrowing assume or an added trusted helper in a lane without a gate. Claim affected: the batch rule that every result retains explicit lower laws at `parallel-batch13.md:34-36`.

2. **Medium, trust-boundary documentation lag.** `creusot.toml:47-53` pins eight frontend patches, but the frontend qualification guide at `creusot-toolchain.md` describes six and omits the index and permission-place patches. Both have their own notes, `index-frontend.md` and `perm-place-frontend.md`, and the former records two evaluation-order defects found in a prior patch version, which is exactly why the summary guide should list them. Separately, `kani_install.toml:13-17` pins a locally built CBMC replacement whose patch removes the constant-plus-offset recursion in `cbmc-nested-offset.patch:5-34`; neither `kani-provenance.md` nor the batch-7 admission review I read states the triggering case the patch corrects. Claim affected: `page-authority.md:139-141`, which says the frontend qualification covers the pinned extensions.

3. **Low to medium, suspected robustness, not a confirmed defect: ChildMap pop-before-detach.** `children.rs:224-232` and `251-265` pop the BTreeMap entry, then call `detach`. The sibling `take` at `children.rs:207-223` detaches first. If `detach` returns an error after the pop, the directory slot keeps parent and ATTACHED state at `scope.rs:160-162` while no container references it, and nothing retires it later. That is a leaked module cell, not corruption. Every failure mode of `detach` I could identify requires an already inconsistent or poisoned store, so I did not find a consistent-state trigger. Lane A preserves this ordering and explicitly excludes the error path at `store-childmap-batch13.md:47-49` and `clear.attrs:5-6`. Remediation direction: detach before removal, as `take` already does, at zero runtime cost. This does not change the fix counter.

4. **Low, admission: unregistered assertions may be Unreachable.** `kani.py:285-288` admits Unreachable for non-registered checks in positive suites. The limit is documented at `composition.md:165-167`. Only `minima_mapping.py:54-60` checks that every authored function and assertion is registered. Finding 1 and this one share one fix.

5. **Low, honest but important seam: the Hylix TLS entry is replaced in the Store lanes.** `store_dirty.py:56-57` and `store_records.py:116-119` substitute a direct `&dyn Storage` for `with_storage` and `with_storage_read`. The reentrancy refusal and quarantine logic at `context.rs:119-155` and `212-242` is executed formally only where lanes call actual `using`, for example `ashroot-stable-rows/kani/protocols.rs:3`. The notes say so; I list it because it is the join most likely to hide a frame-finalization ordering error.

6. **Informational: seals are owner-controlled digests.** `checkpoint_seal.py:1-2` says so. An audit reconstructs staged bytes, declarations and report validation, but cannot detect a fabricated report produced without a verifier run. The fresh integration rerun recorded at `parallel-batch13.md:103-135` is the real independent check, and it is the right design.

Positive correspondence checks worth recording: lane G's fragments are exact cuts of `transient.rs:217-230` and `178-194`, and its geometry assertions at `owned.rs:49-50` match the production class-zero arithmetic at `transient.rs:537-561`. Lane H splices the complete `release_slab` at `arena.rs:820-864`; my manual trace of the two-sided merge reproduces every assertion in `hylix-coalescing/positive.rs:14-47`. Lane D's substitutions at `migration_builder.py:63-65` are exact against `map_build.rs:111-138`, and its `shape` domain matches the odd-capacity rule at `map.rs:85-105`; the production assert at `map_build.rs:100-103` becomes a proved obligation. Lane C's guard rewrite is proved equivalent over all native inputs by `guards.rs:3-15`. Lane J's reversible specialization ledger at `ashroot_schema_integrity.py:42-53` is the most careful specialization machinery in the tree.

## Coverage and composition

The dependency order in `foundation.md:162-176` is accurate. Real downstream reuse exists in a few places: the page-pool claim chain feeds the borrowed-image resource admission, the equality bridge gates Creusot consumers on fresh Kani producers, and lane C's Creusot loops consume lane C's own Kani guard producer. Elsewhere the lanes meet lower seams through executable stand-ins rather than through a shared contract: a seven-row descriptor table in `hylix-coalescing/support.rs:7-15`, a two-slot resident map in `working-set-load/support.rs:4-28`, a scalar Vec projection in `store-childmap/creusot/projection.rs:3-31`, a two-key owner map in `ashroot-stable-rows/kani/map_law.rs:5-24`, and a range observer in `store-children/kani/allocator.rs`. These are legitimate and clearly labelled, but each is a premise another lane must one day discharge, and none is exported as a reusable versioned contract.

The seams with the largest realistic corruption risk that tests and fuzzing rarely expose:

- **Frame completion ordering.** `scope.rs:186-197` drains pending owners, then flushes records, then the provider frame finishes at `context.rs:177-195`. Records can be taken, retired and reused inside one frame via `hylix.rs:118-157` and `207-235`. No lane proves the whole loop; the batch-10 conversion lane stopped before record finalization.
- **Builder and drain sharing one Arena.** `map_build.rs:142-168` interleaves target allocation with source deallocation. Lane D proves the logical construction under a noninterfering storage law. The actual join runs through `arena.rs:1084-1117` deallocation and header-cache invalidation at `934-939`.
- **Final span return.** Lane G excludes the live-zero branch at `transient.rs:219-224`, so `release_span` and provider page release at `367-398` remain uncovered formally.
- **Eviction under nested pins.** Lane F supplies the victim; the FIFO rotation and pin test at `working_set.rs:436-444` and the nested `visit` path at `543-571` remain open.
- **World authority at startup.** `wasm.rs:103-131` re-initializes the pool on an all-zero anchor and trusts the raw guard that runs before Rust; the unit `WasmBacking` at `wasm.rs:34-55` cannot carry a permission. This is correctly named priority one in `foundation.md:310-314`.

## Next work and maintenance

Ranked by integrity benefit, formal advantage over tests, tractability and leverage:

1. **Actual frame completion loop.** Creusot over the exact `Context::finish` body at `scope.rs:186-197` with a ghost partition of pending identities and record entries into live, dirty, taken. Acceptance: every pending identity destroyed exactly once, each dirty record flushed once before its snapshot drops, `no_loans` checked first, exterior directory slots framed. Negative: reorder the drain after `records.finish`, and separately omit a flush; the exact-once postcondition must fail.
2. **Builder and drain resource join.** Extend lane D's `Storage` model with deallocate and an unread-source ghost set, then prove `values` consumes exactly `len` rows and never allocates a block still referenced by a pending drain frame. Acceptance: target in-order sequence equals the source sequence under reuse. Negative: a storage law that hands a pending block to the builder must break the sequence equality.
3. **Final span return.** Kani over one page image composing lane G's prefix with the final tail from `slab_release_fragment.final_boundary` and `release_span`, with a page source that records exact base and count. Acceptance: one release call with the page base, no call when another live span remains. Negative: a page with a live neighbor must not reach provider release.
4. **Coalescing through the real descriptor cache**, replacing the seven-row table with `arena.rs:495-550` and including one collision pair.
5. **Minima bulk issuance** at `storage.rs:914-979` establishing lane C's injective-map premise.
6. **WorkingSet victim selection** at `working_set.rs:432-478` over the two-slot map, closing lane F's supplied victim.
7. **Ashroot rebuild over the stable carrier**, joining lane J's rebuild to lane I's law through `transform_values` at `stable.rs:333-356`.
8. **Uniform premise audit** as described below, cheap and high leverage.

Maintenance that raises assurance without runtime cost:

- **One shared premise audit** applied by every runner: the regex and attribute checks already in `minima_mapping.py:51-53`, plus a completeness rule that every authored assert and cover in staged proof files is registered, following `minima_mapping.py:54-60`. This closes findings 1 and 4 and lets `kani.py:285-288` become strict.
- **Collapse the duplicated process, seal and audit helpers.** Near-identical copies live in `hylix_histories.py:564-578`, `store_childmap.py:81-107`, `store_dirty.py:277-303` and `minima_wrappers.py:355-381`, with three completion-record formats. Extract once, compare staged bytes before and after, as `architecture.md:110-113` already prescribes.
- **One tokenizer-aware item selector.** `provider_resource.py:30-39` and `platform_providers.py:28-39` count braces blindly; only `physical.py:41-50` rejects braces inside strings or comments. A brace in a string within a selected production item would silently mis-select.
- **Document the full trusted-frontend set** in `creusot-toolchain.md` and the CBMC patch's triggering case in `kani-provenance.md`.
- **Make the context-builder chain explicit.** `store_dirty.py` imports `store_records.py`, which imports `store_conversion.py`; a change in the lowest builder changes two lanes' staged bytes. Pins catch it, but the lane notes do not declare the dependency.
- **Move research suites out of the common runner.** `kani.py:230-234` special-cases unqualified experimental suites inside the same registry as qualified ones.

**Methodology and limits.** I read the two instruction files, the seven navigation documents, all ten batch-13 workstream notes, the batch-10 conversion and commit notes, the risk research, the latest batch-8 review and the backend admission review. I read every batch-13 runner and its proof files, the shared admission modules, and the production bodies they select: the platform transient allocator, page pool, Wasm provider, memory and region, Hylix arena, working set and context, Minima storage, Store scope, backend, children and Hylix records, Hylix ownership, transform and the map builder, Ashroot stable backend and migration, plus targeted greps into the map and index modules. I did not read any runner unit test, the Ashroot database and schema modules, the startup-admission JavaScript, the Verus proofs, or most pre-batch-13 proof files beyond the provider admission and buddy span lanes. I did not recompute any pinned hash, and I did not verify the assertion, goal or artifact counts quoted in the notes. No defect, overclaim or solver result beyond what is cited above is asserted.

## Owner qualification of the recommendations

Two read-only follow-up reviewers checked the concrete findings against the
same frozen source. This triage ran no tests or provers and establishes no new
runtime theorem. The overall verdict is useful: substantial source-bound local
proofs, explicit limits and real but incomplete downstream reuse. The important
remaining work is composition across actual resource and lifecycle boundaries.
The following qualifications matter when turning the assessment into work:

- **Premise gates and assertion discovery:** the uneven preventive checks are
  real. No invalid current qualification was demonstrated. Complete reviewed
  source pins/receipts still bind the old results; adding an assumption requires
  changed source/pins and fresh review. Required registered semantic assertions
  must be present and reachable. Preserve legitimate unreachable implicit
  bounds/overflow/forbidden-call checks; improve authored-helper inventory
  completeness rather than requiring every emitted check to be reachable.
  Minima's extra function/assertion check is local to its authored Creusot files,
  not a general Kani/Rust call-graph discovery mechanism. See the existing
  [authoring boundary](../../../verification/docs/composition.md).
- **Frontend documentation:** the pin contains eight patches and the summary
  guide describes six. The omitted extensions already have
  [index](../../../verification/docs/workstreams/index-frontend.md) and
  [permission-place](../../../verification/docs/workstreams/perm-place-frontend.md) scope notes.
  The CBMC triggering discrepancy and correction are already described in
  [the representation review](../../../verification/docs/workstreams/kani-representation-batch7.md).
  The recommendation is to connect these existing notes and refresh the guide's
  historical qualification labels, not to infer that the backend issue has no
  documented investigation.
- **Final-page return:** the statement that final `release_span`/provider return
  is formally uncovered is too broad. [Batch 11](../../../verification/docs/workstreams/allocator-return-batch11.md)
  checks the actual selected final-release prefix, unlink and exact PageSource
  return with genuine sole-span header/padding/payload resources; its positive
  cohort closed 60 goals. The general slab-to-page resource construction,
  authoritative census and complete public allocation history remain open.
  Next task 3 should compose those existing kernels with actual final slab
  ownership, retaining the generality limits, rather than redo the checked
  selected return theorem.
- **ChildMap ordering:** pop-before-detach is present, but neither reviewer found
  a consistent admitted-state trigger for the suspected error path. This is a
  robustness/composition question, not a confirmed runtime defect. The proposed
  zero-cost characterization is unmeasured: an extra lookup may add work, while
  an entry-based implementation needs borrow/source review and normal runtime
  qualification. No reordering or performance claim is made here.
- **Source extraction:** shared lexical selection is a worthwhile simplification.
  The current brace counters can mis-handle changed Rust syntax, but no currently
  mis-selected body was shown. Many truncations would fail compilation, source
  pins or proof inventory. Canonical reconstruction using the same selector is
  not independent evidence that a newly accepted fragment is a complete Rust
  item. A future token-aware helper should preserve staged bytes for current
  inputs and add designated lexical controls.

The first full-frame and builder/drain proposals are useful eventual acceptance
criteria. The foundation records prior capped full-object callers; begin with
tractable exact-body/resource joins and reuse the checked lower kernels. Do not
repeat a larger SAT history, raise budgets or treat supplied identifiers and
counters as physical capabilities. Synchronous single-upgrade migration policy
and production performance requirements remain unchanged.

This report changes no product or proof implementation. Raw CLI events,
identity capture and the temporary source checkout are removed after review;
this authored assessment and its source identities are the durable record.
