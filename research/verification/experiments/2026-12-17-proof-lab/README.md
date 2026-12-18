# When a workflow succeeds without finishing the business action

This report describes the original revisions. See the [runtime repair and
recovery tests](../2026-12-17-local-recovery/README.md) for the later engine,
proof bounds and installed upgrade results.

Five builders tried the packaged SDK on local prototypes. We also replayed
the [nine-canister treasury](../2026-12-17-takt-network/README.md).
The most useful failures came from checking the owner's records alongside
Takt's status. In a native engine test, the workflow could succeed without
running its second action. In a credit model, a failed workflow could retain
a debit. Both observations matter when writing a recovery procedure.

## A reproducible Takt hazard

The [native regression](../../../../cdk-rsx/crates/cdk-rsx-takt/tests/engine.rs)
uses two Local actions. The first returns a value measured at nine bytes.
The second returns 3. With a limit of ten the engine ran both actions and
reported `Succeeded(3)`. With a limit of four the engine blocked on storage.
An explicit resolution with a fitting success of 2 ran no further action.
The engine reported `Succeeded(2)`. A standalone consumer of the packaged
engine reproduced the same pair of results.

The [engine](../../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs) creates
the task with an empty continuation. On a first oversized Local result the
size check blocks before saving `next`. After resolution, consumption treats
that missing continuation as the end of the lane. A fitting earlier error
can leave a continuation in place across a retry. The revision distinguishes
the two cases in [WorkflowComposed](../../../../verification/docs/workstreams/workflow-composed.md).
The runtime still has this behavior.

**Application rule.** Bound both successful and refused results. Do not
resolve an oversized Local result as a success unless the continuation and
the committed effects have been accounted for. A terminal status alone
cannot authorize a payout. Require an authenticated business receipt, the
correct order key and evidence of the final action. An explicit error
cannot reverse a write committed in an earlier message.

A runtime repair should preserve the declared continuation before blocking.
Exercise root and branch tasks, fitting errors followed by oversized retries,
and previously retained blocked tasks before deciding how to reopen them.
The native regression records the current defect. The applications below
do not offer an operator endpoint to trigger it on the installed canisters.

## What the prototypes checked

Each builder used private Cargo targets and a locally installed CLI, wrote
application rules outside the SDK and tested fresh PocketIC installs.
The two rounds used the same business code. The revised models distinguish
ordinary completion, an explicit resolution and actual business evidence.
All amounts are local test values. No external deployment or transfer took place.

| Exercise | Result with the revised model | What challenged the claim |
| --- | --- | --- |
| Ten-canister auction | 9,102 distinct application states with window one. The installed four-way fanout, reversed replies and two competing orders passed. Three checkpoints on one order matched steps 27, 31 and 33. | The original terminal rule failed when resolution skipped the award and posting. The revised claim requires a confirmed vault record. Removing scheduler fairness allowed stuttering after posting. |
| Two credit draws | Two executions shared 10,000 units. The revised owner rule passed over 550 distinct states without a window. All 216 native histories and seven fresh installs passed. | A 6,000 draw survived a storage failure followed by an explicit refusal. The original owner rule missed this with window one. A stale selection and a trap that leaked a write each failed a control. |
| Child approval and event | One parent explored 194 application states and two parents explored 39,940 without a window. Nine installed orders included two denials, seven rejected signals and rollback of a trapped acceptance. | A notice alone could not justify closure. Targeted witnesses exposed skipped registration and skipped completion. Fair scheduling of a parent alone cannot guarantee publication by the child. |
| Ashroot collateral | 266 design states. Native Rust matched 1,400 transitions, including 1,186 refusals. The installed path matched 39 transitions and all seven refusal reasons. | A faulty implementation returned the correct refusal while changing a lien. Comparing primary records and actual indexes caught the write. |
| Expiring invoices | 232 TLC states, 2,592 native transitions and a 13-step installed comparison. Three installs covered replay and competing payments. Nine induction obligations passed on each target. | Removing the committed clock floor let an old invoice charge twice after eviction. An extra cent also violated conservation. A different invoice ID remains a different transaction. |
| Treasury | Five checkpoints matched a single actor with either the earlier or the newer poll winning. The model tracks logical calls and outstanding physical futures separately. | Requiring a poll as the only possible authority missed operator resolution. Changing the winner during drain made the trace impossible. The prototype exposes no such resolution endpoint. |

The credit example is especially sensitive to pruning. Window one counts
exceptions as part of the state and permits only one per execution. It
explored 752 states and omitted the two-exception path above. The smaller
unpruned graph merges states that differ only by this counter. The
oversized payload is a symbolic choice in this fixed-size application.
The real installation exposed a different assumption. A successful send
returned a running execution while Rechain maintenance could take priority.
Registering the driver and polling the same ID let it finish once. No scheduler
counters were collected to isolate the cause.

The original auction's wider control search timed out on the first attempt.
With a 300-second timeout, window two generated 7,300,551 states, found
1,786,647 distinct states and drained the queue. That run covers the original
control graph only. The installed four-way race and narrow application
search make separate claims.

The revised treasury ran without a window. Its control graph contained
154 distinct states and its application graph contained 211. All 16
bounded checks passed for either winning callback. The installed trace
matched model steps 3, 5, 7, 11 and 12 in both cases. Rerunning the first
scenario with `--check` matched again. The altered winner was refuted
after 335 distinct trace states. This tests the mapping of accepted
results and outstanding calls. It cannot establish the vote counts or
authority behind arbitrary future replies.

## Reusable checks and their limits

Run the following tasks after sourcing the repository environment. Use the
pinned TLC jar, Z3 4.15.4, a populated Cargo seed and a fresh output directory.

```sh
export RUSTUP_AUTO_INSTALL=0
source tools/env.sh
python3 tools/test.py run --task downstream:owner-kit \
  --task downstream:workflow-ops --task downstream:sdk-contracts \
  --task native:cdk-rsx-cli --task native:cdk-rsx-takt \
  --jobs 3 --build-jobs 6
```

* [Ordered pages](../../../../verification/docs/workstreams/owner-ordered.md)
  checked 81 maps and 100 Map/Set queries per engine on Nyxus and Hylix.
  [Sequences](../../../../verification/docs/workstreams/owner-sequences.md)
  checked 390 native transitions and a mathematical suffix invariant.
  [Ashroot](../../../../verification/docs/workstreams/owner-indexes.md)
  matched 1,480 native transitions. Cascading deletions in the SDK example
  have model coverage only.
* [Thunk and recovery rules](../../../../verification/docs/workstreams/owner-turns.md)
  distinguished a second dispatch refusing from a trap rolling back the
  whole message. The settlement fixture exercised selectors, old authority,
  overlapping inquiries, cleanup and restoration of a recovery watch.
  Its 21 checks included ten faults and a missing fairness premise.
* [Induction](../../../../verification/docs/workstreams/induction.md)
  proved safety for arbitrary finite histories of the supplied mathematical
  escrow, index and invoice relations. The invoice proof assumes an immutable
  ID with an exclusive deadline. The Rust projection, arithmetic bounds,
  clock mapping and installed code need their own evidence.
* The generated graph covers all eleven state kinds, with one registered
  workflow per composition, visits bounded by its number of states and two
  attempts per visit. The application supplies child business logic, owner
  transitions, message grouping and peer behavior. TLC explored liveness
  under named fairness assumptions. A matched installed path does not
  establish full Wasm correspondence or unbounded progress.

## Source and package identities

The starting commit was `c00139acfa48517818a98386633b36c38ceadb41`,
SDK tree `f24794109be6891c634de18788280b86bc5aa008`. Each stage used
[the package rehearsal helpers](../../../../tests/tools/rehearse-packaged-sdk.py)
with an archive of the named commit, 67 local package archives and a
locked offline CLI install. The SDK archive and CLI columns are SHA-256.

| Stage | Unified commit | SDK Git tree | SDK archive | Installed CLI |
| --- | --- | --- | --- | --- |
| Original | `b66c33a7c2a0d65dff432c5ff072e37ea9b5b63c` | `17743c07af3cb435aa1686fa363df68bc94ad3c5` | `abd1f832b1b5a494bb97f07bc23bf5078eea518c5fdd77054f64f296208a77fa` | `979f4c7b25ac2065684635c130856e38f514e95187fc82f3e0012eef04ba4f29` |
| Revised apps | `c67aa011fe6f09e747dd8aa3c884f62b265085f4` | `795db920771f2c5c75ec4d3d1841e1ae4bc3dc1a` | `8ca70503858901392ea633f6c850529a6ca73a676e11ce888c0f95643c8b4e20` | `ff831810af9dd8fbb2ab3fd48fc61081941f036987d239c4e18555721c50ddb1` |
| Reviewed fixture | `9b6204aed5bc314bd3d1e353919a865a9e166d6f` | `795db920771f2c5c75ec4d3d1841e1ae4bc3dc1a` | `8d9ccb5029fb650f23c2c1e8f2162cddbb5077fd57b94e200c740c68591ffc09` | `31a4e321addf6bc1ecfec525ecc3ad69a3883b4058eaa1dc0fa90f271317502f` |

The original run passed 12 selected tasks. The revised run correctly
rejected a stale SDK fixture fingerprint. Recomputing with the previous
Takt test file restored the original identity. That was the only changed
input to the contract closure. The reviewed fixture identity is
`c95bef549fe8ccae22f3da0b5da67bbc895ed0d5781b291355613140e56612d2`.
All 16 selected tasks then passed, including the five tasks above, six
proof audits and five verification tooling suites. The final installed CLI
checked 25 induction obligations on each target, the directory example
and the settlement example. A fresh child build matched all 28 locked
SDK package hashes and produced Wasm SHA-256
`6742bfc519bc6e726d22f93be7a25308b09928b051b442a38eeb2209df8da85c`.
It reproduced the 194 and 39,940 application states, matched the installed
path and rejected premature closure and progress without fairness.
An enclosing checkout commit recorded during an app build can differ
from its frozen package revision. The table identifies the package sources.

The disposable app sources and builder notes live in the original local
checkout under `playground/proof-lab/` and `playground/proof-lab/recheck/`.
Reproduction uses new stages and fresh canisters. No performance, upgrade
compatibility or release qualification follows from these experiments.
