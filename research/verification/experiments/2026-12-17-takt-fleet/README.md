# Checking Takt payouts, async approvals and parallel quotes on 17 canisters

Three builders each used a private package set to create an application,
a design model, Rust tests and a local Wire scenario. The first CLI could
check the two sequential payments. It left the async handler and the
parallel branches unresolved. After extending the proof tools we rebuilt
each app from a fresh lockfile and checked the same scenarios. All three
passed on fresh PocketIC installations. They ran as **three independent
fleets**. Each fleet used a single Wasm image installed on distinct principals.

## What we verified

| Application | Independent design | Generated workflow | Installed observation |
| --- | --- | --- | --- |
| Two payment desks and four vaults | 9,569 states and eight witnesses. Repeated credit and accepting another receipt violated separate invariants. | 1,495 states. Reserve before both ordered payouts, both before finalization. Both operations use Reconcile and at most one attempt. | 12 settled orders, 24 credits. The vaults held 21, 1,030, 45 and 73 units. With 24 fees and 807 available, all 2,000 units were accounted for. |
| Treasury and five risk witnesses | 6,722 states. Ignoring authorization changes, trusting a forged vote and releasing twice each violated the intended invariant. | 75 lifecycle states. Reserve before Poll, Poll before Settle, settlement required for success. Adding the app's vote and hold record gave 1,966 states. | A revoke and regrant invalidated a three-vote approval. Two competing submissions with one nonce earned one credit. Expiry released a timed-out hold once. The run ended with two credits, three refunds and no outstanding work. |
| Auctioneer and four venues | 2,944 states and four witnesses. A stale version violated the fill rule. | 4,345 states. An award required all four accepted quotes and selection. Early collection, merging after failure, reversing the merge and propagating the last failure each violated a different invariant. | D, C, B, A reply order preserved the tie break. A mismatched confirmation after commit led to an exact-byte retry and one 22-unit allocation. An unchanged price with a new version was refused. Two orders racing one version got one fill. |

The counts describe different finite graphs. Each workflow search used
the registered JSON graph and compiled participant modes. TLC exhausted
the safety graph for every passing application property. Each requested
witness required a separate non-initial counterexample to its negation.
All application claims remained **conditional**.

### Payments

A saved `Remote.Operation` can return an immediate result. Even a dispatched
request may produce no write in the model. The first success witness
accepted both payouts and finalization in 14 states with zero modeled
effects. Adding `effects = 2` required a 17-state path with a dispatch
and write for each leg. A second witness required recovery on the right
leg. These existential checks cannot establish that every approved order
paid the intended beneficiaries.

For a separate [reducer comparison](../../../../verification/docs/workstreams/reducer-graph.md),
the actual vault service agreed with 861 native transitions over 41 states
and 21 actions. There were 112 commit outcomes and 749 refusals. A replay
could return a commit outcome without another credit. The installed path
matched 12 distinct transitions, four commits and eight refusals. The
adapter chose the projection and one replay prefix per state.

The six-canister test truncated evidence after a vault credited a leg.
Blind retry was refused. Recovery confirmed the matching receipt with the
original vault, rechecked the reservation and resolved the blocked task.
Eight pending slots filled before the next submission returned Busy.
An unavailable vault can keep funds on hold indefinitely.

### Async approvals

One Takt future made five read-only calls. Native tests exercised 3,125
ballot combinations under six authority and deadline conditions, duplicate
ballots and a late reply after a replacement hold. The installed test
rejected a wrong signer, a wrong nonce and an unavailable witness as votes.
The controller operated all five witnesses. Their decisions can occur at
different times and each witness can misstate its own policy.

A single PocketIC tick could finish all five same-subnet calls. A bounded
timer after the second vote let the test revoke and restore authority
while the handler was suspended. With a 120-second delay, the 60-second
logical timeout preceded the 90-second hold expiry. The test observed
zero pending executions, zero logical calls and one live physical future
before its eventual exit. The [handler model](../../../../verification/docs/workstreams/workflow-lifecycle.md)
now tracks detached tickets. A separate generated fixture exercised a
retry with two physical tickets and retirement of the earlier ticket
while the newer one remained live.

The application supplied transitions for a hold, up to five ballots,
revocation and settlement. Both payment with three votes and refusal
after revocation with three votes were reachable. Removing the epoch
guard refuted `FreshApproval`. Returning an empty set on unhandled
transitions left the model unresolved. The CLI reran the good model with
`--check`. The [smaller guide example](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#track-application-state-across-takt-steps)
checked 106 states and both witnesses. The app supplies these transitions.
Neither their correctness nor the correspondence of each suspension to
a particular vote follows from workflow generation.

### Parallel calls

A fixed number of self calls was an unreliable delay. A test controller
released each held reply across bounded management callbacks. The test
discarded the random bytes. It inspected the four simultaneous saved
requests and compared the retry destination and bytes. Native checks
covered all 24 permutations under four eligibility and floor conditions.
The [join model](../../../../verification/docs/workstreams/workflow-parallel.md)
covers one initial fork, one task per branch and a linear continuation.
It assumes admitted dispatch and abstracts prices, peer receipts,
accounting, Rust merge functions and transport failures within a call.

## Tool changes and remaining boundaries

- [The CLI](../../../../cdk-rsx/crates/cdk-rsx-cli/README.md#choose-the-model)
  accepts multiple witnesses and a build-pinned sequential operations
  module. Its explanation includes the modeled write count. It retains
  wrapped owner records in traces. A confirmed safety failure in a custom
  design now gives a structured summary. The stale authorization example
  recorded 19 actions through revocation, restoration and settlement.
  Removing one witness from a recheck, repeating a witness and omitting
  the required operations file each failed before a report was issued.
- [Delivery replay](../../../../verification/docs/workstreams/delivery-replay.md)
  checks 40 installed checkpoints, including a custom early sink, a
  trapped callback, a missing reply, KEEP refusal and recovery. These
  probe checks are separate from the 17 application canisters.
- The model leaves successful old replies racing newer attempts, the
  aftermath of a double trap, nested joins, simultaneous executions and
  arbitrary Rust and Wasm correspondence open. The installations test
  selected schedules. No economic security, liveness or live deployment
  claim follows. None of the apps moved real assets.

## Cost of one approved draw

Two fresh six-canister runs each approved 4,000 units from a 10,000-unit
line with exactly three votes. Each started tracing after setup and stopped
after settlement with all six canisters idle. The [trace collector](../../../../tests/pocketic/native-memory-trace.mjs)
recorded the same totals twice, with no truncation, dropped executions or
replicated errors. The 20 replicated executions included nine updates,
three global timers and eight reply callbacks. The 23 nonreplicated
queries were excluded.

Of 12,406,957 charged instructions, 11,920,000 were page access charges
(96.1%). The treasury used 10,726,836 instructions. Each witness executed
once. The sum of per-execution 64 KiB page counts was 91 accessed and 58
dirty. These counts can include the same page in several executions.
This is one instrumented schedule on the pinned local binary with a
deliberate review delay. No before-and-after performance comparison was
made. No production runtime or retained layout changed.

## Source and rerun scope

Baseline unified commit `ae031e45b8a86970547358c05e41241d70ab27d5`,
archive SHA-256 `f48662a6f699f9f39568a60cb73429d82b152a256049257f0beca4960dcfe036`.
The rebuilt fleet used unified commit `f9b40fc027ac592b66d47a7155d49c01caf96c6e`,
private SDK 0.1.5 archive `85b5f50fb906654636bcc39b73e39e56c2fe2cc450d405f3a26276fb76a28c0c`
and CLI `5e323085c9e247e0c681a873a3b542269e81fa907d51d97f8cab843c2f2995dc`.
The target was `wasm64-unknown-unknown` with `nightly-2026-10-15`.
PocketIC SHA-256 was `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
TLC 1.7.4 SHA-256 was `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`.

| Rebuilt fleet | Canonical source closure SHA-256 | Prepared and installed Wasm SHA-256 |
| --- | --- | --- |
| Payments | `7dd55c896b96f1515ff1a2c307a9a3881ad182b62e78301c87de387ca25b758b` | `479717e8f08bdfd599a21cd64710cb88d7066caf81af982a9d1bcc98a711a055` |
| Treasury | `235d335d2ff35cc7c216fc9ca604622a70f82cd2a9460f2539e00304f7b003c0` | `3d930dcac39d6f79b780bbd71e054aab73fdfffec4804a95a4fd40eea9ff7d0f` |
| Auction | `31283bc289bb9c11499077a4c318a3ea1d0927a7b8c6ba6955c52bab0f304516` | `434e2982cde6f1edda4f358a9daf2a1116efd90c679fa9653d585eb7432ac8f2` |

A subsequent trace-label correction restored TLC action names such as
`Timeout` and `DetachHandler`. We reran 56 workflow cases on copies of
the generated payment and treasury models. Passing searches retained
their generated and distinct state counts. Witnesses retained their
expected violation and trace length. The installed figures above refer
to the recorded package set. The eight registered tasks, including the
40-checkpoint replay, passed on that clean source. The verification tooling
suite passed 1,624 tests there. After the trace correction the CLI passed
67 tests including the generated handler and fork controls, and the two
affected Python suites passed 26 tests.

The prototype sources and commands live in the local, ignored
`playground/takt-fleet` directory. Run the maintained SDK checks from a
provisioned checkout with the [local test prerequisites](../../../../docs/testing.md).

```sh
python3 tools/test.py run --task downstream:workflow-ops --task downstream:replay
```
