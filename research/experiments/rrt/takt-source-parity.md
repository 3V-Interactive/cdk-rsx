# Takt callback and deadline parity repairs

2026-10-18. This lane starts at the tested cell-reuse candidate
`45deb0b39b53ec26fd1a121b98caa2280a6dabe5`. It does not include the separate
direct-payload-slot experiment. The application-visible behavior and guarantees
of the Motoko source are the contract; changing RSX internals or APIs is allowed
only while preserving that contract.

## Source comparison and current work

The read-only reference is `/srv/shared/code/takt/src/Engine.mo`.

| Boundary | Motoko behavior | Observed RSX defect | Repair |
| --- | --- | --- | --- |
| Event into a changed graph | `active` requires the installed version and Running status; `signal` rejects stale addresses before calling Await rules (lines 147, 1078–1089). | `signal` could invoke the new graph's event rules on an execution blocked as DefinitionChanged, including a Ready wait. | Check Running, installed version, saved graph fingerprint and exact address version before invoking rules. |
| Oversized decoded event | Return PayloadTooLarge before advancing the visit (line 1089). | `advance` could block StorageLimit while `signal` returned success; the coordinator then consumed the durable delivery. | Preflight the decoded data and return PayloadTooLarge without mutating the wait. |
| Timeout with an unresolved transport address | Record Timeout, release only the logical call, and block Unknown while preserving the original address for every safety class (lines 829–843). | A ReadOnly timeout could be consumed as an ordinary failure and terminate or catch while the external request remained unresolved. | Block whenever the task still owns an external address, including ReadOnly. |
| Deadline coinciding with an addressed completion | One indexed due entry precedes `externalReady` on every visit (`prepareStep`, lines 881–884). | The Rust driver drained an incoming completion before asking the engine to process a deadline. | Run one due entry inside the generated completion's existing root scope. Keep the queued target and dedup entry until a later visit actually consumes it. |

The deadline repair shares one bounded engine helper with `run_one`; the normal
interpreter path retains its existing memory-envelope read. A generated Host
completion returns whether it consumed the target. This is an infrastructure API
change, not an application workflow change. No transport is cancelled and no
replacement operation identity is allocated by a timeout.

## Native evidence

The focused regressions cover Ready and entered event waits before and after
Store reopen, rejected event admission without state/history changes, retained
coordinator mailbox bytes across rejection and recovery, ReadOnly timeout with
the exact persisted request/address/attempt, late negative versus positive or
authoritative evidence, and incoming FIFO/dedup across deadline-only visits.
The pinned native suite passed **52 tests** (4 unit/coordination/driver, 43 engine,
1 typed native migration, 2 native payload-sharing and 2 bounded/large payload
tests), with no warnings, using four build jobs and a separate worktree target.
Command: `source ver1/tools/env.sh; CARGO_TARGET_DIR="$PWD/rrt/tmp/target-native"
CARGO_BUILD_JOBS=4 cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-takt`.
The local transcript is `rrt/tmp/takt-correctness-native.log`.

## Actual IC evidence

All **16 actual IC checks passed**: the existing thirteen lifecycle checks plus
ReadOnly timeout retaining the exact request/address, unresolved-address KEEP,
and late settlement through the original address. The fixture delays a real
Reactor ReadOnly reply beyond its task deadline, checks its saved
address/key/attempt/bytes and logical accounting, performs a same-version KEEP,
then releases the late reply. The existing typed u64-to-u128 migration, graph
blocking/restoration, incompatible-root rollback and handler callback cleanup
checks remain passing.

Core commit `89e40564` and fixture/runner `649566c6` were built with the pinned
compiler into four fresh canonical Wasm64 artifacts. All 320 hashed input files
remained unchanged for the build; source fingerprint
`180b852b67584100355f1351ed993776b0b0c0abaacce4638eb08bca397ec80e`.
The updated native runner's source SHA-256 is
`d89e95d3c8ed2fc8a0a57464b04509bfd461cbece0ff34b66c9a1f24e3274a28`;
the result records its executable hash and the exact PocketIC server hash.

Preserved evidence:

- [Actual result](qualification/takt-source-parity-ic.json).
- [Four-artifact source/build receipt](qualification/takt-source-parity-build-receipt.json).
- [Complete hashed source snapshot](qualification/takt-source-parity-source.json.gz).

The local artifacts remain in `rrt/tmp/takt-correctness-ic`; build and run logs
are `rrt/tmp/takt-correctness-ic-{build,run}.log`. This qualifies the selected
source's lifecycle paths, not throughput or complete Motoko API/inspection parity.
The new event admission and deadline/completion FIFO edge cases are native
regressions; the actual IC fixture validates the compiled generated driver and
the delayed addressed-reply lifecycle.

## Remaining coverage limits

Source review during the guarded IC build found additional follow-ups. They are
not included in the frozen four-repair IC source:

- `checks/tests/event-addresses.test.mjs` expects Missing for an earlier loop
  visit. Rust's existing signal regression expects StaleKey because
  `locate_entry` collapses namespace/version/visit failures. Match the source's
  ordered distinctions: wrong namespace/version is StaleKey, missing execution,
  node or visit is Missing, wrong producer is InvalidEvent, and an authorized
  Ready Await returns Pending. The same missing-visit distinction also applies
  to Motoko's explicit resolve and retry APIs (Engine.mo 1095–1135).
  **Repaired after that IC freeze:** one shared visit lookup now preserves these
  distinctions; the signal path checks the pure source rule before its phase,
  and resolve/retry preserve their source phase/key check order. The obsolete
  StaleKey expectation for missing visits was replaced rather than retained as
  compatibility. Native regressions cover both Ready and entered event waits,
  conflicting invalid fields, and removed/advanced visits.
- Motoko `receiveExternal` (Engine.mo 695–715) validates its active exact target,
  reads a completed typed result, then retires that mailbox/address even if
  `capture` rejects an ordinary late negative reply. Rust `receive_reactor`
  currently retires only accepted evidence. It can leave a completed transport
  pinned after a correctly rejected late negative. A repair must gate status,
  definition and exact address before decoding/retiring, and retain the blocked
  uncertainty; cleanup cannot manufacture an outcome or retire stale work.
  **Repaired in the later mailbox follow-up:** addressed completion validates
  Running status, version/fingerprint and the exact task key/attempt/address
  before decoding. It retires a completed mailbox even when an ordinary late
  negative is rejected, preserving the blocked Timeout and uncertainty. The
  existing node/input supplies decoding directly, avoiding a redundant Request
  cell load and another receive lookup.

Motoko authoritative `resolve` also preflights both payload/error byte bounds
before mutation (Engine.mo 1095–1105;
`checks/tests/storage-bounds.test.mjs`). Rust used the asynchronous callback
capture path, which intentionally blocks StorageLimit for oversized callback
evidence, and therefore mutated a rejected explicit resolution. **Repaired
after the IC freeze:** explicit oversized Ok/Err now returns PayloadTooLarge
without changing the saved failure, phase, payload or history. A native
regression checks both bounds and successful later resolution across reopen.

The post-freeze public-error/bounds suite passed **54 native tests** with no
warnings; transcript `rrt/tmp/takt-public-errors-native.log`. The selected IC
packet remains the separately identified 52-test four-repair source, not these
later additions.

The mailbox follow-up passed **56 native tests**, with no warnings, including a
new two-peer Reactor fixture. Actual request/response batches produce mailboxes;
all three safety classes receive late ordinary rejection, success and
authoritative rejection. Stale visits and DefinitionChanged graphs neither
decode nor retire the mailbox; exact pending addresses survive reopen/recovery.
Rejected negative evidence leaves the timeout blocked but removes the completed
address, and explicit reconciliation remains required. A separate two-request
case proves authoritative resolution leaves the other mailbox and response
alive.

`resolve_reactor` now takes the key and outcome and derives the saved address,
matching the source operator API. It no longer accepts an arbitrary caller
address that could fence unrelated work. No compatibility alias remains; there
were no application callers. Transcript: `rrt/tmp/takt-mailbox-native.log`.
These post-freeze fixes have portable native transport coverage, not a new
four-artifact IC qualification claim.

These four repairs do not establish complete Motoko feature parity. The original
Fourcans API suite still has six rich trace/history/inspection assertions whose
features have not been fully ported. Observations must come from real retained
engine state; reconstructing fake historical records is not an acceptable port.
The original 1M instruction-budget assertion also fails for Motoko and must not
be presented as an RSX-only regression. Actual IC lifecycle qualification and
matched throughput remain separate evidence.

The direct-slot experiment `ac7ab1eeb038e77f9ead6b7083200442d5a775c5` remains
isolated. Its reduced aggregate capacity for huge fixed-inline custom Native
slots is an unresolved observable/API tradeoff, not an accepted performance
optimization. The SDK typed-pool experiment may preserve the full payload bound
while avoiding per-payload resources; adoption waits for independent ownership
and churn qualification.
