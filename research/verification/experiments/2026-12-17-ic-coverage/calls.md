# Call construction and independent clocks

An update successfully enqueues a first call, then its second call runs
out of capacity. The first call can still commit. An invalid builder
operation after the first enqueue instead traps the turn and discards
both calls. A single success flag for the whole handler cannot describe
these cases.

## The construction window

The [System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#system-api-call)
and the [pinned sources](../../../../verification/tools/ic_services.toml)
describe the following boundaries.

- `canister-interface.md` lines 544–633 and `abstract-behavior.md`
  lines 5980–6071 cover one pending draft, ordered argument appends,
  immediate withdrawal of attached cycles and release on replacement,
  failed perform or unused return. Registering cleanup or a bounded
  wait twice traps. A zero status still needs the turn to commit.
- Under `rs/embedders/src/wasmtime_embedder/`, `system_api.rs` lines
  1323–1359, 1882–1914, 3061–3312 and 4183–4236 implement the release,
  admission and timeout rules. `system_api/request_in_prep.rs` lines
  134–181 and 210–256 count method bytes against payload space and round
  bounded deadlines down to whole seconds. A timeout of zero still
  selects a bounded call.
- `system_api/sandbox_safe_system_state.rs` lines 1224–1289 can consume
  callback allowance before a later cost or destination check refuses
  admission. Recompute available capacity for each attempt, even after
  receiving the payment back.

[ICCallBuilder](../../../../verification/targets/ic/ICCallBuilder.tla)
models replicated calls with a fixed liquid reserve, supplied capacities
and prepayment quotes, valid destinations, argument memory and callbacks.
Its timeout is a capped duration. The model omits timestamp encoding,
actual fee calculation and callback scheduling.
[BuilderDesk](../../../../verification/targets/ic/examples/BuilderDesk.tla)
explores 190 states with five entry contexts, one two-byte payment and
an optional second send. Eight witnesses cover replacement, cancellation
and admission outcomes. Six controls include falsely reporting success
and inventing a callback.

## Clock at the receiver

The [clock contract](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#system-api-time)
in `canister-interface.md` lines 809–827 and `abstract-behavior.md`
lines 4511–4533 only orders observations locally. `system_api.rs` lines
3337–3359 read time from the invocation. `rs/messaging/src/state_machine.rs`
lines 121–132 keep a nondecreasing batch timestamp on the subnet. That
shared implementation detail cannot justify synchronized time across
different subnets.

[ClockDesk](../../../../verification/targets/ic/examples/ClockDesk.tla) lets
either clock advance independently from 0 to 3. Two immutable copies
expire at 2 on B. In one execution A has already timed out when B first
applies a copy. In another B closes without an effect while A still
believes it can retry. A can release a reservation only on a final
negative answer covering all copies. A missing receipt after pruning
cannot provide that evidence.

All 1,072 states were explored. Six schedules were reachable. Four
mutations violated safety, including releasing at A's local cutoff and
using A's clock to evict B's receipt. These results assume an authenticated
final decision and no receiver restore, with no bound on completion.
