# Rechain behavior review: Motoko source versus RSX

Reviewed 2026-10-18. **Code inspection only. No builds, tests, benchmarks or
production edits were performed for this review.** Every finding below is an
inference from the cited code, not a newly reproduced failure. Earlier test
results do not establish the untested edge cases described here.

Source roots used below:

- **MO**: `/srv/shared/code/rechain/src/`.
- **TAKT**: `/srv/shared/code/takt/`.
- **RS**: `/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-rechain/src/`.
- **APP**: `/srv/shared/code/icrustmem/rrt/examples/market-token/src/`.
- **SDK**: `/srv/shared/code/icrustmem/ver1/crates/`.

The review covers dispatch ordering, chain identity, replay, canonical blocks,
archive acknowledgements/maintenance, bounded pruning and Reader recovery. The
token participant is used to inspect account normalization and dispatch wiring;
this is not a complete review of all token/NFT business rules. Existing staged
experiments were not applied or modified.

## Actionable findings

| Priority | Finding | Classification | Confidence |
|---|---|---|---|
| P1 | A second Rust chain marker can use an existing ID with a different action type | Missing construction-time guarantee | High |
| P1 | One archive upgrade or funding failure blocks unrelated fleet maintenance | Likely liveness regression | High |
| P2 | Failed archive creation can leave a durable state that the advertised retry cannot resolve | Incomplete recovery interface; conservative policy partly intentional | High about code path, conditional on the failure outcome |
| P2 | Wrong-chain archive responses do not discard the Reader poll | Likely protocol-handling regression | High |
| P2 | Post-mutation errors are ordinary return values unless propagated to the root trap boundary | Conditional API safety gap | High; requires caller mishandling an outer error |
| P2 | Typed Reader does not accept the source's application payload decoder | Missing source capability | High |

### 1. A chain marker is not a uniquely bound chain capability

**Motoko:** `MO/lib.mo:125–153` records transient bindings and traps when another
typed `Chain` binds the same ID. `MO/lib.mo:213–220` constructs that binding with
its encoder and reducer list. `MO/lib.mo:224–229` binds one listener, rejects a
second listener, and forbids listeners on unrecorded chains.

**Rust:** `RS/lib.rs:28–40` exposes an open `Chain` trait with an ID and action
type. `RS/memory/v1.rs:122–140` checks the IDs present in the constructor's
configuration list, but does not tie the resulting runtime to those marker
types. `RS/lib.rs:197–208` accepts any implementing marker and uses only its ID;
the reducers and listener are supplied on each dispatch.

**Divergence condition:** configure marker `A` with ID 0, then implement marker
`B` with ID 0 and a different action type and dispatch `B` without adding it to
the configuration list. The configuration uniqueness check is never asked to
validate `B`. Both action schemas can be encoded into the same chain. Existing
typed readers may then fail on a valid canonical block with the unexpected
schema. A caller can also accidentally omit/change the listener on a dispatch,
or invoke a listener for an unrecorded chain (`RS/lib.rs:290`).

This is not a claim that the current applications have duplicate markers.
It is a missing protection against composition mistakes that the Motoko
construction pattern catches. Prefer a construction-time typed binding/catalog
capability that also binds reducers/listeners. Do not introduce per-dispatch
schema hashing or runtime type discovery.

**Related replay caveat, deliberately not promoted to a separate proven
regression:** `MO/reducers/idempotency/lib.mo:47–60` checks the declared replay
chain when constructing the reducer. Rust checks the saved chain only in
`RS/idempotency/mod.rs:177–182`, after duplicate lookup at `109–112`. A miswired
replay memory can therefore return another chain's duplicate block before that
check. However, Motoko also cannot detect passing an already-bound chain-0
reducer callback into an unrelated chain-1 composition. Furthermore,
`TAKT/examples/fourcans/fungible_token/rechain/lib.mo:38–50` intentionally reuses
the replay reducer for metadata-free pruning on maintenance chain 1, as does
`APP/ledger/mod.rs:213–235`. The fix must preserve that authorized pruning
composition; a blanket same-chain check for every metadata-free commit would
break valid behavior.

### 2. One archive's failure stops the entire fleet

**Motoko:** `MO/internal/ArchiveManager.mo:425–438` attempts every archive upgrade,
collects a failure and restores scheduling. Startup catches that aggregate
failure at `643–649`. Cycle maintenance catches failures inside the per-archive
loop and continues to the next destination (`633–641`). The source does stop
and require recovery for some cleanup failures (`610–621`); this finding is
specifically about unrelated upgrade/funding work.

**Rust:** `RS/ic.rs:295–305` processes the front upgrade and returns on failure
without removing it. `RS/ic.rs:348–365` returns on the first failed archive
status/deposit call. `RS/ic.rs:418–420` sets one controller-wide `blocked` flag
for either error, and `189–218` suppresses all further archive work while it is
set. Certification remains separately runnable.

**Divergence condition:** one old archive rejects an upgrade or its status
request fails. Later archives are not upgraded/funded, and otherwise-valid
cleanup cannot continue. An unfunded healthy archive may eventually become
unavailable because a different archive failed. `retry_maintenance` clears the
flag (`173–183`), but a persistent failure at the front immediately blocks the
fleet again.

Keep pending transfer identity strict, but isolate operational failure by work
kind/archive, continue independent work, and retain an explicit failed-work
record/backoff. This does not require retrying an uncertain business effect or
discarding any archive data.

### 3. Archive creation has an incomplete recovery path

**Motoko:** creation at `MO/internal/ArchiveManager.mo:442–458` registers the
destination only after the factory completes. Failures return through cleanup
(`610–625`); no persisted `creating` flag permanently blocks the next explicit
attempt. This source path has its own uncertainty limitations and is not proof
that blindly retrying an uncertain creation is safe.

**Rust:** `RS/transfer.rs:371–382` persists `creating = true` before the management
call. `RS/ic.rs:239–261` leaves it true for every create error. A later attempt
with no saved principal stops at `227–232`. `retry_maintenance` only clears a
transient blocked flag (`175–183`). The persisted flag is cleared only after a
known principal has installed and registered (`RS/transfer.rs:384–397`).

**Divergence condition:** creation fails with no canister ID recorded. This can
be an uncertain outcome, where stopping is correct, or a definite non-creation
failure, where the same barrier unnecessarily prevents recovery. The current
API exposes `archive_created` for a reconciled positive result, but has no
explicit, authorized negative reconciliation/reset operation. Repeated retries
or an ordinary KEEP upgrade cannot clear this persisted state.

Preserving uncertainty is intentional and good. Complete the protocol by
distinguishing known non-creation from unknown outcome and providing explicit
reconciliation for both outcomes. Do not fix this by automatically allocating a
replacement on every error.

### 4. Reader treats an invalid chain response as an ordinary transport failure

**Motoko:** `MO/reader.mo:103–115` classifies wrong-chain and `UnknownChain`
responses as invalid. During parallel archive reads, either sets `discard`
(`179–195`); every launched request is drained, then the whole poll returns
before application callbacks. An ordinary network rejection is handled
separately at `190–193`, allowing a useful prefix from other responses.

**Rust:** `RS/reader/driver.rs:106–115` identifies the same invalid responses,
but `253–269` combines response validation with transport errors using
`and_then`. Both only call `host.error`. Only an invalid redirect sets the
discarding error at `256–273`. The accumulated blocks can still reach
`host.consume` at `288–298`.

**Divergence condition:** one archive returns the wrong chain/`UnknownChain`
while the ledger or another archive provides a valid contiguous prefix. Rust
may apply and acknowledge that prefix; Motoko aborts this poll. Accepted blocks
still pass canonical/parent validation, so this is not evidence of arbitrary
cross-chain block acceptance. It is a concrete change to the source's fail-closed
response policy. Keep transport and protocol errors distinct while still
draining all outstanding requests before releasing permits.

### 5. Fatal dispatch/apply failures can be swallowed after mutation

**Motoko:** commits and notifications return unit. After preparation and append,
commit failure must trap the message (`MO/lib.mo:233–263`). Invalid Reader
acknowledgements explicitly trap after the application callback
(`MO/reader.mo:236–247`).

**Rust:** `RS/reducer.rs:27–30` documents that commit failures must abort, but
represents them as a `Result`. `RS/lib.rs:252–273` appends before executing these
fallible commits, and saves the chain head only at `274–281`. The listener also
returns a `Result` at `290`. `RS/reader/mod.rs:149–153` similarly returns an
ordinary error after an application callback over-acknowledges or fails.

The standard happy path is safe: `SDK/cdk-rsx-macros/src/root.rs:192–200`
passes an unhandled outer error to `SDK/cdk-rsx/src/wasm.rs:104–107`, which traps
and lets the IC roll back. Store scopes do not provide a local transaction:
`SDK/cdk-rsx-store/src/binding.rs:218–230` explicitly finalizes even when the
domain callback returns an error.

**Divergence condition:** application code catches/maps a returned outer error
inside `root::with` and then returns `Ok`. A commit error can leave the appended
block/earlier reducer changes while the durable chain head was not advanced;
a listener error can leave a completed block whose dispatch looked unsuccessful;
Reader application writes can survive with an unchanged cursor. This is an API
footgun requiring incorrect error handling, not a demonstrated failure of the
current examples or of IC rollback.

Make post-mutation invariant errors unconditionally fatal at the library
boundary, while keeping ordinary business rejection as the inner result before
mutation. Do not add a rollback journal. Separately, see the Reactor review for
the concrete oversized-notification path: a bounded publication can fail after
Rechain commits, forcing the correctly propagated root scope to trap and reject
the business operation. That finding is owned by the Reactor report.

### 6. The typed Reader cannot project old canonical action schemas

**Motoko:** the Reader receives `decodePayload : Blob -> A`
(`MO/reader.mo:38–48`) and uses it only after validating the complete contiguous
prefix (`197–236`). Applications can decode historical schemas and project them
into their current callback type without changing permanent bytes.

**Rust:** `RS/reader/typed.rs:30–37` takes only the timestamp extractor.
`71–90` hardcodes the standard decoder for one concrete `T`.

**Divergence condition:** an application's permanent chain contains an earlier
action schema that needs explicit translation rather than Candid subtyping.
The typed Reader reports `InvalidPayload` and does not progress. The raw Reader
can be used to handwrite this projection, so storage/transport need no second
implementation; the clean typed composition API is incomplete. Add an optional
immutable application decoder above the existing verified-prefix layer. Keep
canonical validation before it, and decode the entire proposed prefix before
calling application code.

## Invariants that appear preserved in the reviewed code

These are code comparisons, not claims of exhaustive validation.

| Invariant | Motoko references | Rust references / assessment |
|---|---|---|
| Prepare every reducer before mutation; business rejection prevents new blocks | `MO/lib.mo:233–249` | `RS/lib.rs:208–245`; tuple preparation `RS/reducer.rs:46–51`. Purity still depends on owner-local reducer implementations, not an adversarial capability proof. |
| Replay precedes changed balance/ownership validation | `MO/reducers/idempotency/lib.mo:39–43`; token reducer order `TAKT/examples/fourcans/fungible_token/rechain/lib.mo:30–35` | `RS/idempotency/mod.rs:214–225`; `APP/ledger/mod.rs:204–209`. |
| Age before duplicate; duplicate before admission expiry; strict 24-hour window | `MO/reducers/idempotency/lib.mo:97–143` | `RS/idempotency/mod.rs:101–155`. `expireAt` does not shorten retained duplicate evidence. |
| Replay fingerprint excludes changing receipt time and frames caller/metadata/identity bytes | `MO/reducers/idempotency/Fingerprint.mo:10–43` | `RS/idempotency/mod.rs:37–58`; same field order, option tags, length framing and big-endian integers. Exact identity bytes remain the adapter's responsibility. |
| Equivalent default accounts share replay identity | `TAKT/examples/fourcans/shared/Accounts.mo:22–33`; `TAKT/examples/fourcans/fungible_token/rechain/reducers/idempotency/lib.mo:12–36` | `APP/ledger/mod.rs:100–143,187–202`; missing and all-zero 32-byte subaccounts normalize to the same account. |
| Participant duplicate normalizes to original success block | Token `TAKT/examples/fourcans/fungible_token/rechain/lib.mo:65–72` | `APP/ledger/mod.rs:266–284`; no second dispatch on `DuplicateOf`. |
| Bounded expiry pruning only in commit; capacity counts reclaimable expired entries | `MO/reducers/idempotency/lib.mo:64–95,145–162` | `RS/idempotency/mod.rs:131–155,177–207`; at most 1,000 records per dispatch, no eviction of live replay evidence. |
| Cleanup uses Control priority, finite 1–60 second backoff, demand scheduling | `TAKT/src/adapters/RechainCleanup.mo:17–45` | `RS/cleanup.rs:33–58,93–110`; transient deadline hint avoids reentrant reads and unnecessary dirty scheduling. Owner callbacks must still actually use private unrecorded dispatch. |
| Exact canonical block hash and payload bytes | `MO/Block.mo:17–55` | `RS/block.rs:13–42`; `rc`, parent-presence byte, parent hash and original canonical payload. Native payload handles do not alter the hash input. |
| Archive source retained until exact acknowledged prefix is validated | `MO/internal/ArchiveManager.mo:532–584` | `RS/transfer.rs:229–249,257–337`; source identity, chain, count, range and destination total checked before pruning; pending request reused. Physical allocation accounting differs intentionally. |
| Exact archive retries and full request validation before storing a new block prefix | `MO/internal/archive.mo:29–82` | `RS/archive/mod.rs:143–213,224–256`; overlapping bytes must match, parent chain validated, only admitted prefix appended. This review did not re-run the prior archive retry tests. |
| Reader rejects conflicting IDs, gaps, invalid canonical bytes and wrong parents | `MO/reader.mo:197–233` | `RS/reader/mod.rs:59–118`; typed `VerifiedBatch` also protects source/chain/cursor/hash staleness at apply. |
| Reader commits only acknowledged prefix, including prefix with application error | `MO/reader.mo:236–250` | `RS/reader/mod.rs:129–161`; normal macro integration `RS/reader/driver.rs:420–432`. Fatal acknowledgement handling caveat above. |
| Reader KEEP retains cursor/hash/source, resets transient observations and rediscovers redirects | `MO/memory/reader/v2.mo:7–19`; `MO/reader.mo:53–73` | `RS/reader/memory/v1.rs:5–10`; `RS/reader/typed.rs:30–44`; `RS/reader/driver.rs:69–92`. Source identity is part of opaque memory and is not rebound from new caller options. |
| Superseded Reader polls cannot apply and must retain physical permits until requests drain | `MO/reader.mo:177–195,255–273` | `RS/reader/driver.rs:240–250,304–320,334–357`; `join_all` drains the launched calls before stale-generation exit. |
| Deferred certification publishes durable tips again after startup/KEEP | `MO/internal/TipCertification.mo:120–147,186–189` | `RS/certification.rs:115–152`; `RS/ic.rs:102–120,137–145`. Same load-score/deferred-publication scheme, reconstructed from durable tips. |

## Intentional differences and review limits

- The Rust runtime and archive use native retained collections with logical
  payload/record caps (`RS/memory/v1.rs:20–36`), whereas Motoko shares stable
  regions and physical page/heap-cache budgets (`MO/lib.mo:78–95`). They do not
  currently have equivalent maximum history capacity or aggregate admission
  accounting. `RS/wire.rs:262–295` intentionally reports the caps Rust actually
  enforces rather than inventing the old physical settings. This is a design
  choice to document, not evidence of byte corruption.
- Runtime offsets, counters and timestamps are bounded `u64`; public block
  range counters adapt to Candid `Nat` (`RS/wire.rs:109–116`). Motoko internally
  uses `Nat`/`Int` (`MO/types.mo:7,31`). The port rejects or clamps values outside
  the supported range. It is not an unbounded-integer-equivalent implementation.
- The native archive wire protocol is deliberately different from the source
  internal append protocol (`MO/types.mo:80–94` versus `RS/archive/mod.rs:13–40`).
  Public `get_blocks`/canonical blocks are adapted separately. This review does
  not assert mixed Motoko/Rust archive-fleet interoperability.
- Source reconstruction can update settings and validates changed recording
  mode at binding (`MO/lib.mo:136–151`), and replay capacity is a reconstructed
  option (`MO/reducers/idempotency/lib.mo:61`). Rust persists these options in
  private memory constructed at install (`RS/memory/v1.rs:168–175`;
  `RS/idempotency/memory/v1.rs:15–35`). There is no equivalent public reconfigure
  operation in the inspected runtime. Changing constructor constants alone must
  not be described as changing an existing installation's limits; explicit
  library-owned configuration/migration support is still needed if desired.
- No claim is made that arbitrary application reducers are pure or owner-local
  merely because they implement `Prepare`: the convention and concrete service
  boundaries remain important. The private `CommitToken` prevents ordinary
  callers from manufacturing dispatch authority (`RS/reducer.rs:4–17`), but it
  does not stop a reducer implementation from exposing a separate unsafe business
  method. This is similar to the source's architectural convention boundary.
- Takt rich trace/history gaps, Reactor publication bounds and scheduling
  performance have separate owners/reports. They were not reimplemented or
  measured here.

Recommended follow-up order: bind chain identity and callbacks once; isolate
archive failure/reconciliation states; correct Reader protocol error handling;
make post-mutation errors uncatchably fatal at the owning boundary; finish the
typed payload decoder hook. Each should later receive focused regression cases,
but this review intentionally ran none.
