# Takt internal Wire conversion

2026-10-19. User explicitly selected ic-wire for internal payloads, Reactor wire
and canonical blocks; public application/native-participant interfaces remain
Candid. This replaces the previous Candid/CandidX byte contract. There is no old
queued-message decoder, migration or runtime codec negotiation.

Implemented in the Takt/generator/application lane:

- `encode_message`/`decode_message` use SDK scoped Wire with shared Reactor payload
  limits:2,000,000 bytes,66,000,000 allocation allowance,2,000,000 nodes,depth128.
  Takt's separate65,536-byte saved request bound and existing payload/error
  admission/storage limits remain enforced.
- Explicit native helpers retain Candid for declared public actor calls. The
  generator selects these only for NativeUpdate/NativeQuery; Reactor and child
  requests use Wire. Recipe fixtures were regenerated with the generator.
- Coordination's finite engine IDs use their actualu64/u32 domains. Topic,
  request, Notice and Event byte fields use the shared byte-buffer adapter.
  Authenticated routes, exact producer/visit/version targeting, subscription-before-
  admission, saved retry bytes, pending event ownership and acknowledgement rules
  are unchanged. Public inspection requests/results remain Candid.
- Takt execution and coordination memory have a zero-object-size schema marker
  for the new opaque-byte protocol. Existing incompatible saved roots reject by
  the compiled contract; no hot-path version check or old reader was introduced.
- Four peer/action DTOs use SDK arbitrary-magnitude Wire Nat/Int, so oversized
  units still decode and receive the reducer's InvalidUnits result. Public
  Counts/start/metrics/status remain Candid. Canonical Envelope serialization
  includes only action, excluding transient now/prepared identity.
- Four memo contracts are shared public Rust DTOs with borrowed Cow strings for
  encoding. The child contract uses its actual stored12-field request domain,
  borrowed byte/slice serialization and checked256-byte topic/32-block bounds.
  Removed the old Candid compatibility projection's prepared/SavedRequest types;
  task transport state cannot be imported by a new child.
- Chat internal peer payloads use arbitrary Wire numeric carriers before existing
  u128/u64 domain checks; public API remains independent Candid. Existing Rust
  Chat Action fields and reducer behavior are preserved. This does not establish
  Motoko recorded-Action parity; the prior mismatch remains outside the matched
  workload with recording disabled.

Focused checks (pinned compiler, checksum freshness, content fingerprints,
exclusive takt-native-target): Takt lib7, Four lib7, Chat lib7 passed. Generator
recipes4, coordination2 and generated-controls3 passed, including fixture
freshness and explicit Candid/Wire separation. Four's seven-workflow test checks
unchanged effect counts; Chat tests retain authorization/dedup/retention checks.
A final Four rerun after moving the child serializer out of its frozen memory
module and root's small host-verifier build are recorded in the handoff.

Superseded Motoko Candid canonical-byte golden vectors were removed from Four's
current-format tests. Replacement checks decode/reencode new canonical Wire,
exclude transient Envelope fields, preserve parent-hash evidence and verify
arbitrary unit rejection. Actual canonical Wasm/raw-endpoint/IC heavy8
qualification belongs to the joint runtime lane; native checks do not claim it.

The heavy-source checkpoint above did not yet cover market-contracts,
market-token or the Takt probe. Their isolated follow-up is below. No new Chat
performance run or broad lifecycle suite was executed.

## Financial/probe follow-up

Continued independently from joint5938b760 in
`rrt/tmp/perf-round6/worktrees/takt-market-ic-wire`, leaving that heavy build's
source tree frozen. Private token wire DTOs now derive Serde rather than
CandidType. Their existing arbitrary-precision numeric values use private
adapters to the SDK's minimal-magnitude Wire Nat/Int representation, including
optional values. These are numeric field conversions, not Candid encode/decode
calls. Public `token/actor.rs` stays byte-exact; its Candid Deserialize visitors
are not replaced with binary-wire visitors. This avoids narrowing amounts or
changing public rejection behavior. Zero explicitly normalizes BigUint's[0]
into Wire's empty magnitude; arbitrary negative Int magnitude/sign also roundtrip.
Top-level balance/dispatch replies use the common SDK Wire Nat carrier, converted
to public numeric values by direct field conversion when needed.

Participant identities and local workflow transaction memos now encode with
Wire. Equivalent-account normalization, saved memo/time/expiry, original successful
block-ID replay and the action-only canonical Envelope exclusion remain intact.
Distribution/sweep graphs and JSON were not modified. The probe request/reply
bodies use Wire; its maximum saved Request.args is still exactly65,536 bytes,
now comprising a3-byte blob length and65,533 deterministic content bytes. The
IC harness's saved-byte assertion uses the common encoder. This synthetic probe
is not part of the heavy performance workload.

The first focused compile exposed pre-existing market example drift: its
workflow records lacked Native derives and library constructors still passed the
removed Storage parameter. Fixed only the owning market records/constructors and
callers to the current native Takt/Reactor/Rechain APIs. Business balance modules
retain their explicit stable storage; there is no legacy library placement
adapter or codec fallback. Existing bounded amount/payload/error types remain.

Focused native results: market-contracts2, market-token9 and probe1 passed. These
include full256-bit supply, oversized-amount rejection, replay after reopen,
consumed allowance replay, capacity, paid-prefix retry, distribution timing,
atomic sweeps, arbitrary Wire integer/signed/optional values, independent public
Candid decoding and the exact encoded maximum-request bound. `cargo check` for the updated
Takt IC harness and probe with all probe features also passed. Native execution
and test logs are `rrt/tmp/perf-round6/takt-market-native-check.log`; host/probe
feature compile evidence is `rrt/tmp/perf-round6/takt-market-host-check.log`.
No financial/probe PocketIC lifecycle or performance run is claimed here.
