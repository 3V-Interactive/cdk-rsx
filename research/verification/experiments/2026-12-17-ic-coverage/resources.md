# A deposit can fund an empty canister

An order desk has five units in its main balance and three reserved for
resources. Its freezing limit is six. An idle charge of three leaves the
desk frozen with its order intact. A sponsor can thaw it. A charge of nine
exceeds both balances and the reviewed scheduler removes its code, durable
orders and local snapshots. A later deposit still succeeds. The sponsor
has funded an empty canister.

[ResourceDesk](../../../../verification/targets/ic/examples/ResourceDesk.tla)
checks both schedules. `NeverSaved` reaches the same nine-unit bill with
an earlier deposit. `NeverRetired` gets a response after a new installation.
The refund arrives but the old callback cannot run. A missing order on a
fresh install cannot justify repeating a charge. `NeverSafeRetry` relies on
an independent, final unpaid decision by the peer. `RetryLost` drops that
requirement and produces two charges.

## Rules and evidence

This review started at harness `9b79e9c5c3ad11121607aadaada39a79f8930659`,
SDK tree `9881a0c4751c6f30309c671e620188b1f267d971`. Replica paths below
are under `/srv/shared/ic/rs` based on
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Line numbers include local
profiling and cost accounting edits. The replica tests below were inspected
as source.

- **Funds.** The [abstract cycle rules](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L562-L612)
  let reserves cover the freezing limit. Only main funds above the remainder
  are spendable. The [System API](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L655-L663)
  exposes a nonnegative amount. Exact coverage and a deficit both yield
  zero. In `cycles_account_manager/src/cycles_account_manager.rs` lines
  615–667, 926–951 and 1521–1554, the threshold accounts for memory,
  message memory, compute allocation and reserves. An ordinary update can
  still fail prepayment at exact coverage
  (`execution_environment/src/execution/call_or_task.rs` lines 101–161).
- **Growth.** [The reservation cap](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L62-L78)
  still applies when a [response may finish frozen](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1386-L1418).
  See `embedders/src/wasmtime_embedder/system_api/sandbox_safe_system_state.rs`
  lines 1014–1036 and 1303–1412, `execution_environment/src/execution/common.rs`
  lines 931–967 and `replicated_state/src/canister_state/system_state.rs`
  lines 2209–2305.
- **Depletion.** The [abstract rule](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L4335-L4389)
  enables uninstallation at two zero balances. Lines 4533–4571 drain
  reserves first. The reviewed replica bills periodically and defers
  charges during paused execution. Exact payment may leave code installed
  at zero until another charge. A shortfall burns both remainders, releases
  allocations and clears recent history, logs and snapshots. See
  `cycles_account_manager/src/cycles_account_manager.rs` lines 1576–1650 and
  1819–1936, `execution_environment/src/scheduler.rs` lines 901–1020 and
  `scheduler/tests/charging.rs` lines 243–395 and 541–590 in that directory.
- **Manual removal.** [Uninstall](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L239-L253)
  retains balances and allocations. The model keeps local snapshots on
  this path. The specification names controllers and subnet admins. The
  reviewed `execution_environment/src/execution/common.rs` lines 590–604
  also allows the governance canister. The fixture checks both policies.
  In `execution_environment/src/canister_manager.rs` lines 836–875 and
  3271–3346, uninstallation removes the execution state and clears the
  timer, chunks and certified data. A [deposit](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L460-L464)
  only adds funds (lines 1620–1651 and `execution_environment.rs` lines
  2998–3026 in the same directory).
- **Responses.** In
  `replicated_state/src/canister_state/system_state/call_context_manager.rs`
  lines 828–861, uninstall rejects outstanding unanswered calls and marks
  contexts deleted. The [late refund rule](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L4220-L4248)
  preserves returned attachment. In `execution_environment/src/execution/response.rs`
  lines 308–354, 854–898 and 1331–1360, initial credits precede the
  deleted-context and extra prepayment checks. The latter uses main
  funds without the freezing floor. A skipped callback can still cost
  the fixed message fee (`cycles_account_manager/src/cycles_account_manager.rs`
  lines 1345–1459).

## A funded canister can still reject the next update

The [heap setting](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L86-L97)
differs from both the freezing limit and the low-memory threshold.
Compare `rs/embedders/src/wasmtime_embedder/system_api.rs` lines 977–1022
and 3493–3507 with `rs/execution_environment/src/execution/call_or_task.rs`
lines 451–477. A callback can grow past the configured heap limit.
The next ordinary update checks even the heap it inherits. Zero disables
this specific limit. Queries can still retrieve data.

In the [installed control](../../../../tests/pocketic/ic-queries/README.md)
a callback grew from one page to two with a one-page limit. A query
reported two pages. An ordinary update failed before entry. Raising
the limit to two pages allowed an update. `HeapAllowed` projects this
gate separately from reservation costs. The example uses explicit limits
and assumes sufficient memory and cycles for the growth.

## Checked scope

[ICResources](../../../../verification/targets/ic/ICResources.tla)
wraps a management target. Supply current costs, the gross freezing limit
and one accurate quote per resource change. `Receive` stops at callback
admission. Model any later execution refund and application writes
separately. The `depleted` result tells a caller tracking history or
allocations to clear recent changes and reset allocations.

TLC 1.7.4 checked 486 states, thirteen reachable scenarios and fourteen
deliberate faults. The fixture permits one bill or management uninstall,
one optional deposit, one possible new install and one pending guaranteed
response. A separate growth probe tests both kinds of execution. It omits
price calculation, installation fees, paused execution, multiple senders,
deleted canister IDs, version accounting and progress guarantees.
