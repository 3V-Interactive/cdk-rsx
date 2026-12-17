# Matching installed Takt executions to model paths on 19 canisters

Two builders used the packaged SDK to extend the [previous trials](../2026-12-17-takt-fleet/README.md).
Each ran a separate PocketIC fleet. The auction had ten canisters and the
treasury had nine. Each fleet installed a single multi-role Wasm on distinct
principals and checked every module hash. The control plane was trusted.
All transfers used local prototype balances. No external canister was changed.

## What exposed the gaps

**Treasury.** One Takt handler queried eight policy canisters, then waited
for a review delay. It required five distinct valid approvals. Attempt 1
sampled five approvals. Its ten-second timeout led to a retry two seconds
later. The retry sampled four approvals. At about 17 seconds the older
positive reply settled the call while the retry was still running. Checking
only the current attempt would misidentify which votes justified the credit.

| Installed checkpoint | Logical calls | Physical futures | Observation |
| --- | ---: | ---: | --- |
| First poll | 1 | 1 | Attempt 1 running |
| Backoff | 0 | 1 | Attempt 1 timed out |
| Overlap | 1 | 2 | Attempt 2 running |
| Paid | 0 | 1 | Attempt 1 supplied the accepted votes |
| Drained | 0 | 0 | Same credit record after attempt 2 returned |

The old CLI passed three ordering properties. Its entire 262-state lifecycle
could reach payment with attempt 1 still running, but could never retain
attempt 2 at that point. The [updated model](../../../../verification/docs/workstreams/workflow-lifecycle.md#which-attempt-supplied-the-result)
tracks the winner, the outstanding ticket and the resolution fence. A
deliberate change that released the wrong ticket failed `HandlerAccounting`
even though the slot count was unchanged.

The installed scenario also reversed the finish order, revoked and restored
authority, rejected a stale quorum and refused a minority result that
arrived before the older quorum. A double timeout retained both futures.
Expiry refunded the reservation once and late returns left that record
unchanged. The final balances were 4,000 cash and 6,000 credit, with three
payouts, four refunds and no outstanding work.

**Auction.** Four venues quoted concurrently. Each branch sent its own
quote to a different validator before joining. The winner allocated stock
and the settlement vault recorded the fill. The old CLI could only follow
one task per branch. The [new checker](../../../../verification/docs/workstreams/workflow-parallel.md)
walks each path, checks the accepted prefix and tracks each retry rule's
budget. The skip-a-task control failed `PathOrder`.

The test released replies in reverse order. Venue B won the tie with C.
After an allocation with a mismatched reply, the coordinator retried
the saved request byte for byte. B allocated 22 units once and the
vault posted once. In separate orders the test lost a vault confirmation,
changed a price version without changing the price, imposed a validator
cap and raced two claims on one version. Exactly one claim filled.
Two distinct validation failures arrived D then B while A remained
pending. The join waited for A and returned B's earlier declaration.

## What each check establishes

The independent design models use application-authored transitions.
TLC exhausted 13,656 auction states and 2,592 treasury states and reached
five witnesses in each. Dropping the version check and double posting
violated separate auction invariants. Ignoring the epoch, accepting stale
votes, paying twice and discarding a live physical ticket each violated the
expected treasury invariant.

Native tests called the Rust owners directly. The auction checked 192
combinations of merge order and policy plus venue and vault receipt laws.
The treasury checked all 390,625 combinations of eight five-way ballots
under six authority and deadline conditions, duplicate votes and settlement,
a late return against a replacement hold and maximum-width inputs.
The design models and Rust tests use separate representations.

The generated workflow checks used the actual registered Takt graphs and
compiled participant modes. Safety searches exhausted 354 treasury states
and 36,095 auction states. Adding the application's allocation and posting
record produced 36,101 auction states. The ledger model for this order
allowed both a missing effect and a lost confirmation. It assumed receipts
suppress duplicate effects. Replacing that rule with an increment led to
two allocations and refuted `SingleSettlement`. This was a change to the
model. The installed peer kept its receipt.

## One installed execution at a time

With [`--trace-scenario`](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#match-an-installed-execution-to-a-workflow),
the CLI ran ordinary model checks and a fresh installed scenario before
looking for one path through the generated graph. The application supplied
the observations, their labels and a predicate mapping each observation
to state. The [TLA+ monitor](../../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/trace.tla)
advanced on distinct state changes. It could skip unobserved work. Each
successful run passed 26 ordinary checks and matched every checkpoint.
The model positions below count the initial state as 1.

| Fresh run | Execution | Matched model positions | Observations |
| --- | ---: | --- | --- |
| Treasury, original reply wins | 0 | 6, 9, 12, 18, 19 | First poll, backoff, overlap, payment, drain |
| Treasury, retry wins | 4 | 6, 9, 12, 19, 20 | Same logical and physical counts, different winning votes |
| Auction | 0 | 5, 13, 25, 29 | Four quotes outstanding, four validations outstanding, award retry with one allocation and zero posts, one post for 22 |

An intentionally wrong mapping required the original winner at payment
and the other winner after cleanup. All four separate reachability
witnesses passed. TLC exhausted 648 states in the combined search without
finding that sequence. The CLI refuted the correspondence and withheld
the conditional application claims. Changing a checkpoint's execution ID
is also rejected at input validation. A fresh `--check` reproduced the
positive report. Separate edits to copies of the observations and the
generated monitor were both detected before another install.

**Limits.** The app must read the intended executions, verify peer
identities and compare meaningful fields in `Matches`. An overly broad
predicate can explain an incorrect implementation. The handler model
permits an older success during the second suspension, with an open
resolution fence. Old successes in backoff, after another negative
reply or after a second timeout remain outside that race projection.
The join assumes admitted saved requests and open retry deadlines.
Nested forks, unbounded progress, replica scheduling, arbitrary policies,
receipt eviction and full Rust-to-Wasm correspondence remain open.
The checks added no runtime instrumentation.

## Source and rerun scope

Both private package sets used SDK 0.1.5. The baseline was unified commit
`a6c35b73252f1f755b4c212ab533873546c41de6`, archive SHA-256
`7083e4ece1000ac3427ff467d61967f364be6562b44970a311f7c49b05193b35`.
The rebuilt fleet used unified commit `835b5e40fb939485c17c565e2428447fd5797bc2`,
archive `889c67b7b15d8e4ad6fd8c24ddf3696c5d20513ee01fd7b6102b2b478f79c94a`
and CLI `6433581564ca269a5877e22b1bdc70094af5b4f552c6be45de067a5f71c21ce5`.
The target was `wasm64-unknown-unknown` with `nightly-2026-10-15`.
PocketIC SHA-256 was `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
TLC 1.7.4 SHA-256 was `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`.

| Build | Canonical source closure SHA-256 | Prepared and installed Wasm SHA-256 |
| --- | --- | --- |
| Treasury, first trace and stale evidence controls | `78478ee91ae61da1d00d6ddb482d4854100080c0ad5aa4f61a4957b808b96894` | `339d54423e42f12d9d3e013c3bbb28a888e05b83c83dc7bde4e851a50a25179e` |
| Treasury, both winners | `e5287e4477e67ac80364fa1bd2d4588d9188e7d8f3b5169788c45d0a94db93fb` | `5873ecadd42afba41f311e6f3bdb62714069ada0a63df255c70f3124b77905b5` |
| Auction | `c786ba92762d5f293be3687434e7c7fd1e508ae2114b271fbc5d4bb2b126fa1c` | `61d830c66d8954c74758a426aeb3046af40a987bbbff3e07216df6c965f9837c` |

Each build used a fresh source copy and a private Cargo target. We checked
all SDK dependency archive digests against the staged package set. The
second treasury build added a second observation entry point and removed
redundant repetitions of the same base-five ballot combinations. The
editable prototypes and rehearsal commands live in the ignored local
`playground/takt-network` directory. From a provisioned checkout, run
the maintained [test harness](../../../../docs/testing.md) as follows.

```sh
python3 tools/test.py run --task downstream:workflow-ops \
  --task downstream:automatic-retry --task native:cdk-rsx-cli \
  --task proof-audit:app-kit --task verification:tests/verification/test_app_kit.py
```
