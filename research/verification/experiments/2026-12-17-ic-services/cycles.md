# Cycles after a response or timeout

**Accept cycles before replying or rejecting.** In the same Wasm turn,
PocketIC let a canister accept cycles after either response. The
[System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
specifies zero remaining availability at that point. A separate issue
arises at the caller. A zero callback refund can coexist with a later
balance credit. A balance delta cannot identify a completed transaction.

## What differed

I reviewed the model at harness `4507930a31708f4de112f539515fdf4767fbe6fe`,
SDK tree `1351abe556bfe30ca145ee5e75cd83a966dfddcd`. The replica paths
below refer to the working tree at `/srv/shared/ic` based on
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Its local changes include
profiling and cost instrumentation. The installed binary was tested
independently.

I checked both [pinned documents](../../../../verification/tools/ic_protocol.toml)
at `dfinity/developer-docs@5f3d36255d60e6eab4ff1127643b394bd63e7beb`.
In `abstract-behavior.md` lines 5856–5867, reply and reject immediately
zero the available amount. Lines 5875–5878 and 5900–5907 use that amount
for the 128-bit availability and acceptance calls. The accompanying
`canister-interface.md` lines 675–707 and live documentation agree.

Under `rs/embedders/src/wasmtime_embedder/`, `system_api.rs` lines
2823–2839 and 2890–2915 stage the response. The cycle calls at 1623–1693
delegate to `system_api/sandbox_safe_system_state.rs` lines 1039–1048 and
1131–1170. The latter subtracts prior accepts from the incoming context,
without consulting the staged reply. A trap resets that turn's balance
change and withdrawal in `system_api.rs` lines 1817–1844.

Under `rs/replicated_state/src/canister_state/`,
`system_state/call_context_manager.rs` lines 525–578 drain the remaining
attachment on reply, reject or final failure. A successful return without
a response or outstanding calls can commit acceptance and still produce
a system reject. See the [starvation rule](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/#rule-starvation)
and `abstract-behavior.md` lines 1493–1497 and 1626–1657.

## How a separate credit can arrive

- In that same directory, `system_state.rs` lines 1425–1474 synthesize
  `SYS_UNKNOWN` with zero refund for an expired callback or shed response.
  Lines 1560–1615, 2148–2159 and 2728–2771 credit the balance directly
  when a best-effort response arrives with a retired callback or an
  already queued response. There is no second callback.
- `queues.rs` lines 1550–1586 and 1654–1657 can instead pool a dropped
  inbound request's payment or a dropped response's remainder.
  `queues/refunds.rs` lines 42–69 aggregate by recipient. The original
  call identifier is absent.
- Under `rs/messaging/src/routing/`, `stream_builder.rs` lines 870–969
  route, defer or discard pooled refunds. `stream_handler.rs` lines
  1147–1177 and `rs/replicated_state/src/replicated_state.rs` lines
  1146–1166 credit the recipient if present. A missing recipient can lose
  the funds. [Properties 9–11](https://docs.internetcomputer.org/references/message-execution-properties/#property-9)
  provide no recovery guarantee for `SYS_UNKNOWN`.

The attachment is separate from cost. `rs/config/src/subnet_config.rs`
lines 475–548 and 591–614 select different default execution and
transmission rates on application and system subnets.
`rs/types/cycles/src/compound_cycles.rs` lines 109–136 describe the free
schedule. Even under that schedule, `rs/cycles_account_manager/src/cycles_account_manager.rs`
lines 669–701 withdraw transferred principal. The
[cycle model](../../../../verification/docs/workstreams/ic-cycles.md)
starts after dispatch and excludes fees and other spending.

## Checks

TLC 1.7.4 explored 17,602 states, found twelve witnesses and caught
eleven faults. The model splits unknown-response selection from callback
execution and allows a separate credit before or after execution or
no credit. Same-turn acceptance after a response has two explicit profiles.
The [installed probe](../../../../tests/pocketic/ic-cycles/README.md)
compares the replica profile. Three fresh runs produced identical reports.

- With ten billion attached, both post-response cases observed ten billion
  still available, accepted four billion and refunded six billion. The
  specification profile accepts zero and refunds all ten.
- A normal return without a response retained four billion and delivered
  code 5. Trapping during acceptance retained zero.
- Across two application subnets, the peer committed four billion before
  the caller's two-second deadline expired. After advancing four seconds
  the caller saw code 6 and a zero callback refund. Its net debit was
  4,012,178,268 cycles. That rules out losing the entire six-billion
  remainder under the isolated probe's cost assumptions. It does not
  distinguish direct credit from pooled delivery or prove exact pricing.

WABT 1.0.36 compiled Wasm SHA-256
`55c57dda4c84b328aeaaf33dcc92dcf989f15fcba289f8fcc952ab844d195c16`.
The pinned PocketIC server SHA-256 was
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
