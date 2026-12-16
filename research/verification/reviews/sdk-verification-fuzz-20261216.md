# Formal verification and fuzz review, 16 December 2026

**Fix the startup witness and assert which cases the regression seeds exercise.** Then prioritize Hylix
migration reuse and Rechain replay across local and archived history. The first protects owned data
during a synchronous upgrade. The second checks that durable work resumes from exactly the acknowledged
state.

The review below records the original checkout. The [follow-up](#follow-up-validation)
records which fixes and additional checks ran on the revised source.

## Scope and evidence

I reviewed clean unified commit `0de28bca0d792201041980aeff1a97c186fed200` (0.1.5 development), with
Git trees `cdk-rsx` = `f00ea421ae091fdfa132c025154c3962ee49b1de`, `verification` =
`36fa482eb59149dd9931961afcce8c84783bf27c` and `tests/fuzz` =
`a4f6cf26b44638ffb8f3d4ec18972c9f32fe8f5b`. I used the 10 November workspace flattening at `8af4178b4`
as a comparison point. Since then the only edits under `tests/fuzz/src` were in the two Wire targets.
No authored seed changed. Under `verification/proofs` the only edit outside lockfiles was a comment.
Runners, input pins and the SDK bodies they import did change.

[Batch 14](../../../verification/docs/parallel-batch14.md) belongs to factory `22fa4b1af` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Its 64 reviewed artifacts include controls and native
executions. The [eight-hour fuzz run](../../experiments/2026-11-08-native-fuzz-long-campaign/README.md)
belongs to factory `bb9fb6fdf` and SDK `60fd1bbc0b184bc3117e963bb07cdc90d2f0c424`. Neither checkpoint
qualifies this commit.

| Fresh check | Result and limit |
| --- | --- |
| Root `verification` and `proof-audit` | 1,464 Python tests in 135 groups passed. All 72 proof areas passed lexical premise admission. [Eight also invoke a component guard](../../../verification/tools/checks.py). |
| Optional `proof` | Kani passed four allocator geometry and two page-pool equality harnesses. The negative control produced the expected counterexample. |
| Hylix `migration_reuse.py all` | Both the shared-storage proof and its semantic negative hit the 90-second cap. The observer proof, source rejection control and six native cases passed. I rechecked all five records with the audit command. Safe reuse during migration remains unproved. |
| Root `fuzz` | 31 targets passed with 119 authored seeds, one empty input per target and 1,984 generated cases (64 per target, seed 42). |
| Short libFuzzer runs | No reported failures or saved inputs for `graph_nyxus`, `wire`, `wire_types`, `hylix_transform`, `store_migration` or `executor`. AddressSanitizer, 12-second budgets, seed 4701, two workers for the graph and one elsewhere. Hylix transform ran only 34 inputs. |
| SDK native checks | 368 tests passed across Platform, Executor, Wire, Reactor, Rechain and Takt. |

The local dependency cache lacked IC Wire 0.34.10 and FIPS dependencies. I prepared private locked
dependencies and reran the affected tasks. Native SDK tests used the pinned `nightly-2026-10-15`
compiler. Kani 0.68.0 used its separate pinned installation. I did not repeat the Creusot or Verus
campaigns, run PocketIC, or qualify release archives. Findings below concern the checks and their
scope. I found no evidence of an SDK data-loss bug in these runs.

## Fix the checks that can mislead us

### 1. Startup verification has two independent breaks

- The [native witness](../../../verification/proofs/startup-admission/native/app.rs) hashes its
  declared predecessor with `digest(&[])`. Since `e7aa4c9fc` the
  [root generator](../../../cdk-rsx/crates/cdk-rsx-macros/src/root.rs) includes
  `transient::__ROOT_POLICY` for current and previous catalogs. In a disposable stage built with the
  runner's `native_stage`, locked dependencies and the actual generator, `startup-native` exited 101.
  A diagnostic copy showed the witness admitted the current digest and refused the previous one.
  Changing only that digest argument to `&[cdk_rsx::transient::__ROOT_POLICY]` produced
  `STARTUP_NATIVE_OK`. This was a reproduction outside the sealed pipeline. Every
  [startup action](../../../verification/tools/startup_admission.py) calls this witness first. Kani's
  fixed digest values deliberately abstract away the policy calculation.
- The [PocketIC driver](../../../tests/pocketic/root-authoring-lifecycle.mjs) now specifies seven
  checks and eleven expected refusals. The validator requires five of each and an older KEEP label.
  Passing the current names to `validate_ic_result` reproduced both inventory rejections separately.
  The [unit test](../../../tests/verification/test_startup_admission.py) builds its positive case from
  the validator's own constants.

Require successful admission of the independently computed predecessor and refusal with the policy
omitted. Give lifecycle checks stable IDs, keep exact order and multiplicity checks, and test the
validator against the producer's output. Run the native witness when the root macro, catalog or
transient policy changes. Then recheck the wrappers and installed lifecycle. Preserve the separate
[release KEEP chain](../../../docs/release-keep.md).

### 2. A named Wire seed misses its regression

The [130-score seed](../../../tests/fuzz/seeds/wire/accepted_raw_separate_budget.hex) is 137 bytes. The
[target](../../../tests/fuzz/src/targets/wire.rs) checks the raw packet only when decoding succeeds, so
both versions below pass the overall target.

| Diagnostic input | Raw packet result | Re-encode |
| --- | --- | --- |
| Checked-in bytes | `Malformed` | Skipped |
| Append one `00` for the sparse root introduced in `cc8bdea33` | 130 zero scores | Tight allowance gives `Limit(Nodes)`, round-trip allowance produces 138 bytes |

I replayed the [smoke input algorithm](../../../tests/fuzz/src/bin/smoke.rs) with the actual decoder
and target types in an isolated probe. At seed 42 the raw `Packet` success arm ran **0 of 69** times.
The [other target's](../../../tests/fuzz/src/targets/wire_types.rs) `decode_request::<Shape>` success
arm ran **0 of 66** times. The separate generated-packet assertions still exercised valid frames. These
counts apply to those two branches in one smoke population. As a positive control for the current byte
layout, `ff 49 57 ff 49 57 ff 49 57 ff 49 00 00 00` reached the `Shape` arm.

Keep both packet forms and assert their exact outcomes. Build a valid request from a separately
generated method ID before mutating it. Today the ID is derived from bytes that overlap the frame
itself. Add expected branch or transition checks to named regressions so their intent survives protocol
changes.

### 3. A parallel campaign can return success with a new crash input

The [runner](../../../tests/fuzz/run.py) enables ignore-and-continue flags for forked workers. Its
pinned libfuzzer-sys 0.4.12 uses the last child's exit code in `FuzzerFork.cpp`. The Python runner
fails on a nonzero process exit and only prints saved files. A temporary stub that wrote `crash-stub`
and exited zero reproduced “0 failed, 1 with saved inputs” and a normal return. This tested
aggregation, with no SDK crash involved.

Keep the reusable corpus, give each attempt a fresh artifact directory and fail the aggregate on any
new crash, timeout, leak or out-of-memory artifact or nonzero exit. Test an early failure followed by
success, a stale input from a prior run and a clean run. Keep running the other targets so their
findings survive.

## Where to expand, in order

### 1. Prove and exercise consuming migration on shared storage

In [Hylix map construction](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/map_build.rs) the
drain releases an exhausted source leaf while later rows remain unread. The
[existing attempt](../../../verification/proofs/migration-reuse/kernel.rs) constructs a completed child
and asks one harness to cover release, a mapper that immediately reuses the slot, and preservation of
the rest of the image. Its observer lemma establishes only byte-query equivalence.

- Split the proof at the actual release and callback boundaries. Derive which slot became free, prove
  the mapper can reuse only free storage without disturbing the live target or unread suffix, then show
  that the builder consumes exactly the next row. Pass the same ownership partition through all three
  steps. Require a reachable reuse case and a negative control that fails at the designated assertion.
  Keep the existing safety checks and bounds.
- Extend [the production Arena transform target](../../../tests/fuzz/src/targets/hylix_transform.rs)
  with temporary Blob allocation, write, read and retirement inside the mapper. Record when a retired
  offset returns with a new generation while rows remain unread. Check live intervals for overlap as
  well as [identity uniqueness](../../../tests/fuzz/src/targets/hylix_collections_support.rs). A
  deterministic seed should witness reuse. Other inputs need only preserve the contract.
- The [installed migration test](../../../tests/pocketic/engine-composition-migration.mjs) verifies
  surviving bytes and identities. To detect a leak of the
  [discarded field](../../../tests/canisters/engine-composition-probe/src/records/memory/v2.rs), add
  an owner-private test probe for old generations. Verify they remain live on rejected upgrades and are
  retired after success and subsequent KEEP. Return counts or booleans to the host.
- Next extend [Store finalization](../../../verification/docs/workstreams/store-completion-batch14.md)
  from a supplied storage capability and one row type to actual provider entry and two independently
  owned record types. Check publication, pending retirements, flush order and guard release. Exercise
  ordinary callback errors separately from traps. IC rollback needs installed evidence.

### 2. Generate durable orchestration histories

The [native fuzz registry](../../../tests/fuzz/src/lib.rs) has no Reactor, Rechain or Takt target. The
[Takt generator tests](../../../cdk-rsx/crates/cdk-rsx-takt-generator/tests/fuzz.rs) replay four
arithmetic programs with controlled participants. Crate tests and installed probes already cover
specific schedules. Generate variations of those schedules and retain the failing ones.

**Start with [Rechain Reader](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reader/mod.rs).** Use the
[saved-route gap regression](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reader/tests.rs) from
`aa0db8f6b` and the
[direct stable implementation tests](../../../cdk-rsx/crates/cdk-rsx-rechain/src/tests/direct.rs) from
the work beginning at `c6d4b82e5`. Generate mixed archive and local pages, a one-request limit,
reordered callbacks, superseded polls, zero and partial acknowledgements and reopen. An independent
ordered log should predict the exact cursor and last acknowledged hash. Unacknowledged rows may recur.
No acknowledged row may be skipped or applied twice. Check eventual progress only with a finite
responsive source, fair scheduling and advancing acknowledgements. Compare retained and direct-stable
owners on the same history. A bounded proof can start with one local gap and one saved redirect.
Reintroducing the old route choice in a control should stall that case.

**Then test [Takt](../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs) and
[Reactor](../../../cdk-rsx/crates/cdk-rsx-reactor/src/transport.rs) together.** For queued-reply KEEP
(`f45bca697`), use two calls across namespaces. Permute timeouts, callback exits, duplicate or missing
replies, and pause/restore. Check exact retry bytes and operation keys, physical slots independently of
logical completion, and one-to-one matching of eligible tasks, watches, completions and inbox frames.
Reject unknown effects or active callbacks at this boundary. Retain the
[Chat rollback and deadline checks](../../../tests/pocketic/rrt-chat/run.mjs) for installed behavior.

### 3. Cover evolved messages and recent runtime paths

- **Wire.** For `1898a0490`, `89651a8a5` and `315ea2065`, generate fixed and evolving V1/V2 shapes
  with nonempty extensions, required and optional fields, bytes versus lists and recursive DTOs.
  Cross-check Rust with generated clients in both directions. Use compact recipes to expand selected
  messages around 127/128 bytes, the old 400 KiB cap and one byte either side of 2 MiB in a slower job.
  Normal fuzz inputs are capped at 4 KiB. Pair
  [budget tests](../../../cdk-rsx/crates/cdk-rsx-wire/tests/reply_budget.rs) with an installed scenario
  where an old client refuses a reply after an update commits. Check the effect occurred exactly once.
- **Executor.** The [registry proof](../../../verification/tools/executor_registry.py) assumes empty
  queues. The [fuzz task](../../../tests/fuzz/src/targets/executor.rs) can spawn inside a poll but
  lacks self-wake and cancellation during that poll. Add one-shot self-wake, duplicate wake,
  cancellation and stale wake after reuse. Assert poll order, correct method binding and exactly one
  drop per future. Keep panic and destructor cases in the
  [unwind-capable native tests](../../../cdk-rsx/crates/cdk-rsx-executor/src/machinery.rs).
- **Platform scratch.** Prove that
  [range loans](../../../cdk-rsx/crates/cdk-rsx-platform/src/scratch.rs) never expose uninitialized
  holes, preserve the exterior and restore lent bytes. Generate disjoint islands followed by bridging
  writes, empty ranges and reentry. Include lengths 127/128/129, misalignment and page crossings.
  Exercise SIMD clearing separately on wasm32 and wasm64.

### 4. Strengthen existing collection checks

| Gap | Smallest useful change |
| --- | --- |
| [Nyxus graph](../../../tests/fuzz/src/targets/graph_nyxus.rs) has at most 256 endpoints × 3 labels per row. That input cannot trigger a [1,000-edge leaf split](../../../cdk-rsx/crates/cdk-rsx-graph-nyxus/src/adjacency.rs). The [seed](../../../tests/fuzz/seeds/graph_nyxus/batch_and_pages.hex) declares 120 batch bytes with 42 remaining, consuming later commands and zero-filling operands. | Supply all 40 triples so the bulk path still runs, then verify the explicit page, lookup and grow operations. Adapt the [existing high-degree test](../../../cdk-rsx/crates/cdk-rsx-graph-nyxus/tests/degree_adaptive.rs) into compact fanout and erase commands around 256, 512 and 1,000. Exercise interior and tail growth, merges and both directions. |
| [Minima graph](../../../tests/fuzz/src/targets/minima_graph.rs) can reach 1,024 vertices. Its final sweep checks only the first 64. | Sweep all touched rows including high reverse rows and those now empty, especially after compaction and rebuild. |
| [Sketch union](../../../tests/fuzz/src/targets/minima_sketches.rs) compares estimates. A register permutation can leave [HLL's histogram](../../../cdk-rsx/crates/cdk-rsx-collections-minima/src/hll.rs) unchanged. | Use the [crate-local register helper](../../../cdk-rsx/crates/cdk-rsx-collections-minima/src/hll_tests.rs) for generated histories. Check exact state separately from probabilistic accuracy bands. |

## Keeping the evidence current

Keep the fast [default checks](../../../tools/tests.toml). Add named regression outcomes and native
witness execution on affected changes. On a provisioned verification worker, run affected proofs with
their negatives, and rotate longer sanitizer campaigns with recorded seeds. Report the source revision,
target, tool identity, bounds, reached cases and outcome for each claim. Treat a timeout as unqualified
even when a research command completes normally. The
[migration runner](../../../verification/tools/migration_reuse.py) already records this distinction in
its seals.

Also check transitive build inputs. The native
[platform profile](../../../cdk-rsx/crates/cdk-rsx-platform/src/profile.rs) embeds its package manifest
through `include_bytes!`. I checked that
[wasm_authority.inputs()](../../../verification/tools/wasm_authority.py) and
[target_configs.all_inputs()](../../../verification/tools/target_configs.py) both list the profile but
omit that manifest. The clean commit still binds the file. Include the manifest explicitly and
test that changing it invalidates a run's input inventory.

Reproduce the registered checks with the [root harness](../../../docs/testing.md) selecting
`--suite verification --suite proof-audit --suite proof --suite fuzz` and the six native packages
above. Use `python3 -B verification/tools/migration_reuse.py all` with the isolated verifier
installation and recheck each output using its `audit` action. The
[fuzz guide](../../../tests/fuzz/README.md) describes the private coverage tool and replay. Preserve
reviewed source identities when updating the [foundation map](../../../verification/docs/foundation.md).

## Follow-up validation

The local validation snapshot `c695a21c2393f5ea1900573ce159b314a9ccd1a8` was built in a private
clone from the changes to `0de28bca0d792201041980aeff1a97c186fed200`. Its Git tree was
`710113110dfd57646a5e0ce9df3d17acf65a11b0`. The component trees were
`2a88f6ef16fcb6d87628aed41675433fe942a8d6` for the SDK,
`9c2a9fe0e9e01f39ed10af16b37fa4e14203898d` for verification and
`58635432f8731d81ba9a0fb2ddf985f3ba0a4073` for the fuzz workspace.
The only SDK edits were tests. These identities describe the local source before this note,
with no published commit or release qualification.

### What changed

- The startup witness incorporates the current transient policy and rejects a predecessor that
  omits it. The PocketIC validator checks stable producer IDs in order. The root harness now
  generates and executes the native witness.
- Named fuzz seeds assert their intended outcomes, including the accepted and truncated Wire
  packets, graph batches, and a production Arena allocation that reuses a retired offset with a
  new generation while source rows remain unread. Each parallel campaign has its own output
  directory. A saved crash, leak, timeout or out-of-memory input fails the campaign even if the
  last worker exits successfully.
- Three [native targets](../../../tests/fuzz/README.md) generate Reader polls, Takt and Reactor
  calls, and scratch loans. A separate [Rechain test](../../../cdk-rsx/crates/cdk-rsx-rechain/src/tests/direct.rs)
  compares direct-stable and retained pages across four 96-step histories. Other targets exercise
  evolved Wire messages, executor wake and cancellation during polling, graph splits and merges,
  high reverse rows and exact sketch merge state.
- The platform proof inputs now include the manifest embedded by the profile. Running the
  platform solver exposed an unreachable growth assertion in the old control. The control now
  grows memory once before requesting the same extent again.

### Checks on the revised source

The [root harness](../../../docs/testing.md) ran the verification, proof-audit, proof and fuzz
suites, its own runner tests, the startup witness, the seven native SDK packages listed below,
the Node Wire codec and the installed Wire evolution rehearsal. All 233 selected tasks passed.
Kani 0.68.0 used its isolated installation. The SDK compiler was `nightly-2026-10-15`.

- All 1,483 verification tests in 138 groups passed. The 75 source audits passed.
  The root runner passed 34 tests and the fuzz runner passed four.
- The six opt-in proof tasks verified 24 positive harnesses. Eleven negative controls failed
  only as specified. All 104 cover checks across those runs were satisfied. The four Hylix
  and two Store records passed independent revalidation against their original paths and seals.
  The Hylix mapper ran close to the harness timeout. A timeout fails that task.
- The 813 native tests across Platform, Executor, Wire, Reactor, Rechain, Takt and Minima passed.
  The Wire client passed 16 Node tests. The Rust and JavaScript tests exercise nine exact frame
  sizes around 128 bytes, 400 KiB and 2 MiB.
- In the [local Wire rehearsal](../../../tests/pocketic/wire-evolution.mjs) the old client refused
  a 235-byte update reply under its frozen 128-byte cap. The successor decoded the same bytes,
  and the old client's next read observed one increment from 100 to 101.
- All 34 fuzz targets passed 138 authored inputs, one empty input each and 2,176 generated cases
  at seed 42. The local two-worker AddressSanitizer runs used 12-second budgets at seed 4701 on
  `hylix_transform`, `rechain_reader`, `takt_calls`, `scratch`, `wire`, `wire_types`, `executor`,
  `graph_nyxus`, `minima_graph` and `minima_sketches`. The first four also ran with 45-second
  budgets at seed 4702. No campaign reported a failure or saved a failing input. These runs
  exercise a small sample. The [weekly workflow](../../../.github/workflows/fuzz.yml) was
  checked locally with actionlint.

Separate local fixture runs during development checked the startup wrapper in 14 cases with four
negative controls, then seven successful operations and eleven refusals on PocketIC. The
[installed Hylix scenario](../../../tests/pocketic/engine-composition-migration.mjs) found all
256 obsolete generations live after each rejected conversion and all stale after conversion,
rejected downgrade, V2 KEEP and fresh writes. Its V2-only identity vector holds no ownership.
The [consumer](../../../tests/tools/pq-consumer/src/lib.rs) exercised scratch clearing with local
SDK sources on Wasm32 and Wasm64, each with and without SIMD128. These were local development
checks. Release archives, external deployments, Creusot and Verus were outside this follow-up.

### Limits of the new proofs

Outside the 233 tasks, the wider Hylix builder and exterior allocation check and its semantic
negative both reached the standard 90-second cap on the same snapshot. Neither qualifies.
The observer proof, source mutation rejection and six native cases succeeded. Auditing these
five records confirmed each disposition, including the two timeouts.

| Area | Checked boundary | Remaining question |
| --- | --- | --- |
| [Hylix](../../../verification/docs/workstreams/migration-release.md) | One real drain step from a constructed five-row image, then reuse by a fixture mapper while a sibling is unread | Can the preceding build and the exterior allocation be verified together within the same bound? |
| [Store](../../../verification/docs/workstreams/store-mixed-finalization.md) | Two boxed record types flush through supplied storage on success and ordinary error | Provider entry, erased dispatch, pending retirement and IC trap rollback remain separate. The unrestricted dispatch trial reached the time limit. |
| [Rechain Reader](../../../verification/docs/workstreams/rechain-reader.md) | One saved redirect and an acknowledged prefix of up to two decoded actions | Multiple redirects, actual queue scheduling and eventual progress remain outside the proof. |
| [Takt and Reactor](../../../verification/docs/workstreams/takt-keep.md) | Queued-reply admission for two namespaces in constructed paused snapshots | The model does not derive snapshots from an entire delivery and restore history. |
| [Platform scratch](../../../verification/docs/workstreams/platform-scratch.md) | Four-byte loans with symbolic offsets on an eight-byte page, a concrete bridge and a negative on the original 64 KiB page | Full-size symbolic placement reached the time limit. |
