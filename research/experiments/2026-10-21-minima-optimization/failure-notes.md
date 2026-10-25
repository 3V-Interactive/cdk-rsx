# Optimization setup and rejected attempts

These records are separate from successful matched trials and from the earlier
paper qualification. [preserved-inputs.json](preserved-inputs.json) records the
explicit small snapshots and hashes. No final evidence archive is sealed.

| Attempt | Outcome and correction | Saved evidence |
| --- | --- | --- |
| baseline-v1 | Host could not create its trial directory because the parent did not exist; no measured run | [log](failures/trial-baseline-v1.log) |
| baseline-v2 | Strict current-path validation found a changed collection README in the reused qualified control; stopped before guest workloads | [log](failures/trial-baseline-v2.log) |
| Archived control loader | Corrected the validation boundary: hash-check the control's frozen source archive, match every archived manifest record, and check every nonarchived input/output from its exact path. This is not an unchecked stale-source fallback | [review](notes/ic-review.md) |
| baseline-v3 / authority-v1 | Setup tried Rateless progress before initializing its session and trapped at `initialized Rateless session`; no case rows were collected. Host now resets before setup decoding and each progress row | [baseline failure](failures/baseline-v3-failure.json), [authority failure](failures/authority-v1-failure.json), [saved prior driver](failures/trial-before-rateless-reset.mjs.txt) |
| Range final-added native test | Test arithmetic `lower+16-1` overflowed at `u64::MAX`; changed to `lower+(16-1)`. Product code was not implicated; corrected final suite passed | [native log](failures/range-native-test-overflow.log) |
| Initial workspace loan check | Fresh closures returned unit while three call sites used `?`; corrected closure return to `Result<(), Error>` and propagated at arm boundary; final native fixture check passed | [owner notes](notes/workspace.md) |
| combined-v1 build | Native ABI admission rejected the authority-D inline `Option<Block>`: `native enum requires an explicit tagged representation` (`E0080`). This failed build qualified no artifact or run. Fix E (`1b88b756`) uses an explicit tagged carrier; later combined-v2 passes its matched trial, while full selected-artifact lifecycle remains open | [build log](failures/build-combined-v1.log), [fix notes](notes/authority.md) |
| Authority E first native owner test | New test called `CATALOG.digest()` without its required policy slice and failed compilation (`E0061`). Corrected the test argument before the passing owner/catalog gate; no checker relaxation or product workaround | [native failure](failures/authority-tag-first-native-check.log) |
| Per-call heap scratch | Complete matched run passes behavior but regresses all 32 case rows; root rejected it | [comparison](../../benchmarks/minima/optimization-2026-10-21.md) |
| Isolated stack loan | Complete matched run passes behavior but regresses all 32 case rows without a page-fee saving; root rejected it | [comparison](../../benchmarks/minima/optimization-2026-10-21.md) |
| Cached Global first native check | `Box::new_zeroed_in` required the compiler's `allocator_ext` gate. The corrected prototype uses supported safe `Box::new_in`, enables no feature, and passes four native fixture tests. Populated IC trials later pass; startup/KEEP remains separate | [native failure](failures/cached-global-first-check.txt), [owner notes](notes/workspace.md) |
| Heavy16 Nyxus first launch | Host failed with `ECONNRESET` at `/instances`, before canister work. Root diagnosed the deep default state path; successful short-path rerun keeps identical manifest/Wasm/server/runner pins | [process log](failures/heavy-nyxus-first-process.log), [receipt](failures/heavy-nyxus-first-process-receipt.json), [launch](failures/heavy-nyxus-first-launch.json) |
| Heavy16 Hylix first launch | Same pre-canister launcher failure and root-directed short-path rerun; it is not a canister performance or behavior failure | [process log](failures/heavy-hylix-first-process.log), [receipt](failures/heavy-hylix-first-process-receipt.json), [launch](failures/heavy-hylix-first-launch.json) |
| Inline noop first capture setup | A no-longer-present suffixed PocketIC binary path failed with `ENOENT` before server startup. Corrected bounded capture reproduced the trial noop and stopped its owned server cleanly | [failure](failures/inline-noop-first-failure.json) |
| Hylix placement first native check | New test double omitted mandatory frame hooks. Corrected the double before the passing 37 unit/integration + 12 doctest gate; no product workaround | [native failure](failures/store-hylix-nyxus-first-native.log), [receipt](notes/store-hylix-nyxus-candidate.json) |
| First matrix evidence assembly | Relative artifact path in one frozen driver receipt was not resolved against the repository before inventory; stopped before tar creation. Corrected the assembly path handling; original evidence was unchanged | [assembly note](failures/matrix-packaging-first-attempt.txt) |
| Rejected shared full-paper IO upgrade | Normal used debug2/remap flags while IO/reject used nondebug, producing different admitted compiler classes despite 430 common project source matches. Root catalog correctly rejected the upgrade. No safety waiver; replacement trio must use identical debug/root/target settings. Saved primary/profile rows are partial evidence, not full qualification | [exact compiler-class diagnosis](notes/final-papers-catalog-mismatch.json) |

One IC origins script completed the JSON map but failed in its console-only
formatter on a missing source filename. The corrected formatter preserves
unknown origins; the original JSON attribution was unaffected. The review notes
retain that failure and the exact source/mapping limitations.

The saved sketch batch/derivative-score patch is an untested, unapplied prototype,
not an IC trial or selected candidate. It was deferred when the root froze the
tested sketch source pending measurements. No performance claim is assigned to
it.

Heavy16 reruns explicitly set `RRT_PIC_STATE_DIR` to a short path. The exact value
is not recorded by the saved launch JSON, so this draft records the root's
diagnosis and configuration change without inventing an environment receipt.
First-launch process wall times are host failure durations, not IC latency.
