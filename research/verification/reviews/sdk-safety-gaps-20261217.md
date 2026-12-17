# RSX safety verification after the transfer proofs, 17 December 2026

**Start with replay identity, callback effects and the state that survives each
IC message.** A transfer can balance in a model while the same request runs
twice, an old callback changes state, or an assumed rollback never happens.
The most useful proof would follow one operation from its saved input to the
exact committed actions, private owners and peer receipt.

Nine reviewers examined the SDK in two waves. I reran selected checks and
tested the findings below. The review found mismatches in verification and
guidance. It established no new SDK runtime defect.

Since the [earlier review](sdk-storage-to-business-20261217.md), the
verification suite has gained a [logged transfer harness](../../../verification/docs/workstreams/logged-transfer.md),
[induction over a fixed Hylix map](../../../verification/docs/workstreams/hylix-induction.md)
and [installed transfer checks](../../../verification/docs/workstreams/installed-transfer.md).
These answer different questions. A projected log, a stable representation
and an installed unlogged update still need a common observation of what
committed.

## Findings reproduced in disposable copies

### Expiry and replay identity

I reused the native [Rechain fixture](../../../cdk-rsx/crates/cdk-rsx-rechain/src/tests.rs)
in a clean SDK archive with one extra test. Each run used a fresh chain,
`replay(10)`, the same caller and business identity, no memo and
`expire_at = 20`. Dispatch went through `ReplayBusiness` with the real
idempotency wrapper in three separate actor scopes. Within each run, only
the receiver's clock changed between submissions.

| Metadata | Time 10 | Time 11 | Time 20 | Counter commits / listener calls / retained receipts |
| --- | --- | --- | --- | --- |
| Expiry alone | Block 0 | Block 1 | Transaction expired | 2 / 2 / 0 |
| Also `created_at_time = 10` | Block 0 | Duplicate of 0 | Duplicate of 0 | 1 / 1 / 1 |

[Admission](../../../cdk-rsx/crates/cdk-rsx-rechain/src/idempotency/mod.rs)
constructs the fingerprint only in the dated branch. A still-retained
duplicate wins before the separate expiry check. The fixture counter records
commit calls, with no claim about installed durability. This is the intended
distinction between a deadline and duplicate suppression. A proof for
expiry-only traffic must allow both early effects unless another fence applies.

**Next check.** Bind the original caller, operation, payload and deadline
across retries. Prove that the business change, action and receipt commit
together. Exercise capacity refusal, bounded pruning, exact expiry, reopen
and KEEP. Removing a live receipt must break the dated case. Keep the
expiry-only case as a witness to the weaker contract.

### A missing class of transfers can pass induction

I used [the application induction runner](../../../verification/tools/induct.py)
with the ledger configuration from [owner history](../../../verification/tools/owner_history.py).
In a copy of [HistoryLedger](../../../verification/proofs/owner-collections/HistoryLedger.smt2)
I added only `(distinct (units a) 17)` to `Next`. Both copies used the
same map and ledger definitions, four guarantees, four covers and two paths.

| Check | Original | Excludes all 17-unit sends |
| --- | --- | --- |
| Existing obligations | 15 of 15 passed | 15 of 15 passed |
| Also require a transfer of 17 from 20 | 16 of 16 passed | 15 of 16 passed. Only the new cover failed. |

The added initial cover fixes `watch = 0`, book `single(20)`, send from
0 to 1, verdict `Sent` and final balances 3 and 17. The source-pinned
SDK runner would reject the edited file. This experiment used the app
interface and both results remained non-importable. Induction correctly
proves preservation for the supplied relation. The case coverage check
starts inside `Next`, so it cannot discover a legal action missing from it.

I also queried whether any invariant state and three `u64` action fields
could exclude an independently calculated successor. The successor used
`ocTransfer`, the original opening balance and the observer counters
updated from `rule`. Z3 ruled this out on the original. The unrestricted
mutant query timed out at 20 seconds. Fixing the initial book, observer
and endpoints as above while leaving the amount symbolic produced
`Send 0 1 17` as the missing action.

**Next check.** Let apps supply an independent input domain and expected
step. For deterministic transitions, require
`Invariant(s) /\ Enabled(s,a) => Next(s,a,Expected(s,a))`, including
ordinary refusals. For nondeterministic transitions, check existence
separately from outcome restrictions. Report timeouts as unresolved.
Keep witnesses for important paths even when the general check succeeds.

### A payment witness can appear on a refund claim

The [CLI report builder](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/claims.rs)
evaluates each claim result separately and shares a single witness list.
I compiled that function with the original field readers, two synthetic
bounded results, no dependencies and one successful `NeverPaid` witness.
Both `Payment` and `Refund` reported `witnessReached = true` with the
payment witness. Removing that witness result made both unresolved. This
isolates report aggregation. It used synthetic inputs and made no TLC
claim about an actual refund.

The [developer guide](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md)
already asks the author to check reachability. **Next check.** Support
an optional list of trigger witnesses per claim.
Show the status of the invariant, its trigger and its implementation
evidence separately. A reachable payment and unreachable refund should
leave the refund trigger unconfirmed. Keep explicit shared witnesses
available for applications that justify them.

### Two small TLC checks exposed different boundary cases

* **Overlapping ICRC refusals.** With `Fault = "None"` the supplied
  [LedgerDesk](../../../verification/proofs/icrc-ledger/LedgerDesk.tla)
  passed with 255 distinct states. Adding
  `Action("alice", [Default EXCEPT !.fee = 0, !.created = 0])` to `Edges`
  violated `Clock` in one submission at time 2.
  [Apply](../../../verification/proofs/icrc-ledger/ICRCLedger.tla) checks
  the fee first and returns `BadFee`. The observer insists on `TooOld`.
  With only `Clock` omitted for diagnosis, the other eight invariants
  passed over 256 states, including unchanged state on refusal. Define
  precedence for this profile or admit the justified alternatives. Cross
  fee, time and authorization errors. This result concerns the optional
  model and says nothing about a particular deployed ledger.
* **Receipt capacity.** I extended [TransactionExpiry](../../../verification/proofs/transaction-expiry/TransactionExpiry.tla)
  with a read-only comparison to [OwnerSequences.Admit](../../../verification/proofs/app-kit/OwnerSequences.tla).
  Tick to 1, admit C, admit B, tick to 2. C remains live until 3 and B
  has expired. Offer a hypothetical fresh D expiring at 3 with capacity
  two. The FIFO head blocks insertion. The other policy filters expired
  entries and accepts `<<C,D>>`. TLC refuted equal admission and verified
  this distinction together with `AtMostOnce` over 190 distinct states.
  D was a probe outside the original action set. Both policies can protect
  live receipts. Provide the FIFO predicate alongside the filtering policy
  so apps can match [the actual eviction check](../../../tests/canisters/rrt-chat/src/chat/mod.rs)
  without scanning the history.

## Highest-priority checks from source review

These are proposed tests. The priority reflects how easily an application
could rely on an assumption that the current evidence leaves open.

### 1. Follow two logged actions through installed Wasm

[Rechain](../../../cdk-rsx/crates/cdk-rsx-rechain/src/lib.rs) prepares
the owner plans, records the action, applies plans and invokes the
listener. The logged proof uses one action and a projected history.
[Two-dispatch admission](../../../verification/docs/workstreams/rechain-admission.md)
uses substitute owners. The installed transfer uses real owners without a
log. Its [Wasm analysis](../../../verification/tools/transfer_wasm.py)
establishes decision arithmetic under a disjoint-memory assumption.
Finding a common caller leaves pointer setup, branch order and installation
of both plans open.

* Extend the same installed fixture with a thunk that reads fresh selectors
  after the first dispatch. Run two copies with equal declared views and
  different unrelated state. Compare exact action bytes, return values,
  listener order, owners, certified tip and independent replay. The
  [selector example](../../../verification/proofs/owner-turns/Settlement.tla)
  compares only the permit decision under a theme change. A hidden dependency
  changing only a payload must fail too.
* In one message expect two recorded actions on success, one on ordinary
  refusal of the second dispatch and zero on a listener trap. Check the
  actual prestate after rollback. Change only the caller to skip the second
  install outside the current input vectors. Both Wasm decision bodies
  should remain unchanged and a caller proof should catch the missing credit.
* The [generated Wire handler](../../../cdk-rsx/crates/cdk-rsx-macros/src/export.rs)
  encodes the result after the application returns. Try exact-limit and
  one-byte-over replies after a write, then after a committed peer call.
  Independently check the earlier local turn, peer effect and resumed
  writes. Compare with [client-side rejection](../../../tests/pocketic/wire-evolution.mjs)
  of an already committed response. Overlap callers and revoke then regrant
  authority during suspension. Verify the app's chosen epoch policy.

### 2. Separate mapping, winning a reply and releasing a physical slot

[Takt receive](../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs) checks
the key and definition, calls the reply mapper and then revalidates the
outcome. I reran the [native reentrancy test](../../../cdk-rsx/crates/cdk-rsx-takt/tests/engine.rs).
The mapper resolves 77 and returns 42. The outer `receive` returns false
and 77 wins. A false result alone cannot justify an unchanged-state claim.

* Extend the [composed model](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/composed.tla)
  with separate mapping, capture and consumption steps. Drive two physical
  attempts through `receive`, including stale replies, an owner marker,
  reentrancy and a trap. Check that only one result wins. A pure mapper
  should preserve the owner and an effectful control should disprove that
  stronger assumption. [Current fuzzing](../../../tests/fuzz/src/targets/takt_calls.rs)
  can call `reply` directly, bypassing mapping.
* [CallTurns](../../../verification/proofs/ic-protocol/CallTurns.tla)
  already allows a response consumed without running Wasm. Join this with
  logical timeout, a committed peer effect, reconciliation and a second
  execution competing for the only permit. Verify outstanding physical
  occupancy, [admission and KEEP](../../../cdk-rsx/crates/cdk-rsx-takt/src/runtime.rs)
  independently. Demand a counterexample to
  unconditional drain when no callback or cleanup can run. This scenario
  comes from the model. I did not reproduce it on an installed replica.

### 3. Prove what evidence permits settlement

The [workflow lifecycle](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/lifecycle.tla)
allows either reconciliation result. The CLI discloses operator trust.
The [Chat pilot](../../../tests/canisters/rrt-chat/src/workflows/send/pilot.rs)
checks request fields and trusts controller attestation. Bind the existing
[Recovery.Resolve](../../../verification/proofs/app-kit/Recovery.tla)
or an app-owned predicate to the compiled transition. Require evidence
from the right peer for this exact request. An empty lookup cannot prove
that a still-pending transfer will never execute. Keep the hold until a
matching success or authoritative final refusal rules out uncertainty.

[Checkout](../../../verification/proofs/peer-payment/Checkout.tla)
tracks one withdrawal and retains the reply status without the transaction
index. Try two equal amounts, distinct orders, interleaved replies and two
ledger identities. Compare per-beneficiary balances and allow each
ledger/index pair to settle at most one order. Mutate the beneficiary,
reuse a receipt and replay a late callback. Prefer a direct authenticated
response bound to the saved call. If history is needed, cap requests and
bytes from a verified checkpoint. Incomplete evidence must leave the hold.

The [flexible HTTP documentation](../../../cdk-rsx/crates/cdk-rsx-management/src/lib.rs)
describes outer errors as preflight failures. The same adapter can return
`ManagementError::Decode` after awaiting a reply. Narrow the guidance and
add a response-vector test plus a [caller decode step](../../../verification/targets/ic/examples/FlexibleDesk.tla)
after a provider effect. A decode error alone cannot justify repeating
the effect. This review found no example of a valid current management
reply triggering that path.

### 4. Prove what reaches durable memory

[Store](../../../cdk-rsx/crates/cdk-rsx-store/src/scope.rs) finishes a
write scope even on an ordinary returned error. Pending destructors can
enqueue descendants before record finalization. [Nested field checks](../../../verification/docs/workstreams/store-fields.md)
and [mixed finalization](../../../verification/docs/workstreams/store-mixed-finalization.md)
start or end at different points. The larger [provider composition](../../../verification/docs/workstreams/store-completion-batch14.md)
did not reach its required covers.

* Follow a nested edit through two actual owners, two dirty segments,
  retirement and [Hylix publication](../../../cdk-rsx/crates/cdk-rsx-engine-hylix/src/working_set.rs).
  Compare fresh and cold reads, untouched bytes and live identities on
  success and ordinary error. Inject an abort after the first provider
  write and check rollback in an installed message. Keep rollback in
  the test environment.
* Run [generated startup](../../../cdk-rsx/crates/cdk-rsx-macros/src/root.rs)
  on populated V1. Adopt A, convert B, omit C and its child, then reuse a
  slot. Require exactly one destruction per retired owner, stale old
  handles and no repeated conversion on a second KEEP. A late rejection
  must leave V1 writable. [Retirement proofs](../../../verification/docs/workstreams/store-retirement-batch11.md)
  still separate parts of this path.
* Bridge the [Nyxus reuse proof](../../../verification/proofs/nyxus-lifecycle/slab.rs),
  which keeps a cell live, to [final slab return](../../../verification/docs/workstreams/final-slab-return-batch14.md).
  Release the last cell, coalesce, return the page and reacquire it.
  Protect a separate live neighbor and check old identities throughout.

## Further checks by subsystem

| Area | Missing comparison | Smallest useful test |
| --- | --- | --- |
| [Hylix map](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/map.rs) | The three-key proof excludes depletion. A missing-key removal can still restructure a tree. [Fuzzing](../../../tests/fuzz/src/targets/hylix_map.rs) checks only presence for some displaced values. | Use two minimal leaves and a separator. Try an absent key and a full debit. Compare the entire returned value, root and length, surviving entries, funded index and allocation identities after reopen. |
| [Ashroot](../../../cdk-rsx/crates/cdk-rsx-ashroot/src/planner.rs) | The [delete proof](../../../verification/docs/workstreams/relationship-delete-batch12.md) leaves reverse-index completeness and final intent filtering open. | Mix overlapping cascades, SetNull, Restrict and cycles. Use the same key in different tables. Try exact and one-short budgets. Compare every affected row and reverse edge. A skipped edge, double charge or stale null should fail. |
| [Rechain reader](../../../verification/docs/workstreams/rechain-reader.md) | The cursor proof receives an acknowledged count. Actual business writes can diverge from it. | Return an error after accepting one of two rows, trap before cursor publication, KEEP and retry. Compare writes to an independent fold over the acknowledged prefix. Deliberately write an extra row with the correct cursor. |
| [Reactor transport](../../../cdk-rsx/crates/cdk-rsx-reactor/src/transport.rs) | [DeliveryCluster](../../../verification/proofs/ic-protocol/DeliveryCluster.tla) abstracts a single lane per peer. | Partially acknowledge Control and Interactive, append concurrently, lose or trap an acknowledgement and retry a shorter prefix. Compare exact residual bytes, monotonic cursors, effects and permits. |
| [Minima bitmap fuzzing](../../../tests/fuzz/src/targets/minima_collections.rs) | The generator's maximum is `65,535 × 8 = 524,280`. It cannot reach the second [64 KiB block](../../../cdk-rsx/crates/cdk-rsx-collections-minima/src/bitmap_set.rs) at 524,288 or rejection at 600,000. [Unit tests](../../../cdk-rsx/crates/cdk-rsx-collections-minima/src/bitmap_set_tests.rs) cover isolated edges. | Generate full-width boundary IDs and require seed coverage. Try a valid prefix with an invalid last ID. Check no allocation or partial write and compare the entire final set by paging. |
| [Minima graph fuzzing](../../../tests/fuzz/src/targets/minima_graph.rs) | Intersections drain before mutation. | Pause after a weighted pair. Across no-op updates, physical compaction and KEEP, require exactly the remaining pairs. A logical change or owner replacement should give [the stale error](../../../cdk-rsx/crates/cdk-rsx-collections-minima/src/graph/algorithms.rs) and untouched output. |
| [Reactor scheduler](../../../cdk-rsx/crates/cdk-rsx-reactor/src/scheduler.rs) and [timers](../../../cdk-rsx/crates/cdk-rsx-timers/src/state.rs) | Dispatch quotas alone omit reconciliation and removing cancelled heap heads on rearm. [Progress checks](../../../verification/docs/workstreams/workflow-composed.md) assume fairness. | Count total hook work separately from dispatches. Vary due and dirty drivers independently of population. Combine cancelled prefixes, overdue busy serial timers, yield and restored funding. Check next-live wake and progress under explicit time, capacity and scheduling assumptions. |
| [Ashroot upgrades](../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/engines.md) | Row limits leave mapper cost and peak memory open. The [larger rebuild proof](../../../verification/docs/workstreams/ashroot-rebuild-owner-batch14.md) reached a solver limit. | Extend the [installed upgrade test](../../../tests/pocketic/ashroot-evolution.mjs) with maximum widths, fan-out and retirement. Compare late rejection at matched scale. Measure high-water heap, stable writes and whole-install cost. |

Keep expensive comparisons in the test harness. Allow applications to supply
their own transition, receipt and selector predicates. These checks require
no application history scan or rollback journal.

## Keeping proofs current

I compared three local [test plans](../../../tools/tests.toml) at the reviewed
commit. The default PR plan and `--changed 22294a867` each selected 513
tasks, including 105 proof audits and 168 verification test modules.
Neither selected any of the 18 `proof`, 15 `tla` or 15 `downstream` tasks
visible in the 574-task `--all` plan. These are selection counts.
[Scheduled tests](../../../.github/workflows/tests.yml) use the default
selection. A [separate packaged CLI workflow](../../../.github/workflows/tools-quickstart.yml)
runs Chat with pinned TLC on matching changes.

Add a job using the pinned tools to run affected proof producers and their
negative controls. Test selection on changes to a reducer, Takt, a proof
template and Wasm generation. Run the supported proof suites periodically.
Report source matching, solver results, reached witnesses and installed
observations separately. A source audit cannot refresh a solver result.

## Scope and reproducibility

Reviewed repository `5106d16c62eb58a35baea03c96dd5f41a2cc2322`,
SDK tree `8ef4236b5cef6bac8ec5ead93aea2e964b3f5784`, verification tree
`5d40687bda89fb8bb659c7e631a003bb83e9d3dd`. I recomputed the
[SDK scenario inventory](../../../verification/contracts/sdk.json)
with `sdk_contracts.audit_source()`. Its SHA-256 was
`ca7f36dfb09cee3c6fd7ccb5c3e354ce838badd056d4bdc3b0e076a5672d9b67`.
The harness recorded unchanged sources across the run.

With [the pinned environment](../../../tools/env.sh) and isolated prepared
Cargo dependencies, all 11 selected tasks passed. The seven native suites
reported 622 passes and one ignored Store documentation example. The other
four tasks exercised owner-history induction and TLC checks. The disposable
probes above were additional. I used Z3 4.15.4 and TLC from tla2tools 1.7.4.

```sh
source tools/env.sh
python3 -B tools/test.py run --output "$fresh" --cargo-home "$prepared" \
  --jobs 4 --build-jobs 5 \
  --task native:cdk-rsx-store --task native:cdk-rsx-takt \
  --task native:cdk-rsx-rechain --task native:cdk-rsx-collections \
  --task native:cdk-rsx-ashroot --task native:cdk-rsx-reactor \
  --task native:cdk-rsx-wire --task downstream:owner-history \
  --task tla:owner-laws --task tla:ic-protocol --task tla:transaction-expiry
```

This pass reviewed existing Kani, installed Wasm, PocketIC and fuzz evidence
from source. It did not rerun those campaigns, qualify performance, exercise
playground apps or deploy anything.
