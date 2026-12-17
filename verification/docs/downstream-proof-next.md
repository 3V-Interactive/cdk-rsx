# Next downstream proof assignments

The [December review](../../research/verification/experiments/2026-12-17-defi-gaps/README.md)
identified three ways a passing check can leave a user exposed. A business
branch may never run. An observation can omit a relevant field. The model
used for induction can disagree with the model used for testing.

Start with **A and C together**. Use an actual liquidation and an installed
exchange trade to judge whether the new tooling helps. B, D and E can
proceed independently. These are proposed tasks. The checkboxes record
implementation status, separate from the completed investigation.

## Working agreement

- Use at most five active workers. Assign one owner per section. The
  coordinator owns shared CLI argument registration, module exports,
  [inventories](../contracts/inputs.txt), [targets](../contracts/targets.toml),
  [optional standards](../contracts/standards.toml), [test registry](../../tools/tests.toml),
  SDK guides and shipped skills. Workers supply patches or a list of required
  entries. Give each worker a separate scratch and Cargo target.
- Keep the ordinary authoring path available. All new checks run off the
  production path. Applications supply their predicates, arithmetic, units,
  observations and evidence policies. Developers can add a new application
  mapping without editing RSX. Use the portable kit for target-independent
  checks. Load ICRC explicitly on the IC target.
- The prototype sources and drivers live in the original checkout under
  `playground/defi-math/` and `playground/defi-gap-review/`. They are
  ignored by Git. Give app investigators those absolute paths when using
  separate checkouts. Use new private copies. Preserve the controls.
  Permanent tests need small, self-contained fixtures in the owning workspace.
  Do not depend on these local paths in shipped commands or CI.
- For each assignment return a passing control, the smallest failing case
  with the expected reason, a working corrected case and residual assumptions.
  Report exact revisions, instrumented versus production builds, budgets,
  excluded actions, and separate native and installed counts. A timeout,
  partial run or failed prerequisite leaves the relevant claim unresolved.

### Starting points for the five workers

The paths below are relative to the original `playground/defi-gap-review/`.
Its README lists commands and dependencies. Keep a negative control that
passes the old checks, then demonstrate the precise new rejection. Start
with the smallest case before repeating the installed scenarios.

| Work | Local control | First result to reproduce |
| --- | --- | --- |
| A | `correspondence/rerun.py`, `installed/check.py` | Exclude 130 on a model edge, then 115 on an installed trade. The result helper still agrees. |
| B | `correspondence/census.py`, `correspondence/retry.sh`, `composition/frame.sh` | Distinguish an unvisited branch, a hidden flag and a lost wallet boundary. |
| C | `correspondence/lots.py`, `economics/scope.py`, `installed/prepare.py` | Catch the zero-lot liquidation and the missing lender credit with separate checks. |
| D | `history/ordering.py`, `history/run.sh` | Show why the same expired retry can follow either a paid or an unpaid request. Find a paid one in an archive. |
| E | `async/repro.py` | Reproduce an independent owner update, then reject two winners in one execution history. |

## First wave

### A. Check observed actions against the proved relation

- [ ] **Owner** — A new optional checker under `verification/tools/`,
  focused tests under `tests/verification/` and a portable two-owner
  example. Read [induction](workstreams/induction.md),
  [the runner](../tools/induct.py) and [matched edges](workstreams/reducer-graph.md).
  Consume existing outputs first so this work can proceed alongside B.
- [ ] Let an app adapter map a source row to named projections, exact
  before/after terms and zero or more action terms. Require an explicit
  unchanged-state reason for stuttering and a separate reason for each
  exclusion. Validate each selected row against the original input by
  identity. Reject missing, repeated or silently skipped rows. Report counts
  per projection, operation, commit, refusal and excluded reason.
- [ ] Require final matched evidence, the selected inductive result,
  compatible targets, input and adapter digests, solver identity, component
  list, guarantees, graph initial state, row counts and installed order.
  Recheck fresh inputs. A portable business relation can consume an IC
  projection with the target boundary declared. Avoid equating target labels
  with evidence about platform behavior.
- [ ] For each mapped step check the actual `Next` with its exact action.
  Keep hidden intermediate states and shared constants consistent in one
  connected installed history. Check `Initial` at true starts. For entry
  after setup check all joint predicates, report the entry and distinguish
  invariant membership from reachability. Refusals need independent reply
  and frame checks. Record any missing fields or abstracted effects.
- [ ] **Acceptance** — In the exchange, change only `Next` to exclude
  gross input 115. Rebuild and recheck all hashes. The ordinary 38 checks
  still pass. Reject installed action 11, `Trade true 115 72 72 55`.
  Admit the original. Reject a state splice, a stale adapter, an
  omitted intermediate send and a changed digest. Require at least one
  selected commit and every requested high-risk case. Preserve the
  non-importable status of observed evidence. A satisfiable path proves
  compatibility only.

### B. Make missing branches and ambiguous observations visible

- [ ] **Owner** — [Graph helper](../proofs/reducer-graph/reducer_graph.rs),
  [comparison runner](../tools/reducer_graph.py), optional test-only
  projection helpers and graph-specific tests. Keep schema changes additive
  or coordinate them with A. Keep existing custom projections usable.
- [ ] Let apps name required cases with predicates over a complete
  before/action/outcome/reply/after row. Report counts and shortest
  witness prefixes separately for native and installed evidence. Include
  expected refusals. Treat a missing requested success as unmet even when
  other actions commit. Provide bounded alternatives to exhaustive prefix
  search, including app-selected histories, explicit ceilings, achieved
  depth, comparisons and both divergent prefixes.
- [ ] Offer unambiguous length-framed nested projections for Rust, TLA+
  and JS. Keep exact wide amounts via checked limbs or an app encoding.
  Refuse lossy JS numbers, bad lengths and incomplete leaves.
- [ ] **Acceptance** — The original lending graph must report ten committed
  liquidations and zero solvent full closes. Reserving then retrying twice
  must expose a hidden retry bit at depth two. Moving an item between
  `[10,20],[30]` and `[10],[20,30]` on refusal must fail under framing even
  though raw concatenation survives 62 probes. Test empty and nested leaves,
  an exhausted budget, an unreachable case and a deliberately refused case.

### C. Restore lending model agreement and test individual entitlements

- [ ] **Owner** — Private copy of the lending and settlement prototypes.
  Start with `lending/app/proof/Market.tla` at `Sell`,
  `lending/app/src/pool/rules.rs` at `liquidate`, `lending/link.py` and
  `settlement/Lenders.smt2`. Preserve the original 49-label baseline.
  Use the [app evolution skill](../../.agents/skills/cdk-rsx-app-evolution/SKILL.md)
  and [evolution guide](../../docs/evolution.md). Local prototype only.
- [ ] Cover ordinary partial, dust, indivisible, impaired and stale-feed
  cases. Check both ownership vectors, precise lots, remaining debt,
  borrower credit, price limit, reserve and lender loss in one transition.
  Test whole-lot controls at 152/153 and 124/125 from the review on Rust,
  TLC and installed Wasm. Require unchanged state on refusal. Reject a
  zero-lot sale or a diverted borrower credit even with valid totals.
- [ ] Model partial burns, three or more owners and an unrelated deposit
  during exit. Require exact credit to its owner and the specified floor
  on the first redemption. Quantify cumulative rounding across a sequence.
  Compare full exits with 20 burns of 200. Include a final unit of net assets
  with two holders each owning 300 shares. State whether, when and how
  either can exit. Evaluate explicit residual allocation and fractional
  carry against the same cases before changing the product policy.
- [ ] **Acceptance** — A passing full-exit proof never covers partial exits
  by implication. Verify the selected rounding guarantee separately under
  each admissible order and show the counterexample for an overstrong
  claim. Give A and B concrete fixtures and observed missing branches.

### D. Specify recovery of a possibly unpaid ICRC transfer

- [ ] **Owner** — An opt-in model and runner beside
  [ICRCHistory](../proofs/icrc-history/ICRCHistory.tla), with app tests in
  a private copy of `recovery/`. Reuse [ledger rules](workstreams/icrc-ledger.md)
  and [history validation](workstreams/icrc-history.md). Keep provider
  contracts selectable. Begin with outgoing payments only.
- [ ] Pin the provider, operation, maximum acceptance horizon, immutable
  request and trusted history checkpoint before any possible send. Stop
  new sends during exclusion. Require trusted ledger time strictly past
  cutoff, then obtain a causally later authenticated upper bound. Verify
  the complete interval, including an unchanged prefix, global IDs,
  block types, parent joins and mixed local/archive pages. Represent the
  decision as paid, excluded or still unknown.
- [ ] Keep bounded durable progress across pages. Revalidate ticket,
  generation, user, peer and bytes after every await. Include simultaneous
  release and reconciliation, a second ticket, a pre-commit abort, and
  a payment committed before archive work fails. Model irrecoverable
  missing evidence explicitly. No generic liveness claim follows.
- [ ] **Acceptance** — Reproduce the quiet and 107-block controls, including
  payment 2 in an archive. Test movement between reads, a 100-row response
  cap and a final mixed page. A changed time policy, wrong clock, equality,
  gap, stale anchor, unsupported type or ambiguous matching row must retain
  the hold. A genuine receipt settles once. Only verified exclusion releases
  once. Keep the synthetic expired-approval clock probe confined to local
  tests. Require an explicit trusted time source before relying on it.

### E. Follow competing executions in one installed history

- [ ] **Owner** — [Trace parser](../../cdk-rsx/crates/cdk-rsx-cli/src/prove/trace.rs),
  [monitor](../../cdk-rsx/crates/cdk-rsx-cli/src/prove/trace.tla), scoped CLI
  tests and scenario fixtures. Reuse [the composed graph](workstreams/workflow-composed.md)
  and [owner turns](workstreams/owner-turns.md).
- [ ] Add an opt-in distinction between workflow and independent owner
  observations. Bind each observed execution identity to a stable, distinct
  model ordinal for the whole trace. An owner-only step may change the
  owner while workflow variables remain unchanged. Never assign that
  update to the last observed task. Preserve the existing strict single-ID
  mode and run the original safety search without trace filtering.
- [ ] **Acceptance** — Witness Queued then an independent Paid. For two
  competitors, admit a winner and a loser, reject two winners even if
  separate traces can each win. Refute swapped actors, duplicate binding,
  stuttering, stale input and changed `--check` parameters. Repeat on a
  real generated app with overlapping executions. State all cutoffs and
  test progress with and without the required peer and scheduler fairness.

## Follow-up assignments

| Owner and dependency | Deliverable and decisive check |
| --- | --- |
| Dynamic owners, after B | Extend the [directory](../proofs/owner-indexes/Directory.tla) beyond an insert-only register. Use a private Map/Set, claims and an Ashroot reverse index. Compare edits, deletes, cascade, nullable links and cursor continuation with actual selectors. Independently catch an extra vote on the touched row, a stale index and a changed sibling. Start from the 26-obligation arbitrary-key example. Keep observer constants out of initialization and transition behavior. |
| Pricing, after A and B | Check independent fee and output equations on the same transitions as both users' wallets, both assets, pool inventories and LP fees. Test 15,228/15,229 inputs and two-unit rounding. Specify whether the cap limits nominal rate or actual amounts. Include the one-unit range position, separate LPs, partial crossings, reopening, claims and all-or-nothing refusal. |
| Financial KEEP, alongside D in a separate app copy | Simulate the production switch locally. Freeze the original image, ledgers and client. Pause `lending/app/test/recovery.mjs` after inbound ticket 2 and trapped outbound ticket 4, once callbacks retire. Reuse the initial constructor tuple on subsequent steps. Verify both clients, request bytes, claims, expiry, duplicate and fresh writes after compatible V2. Reject incompatible V2 and verify V1 rollback. Repeat mid-page once D has a scanner. Follow the [KEEP guide](../../docs/evolution.md). |
| Integrated rehearsal, after A–E | Use the [creation skill](../../.agents/skills/cdk-rsx-app-create/SKILL.md) for a local prototype. Combine dynamic private owners, a selector-based thunk, a recorded Rechain action and an unlogged pending transfer. Two Takt executions and another update must compete for the same collateral. Verify action replay, callback trap, stale resolution, exact retries, installed readback and progress assumptions on one path. |
| Implementation proofs, ongoing | Continue [producer and caller obligations](downstream-app-proofs.md) for the actual Takt request, internal writers, storage engines and aliasing. Require target-specific proof and caller preconditions before importing a guarantee. A broader graph comparison cannot discharge this work. |

## Integration gate

Use the [repository runner](../../docs/testing.md) with fresh outputs.
Start with the relevant selections below and add each new regression.
The integrated checkout should also run the verification suite.

| Work | Existing task selectors |
| --- | --- |
| A and B | `verification:tests/verification/test_induct.py`, `verification:tests/verification/test_reducer_graph.py`, `downstream:owner-kit`, `downstream:nested-owner`, `tla:model-starter` |
| C and dynamic owners | `tla:owner-laws`, `downstream:owner-collections`, `downstream:dex-bids`, `downstream:owner-installed` plus separate app-led comparison and fresh installations |
| D | `tla:icrc-ledger`, `tla:icrc-history`, `downstream:peer-payment`, `downstream:transaction-expiry` |
| E | `native:cdk-rsx-cli`, `downstream:workflow-ops`, `downstream:automatic-retry` |

After integration, package the exact commit and try each new capability
from an independent app using the installed skill and exported models.
Include one app-defined action the SDK has never seen. Report solver time,
memory and reached cases. Any runtime change also requires the repository's
matched Heavy16 qualification. These assignments require no live operations.
