# Rechain failure-path parity work

This work follows the behavior review in
[behavior-review/rechain.md](behavior-review/rechain.md). Successful workload
behavior, canonical bytes, replay identities, reducer ownership and physical
call accounting remain requirements. Each fix is separate from the already
qualified Chat artifact at production `87720019`. The wider optimization notes
are maintained in `motoko-rsx-optimization-notes.md` by the integration owner.

## Fatal errors after mutation

**Source fact:** Motoko `src/lib.mo` prepares every reducer, appends the block,
then invokes unit-returning commit callbacks and its synchronous listener.
`src/reader.mo` traps if the application acknowledges more blocks than supplied.
These failures abort the message. Expected business rejection remains before
mutation; an application Reader error may accompany an accepted prefix.

**Previous Rust difference:** dispatch and Reader application/cursor work could
return an ordinary outer `Result::Err` after mutations. A caller could catch
that error inside its root scope and return success, retaining a partial result.
Propagating every error to the generated root boundary happened to trap in the
existing applications, but the library boundary did not enforce the guarantee.

**Decision:** adopt the source's fatal boundary. Dispatch wraps only its mutation
phase in a fatal error boundary, including history, reducers, saved head,
certification scheduling and listener. Reader callback errors, over-acknowledgment
and post-callback cursor/hash write errors abort. Pure preparation and ordinary
business rejection are unchanged. There is no journal, compensation, new schema,
per-dispatch type hash or added admission check. The successful branches do the
same application/storage work; any instruction difference still requires matched
IC measurement.

**Why the Motoko idea is better here:** a caller cannot accidentally turn an
incomplete commit into a successful message by catching an ordinary error. The
IC already supplies atomic rollback, so a second transaction mechanism would
add complexity without providing the intended boundary.

**Native qualification passed:** all 35 Rechain behavior tests and the authority
compile-fail doc-test pass, plus both ledger native tests. Regressions deliberately try to catch
errors after an earlier reducer, after a listener and after Reader application
writes/over-acknowledgment. Their host snapshots simulate IC rollback; they do
not establish actual Wasm rollback. The ledger fixture and actual runner add
equivalent deliberately masked-error calls and assert unchanged history,
counter, projection and Reader cursor. The final actual IC run passed these
checks; its evidence and scope are recorded below.
Native logs are `rrt/tmp/perf-round1/rechain-fatal-native.log` and
`rrt/tmp/perf-round1/rechain-fatal-ledger-native.log`.

## Reader archive response classification

The Reader now classifies archive response validation separately from network
rejection, after the existing `join_all` has drained every launched request.
Wrong-chain, `UnknownChain` and invalid redirect metadata return from the poll
before its application consume callback. Network rejection is reported and
preserves useful blocks from the ledger and other archives. This adopts the
Motoko policy without adding canonical/schema checks or changing successful
request topology. Native tests cover wrong-chain and unknown-chain replies in
either order beside a valid prefix/sibling, and transport failure preserving
other blocks. All 37 Rechain tests plus the authority doc-test pass. The final
actual malformed-archive and held-handler suite passed all four cases, with
physical units retained until every launched request completed. Native log:
`rrt/tmp/perf-round1/rechain-reader-protocol-native.log`.

## Fleet operational failures

**Source fact:** Motoko attempts all startup archive upgrades and catches each
archive's cycle-maintenance failure inside its loop. Cleanup failure stops
cleanup, while certification and independent fleet work can continue.

**Rust change:** operational failures are now recorded by archive and work kind
in transient `Fleet` scheduling state, rebuilt from the saved archive registry
on startup. A failed upgrade is parked for explicit retry after its known
reply; the initial queue retains its principal across await and callback traps.
Status/deposit failures are recorded independently and the funding sweep visits
later archives. Successful unrelated work does not erase failed-work records.
Explicit retry after an active sweep finishes accelerates the same saved
destinations. A blocked transfer or
creation still suppresses cleanup, but independent upgrades/funding remain
eligible; pending transfer bytes and provisioning identity are unchanged.

**Why the source idea is better:** one operationally broken archive must not
starve otherwise healthy archives or certification. Separating this from strict
effect uncertainty preserves safety while restoring the source's liveness. All
39 Rechain tests and the authority doc-test pass, including targeted retry
identity/cadence and independent failure/success cases. The actual ledger runner
now denies one archive's controller access and checks another archive upgrades
and receives a low-balance top-up, then verifies explicit recovery. The final
actual IC run passed both independent progress and explicit recovery. Native log:
`rrt/tmp/perf-round1/rechain-fleet-native-final.log`.

**Cadence refinement:** source upgrades run at startup or an explicit
`upgrade_archives` call. Funding uses the source's configured cycle-maintenance
cadence. An initial Rust candidate added an automatic 1–60 second upgrade retry;
review identified that this would introduce management calls absent from the
source. The refinement parks upgrade failures until explicit
`retry_maintenance` (or startup reconstruction), and funding retries use the
already configured `ArchiveConfig.maintenance_nanos`. It adds no early automatic
retry deadline. All 39 native tests and the authority doc-test pass with the cadence regression; the log is
`rrt/tmp/perf-round1/rechain-fleet-cadence-native.log`. Financial replay and its
24-hour horizon are untouched.

`ArchiveManager.mo:150–172` also arms funding only while an archive exists and
rearms from sweep completion. Rust now starts that interval after its first
successful registration and rearms from the completed sweep's IC time. It does
not schedule empty-fleet polling or shorten an interval by time spent awaiting
management calls. Failure records reference the shared configured sweep rather
than introducing independent per-archive timer fields. The final 40 Rechain
tests, two authority doc-tests and both ledger tests with the protocol fixture
feature pass in `rrt/tmp/perf-round1/rechain-parity-final-native.log`.

**Actual IC fixture refinement:** a management deposit becomes observable before
the enclosing funding sweep necessarily finishes. An initial fixture restored
the failed archive and requested retry during that sweep; the upgrade failure
cleared, but the sweep's completion rearmed its ordinary configured interval,
leaving its earlier funding failure recorded. Motoko `maintain_cycles` also
returns immediately while funding is active (`ArchiveManager.mo:628–641`), so
the fixture now waits for physical idle before explicit maintenance recovery.
It uses the existing non-creation authority gate: with no creation pending,
`InFlight` refuses overlap and `NotPending` confirms the gate has opened without
clearing any state. The test does not introduce a queued or early retry policy.

The cycle-burn fixture still requests 1.5T cycles and requires an actual balance
below the 1T funding threshold. Its first assertion incorrectly expected exactly
1.5T to burn. The [IC system API specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
limits burning to liquid cycles after reserved and freezing amounts, and
returns the actual amount. The fixture now records that amount and pre-sweep
balance, requiring a positive burn no larger than requested. This changes the
fixture assertion, not the low-balance workload or its funding requirement.

## Explicit non-creation reconciliation

The Rust port intentionally preserves a durable unresolved-creation barrier;
the source factory path has no equivalent saved uncertainty flag. The Rust
choice is preferable for preserving effect identity when a creation outcome is
unknown. Its missing negative reconciliation path unnecessarily prevented a
trusted host from resolving a proven non-creation outcome.

The controller-only `rechain_reconcile_no_archive_created` endpoint now treats
its invocation as an explicit assertion backed by external evidence. It never
derives non-creation from an arbitrary call error. The shared controller rejects
while maintenance is physically live, then lends an unforgeable synchronous
authority to its owner-local callback. The callback rejects absent pending work
or any known principal; only `creating=true, created=None` may be cleared. Known
principals and pending transfer bytes are never reset by this operation.

All 40 native Rechain tests plus both compile-fail authority doc-tests pass.
The new test verifies the in-flight authority gate, explicit clear, refusal to
clear a known principal and preservation after reopening. The actual ledger
runner additionally checks controller authorization and deliberately retains a
known unresolved principal after rejection. The final IC run passed, observing
actual `InFlight` refusals during funding and the known-principal check, then
`KnownCanister` after physical work ended.
Native log: `rrt/tmp/perf-round1/rechain-noncreation-native.log`.

Typed chain construction and custom Reader decoding remain larger followups;
they are not silently classified as implemented by these failure-path fixes.


## Final actual IC qualification

The final fixture head is `6b4312cb`; the last production change is `0c9e038a`.
This lane uses SDK base `59e3bfa1`. One 441-file source snapshot remained unchanged
through the native runner build, fresh canonical archive/ledger/protocol builds
and both actual IC runs. Its SHA-256 is
`81eea43cc497c7b830fa54338cce9e2efc10bcb0abd48928d4df49d3c8d27b90`.
The recorded artifact hashes match the actual run inputs; each native runner's
embedded source hash matches its recorded source.

| Artifact | Bytes | SHA-256 |
|---|---:|---|
| Archive | 1,470,657 | `21f32249ae24fe1d35303a7917557173356a5353802be6e2ed2ecdf40742a861` |
| Ledger | 3,670,521 | `e661d24240a41bab4ec7945f2f98860a6e12e5a142ed0c8fc8abe7f03e4adb9b` |
| Reader protocol fixture | 2,728,207 | `a95d9b4e658d18866071dc8ca4b0412650456d92c3e14463c0ade5a4bf7fad91` |

The ledger run passed the original archive, canonical hash-chain, certification,
KEEP and typed Reader cases alongside the new checks:

- Deliberately caught dispatch/listener and Reader outer errors still trap;
  history, counter, projection and cursor roll back.
- A denied archive leaves an observable failure while another archive upgrades
  and receives a low-balance top-up. Once physical work ends, explicit retry
  clears the failed upgrade and funding diagnostics for their original target.
- Unauthorized negative reconciliation cannot change the pending flag. Trusted
  negative evidence clears only an unknown creation without a physical call.
  Both actual `InFlight` refusals and the later known-principal refusal preserve
  the exact known principal. That principal deliberately remains unresolved.

The separate two-subnet Reader suite passed wrong-chain, `UnknownChain`, ordinary
network rejection and valid-sibling cases. While one archive handler was held,
all four reserved callback units stayed owned and projection/cursor stayed zero.
After all launched calls completed, wrong/unknown-chain replies consumed zero;
network rejection preserved one valid block; the valid case consumed all three
and projected 6. Every case ended with zero physical callback units.

The fatal rollback probes are synchronous ingress calls. They do not establish
a separate fatal asynchronous-callback cleanup qualification. The held-handler
suite establishes the stated protocol-failure physical-drain behavior. The known
creation left unresolved is intentional; no complete ledger-maintenance drain
is claimed. This qualification also makes no throughput or later integrated SDK
claim. Matched workload performance remains the integration owner's gate.

Canonical build wall time was 139.736 seconds. Actual ledger and Reader protocol
stages were 4.645 and 6.802 seconds, including their server startup/shutdown and
excluding compilation. The native runner Cargo build reported 0.79 seconds.
Process timing used Linux start ticks and child reaping observed every 20 ms;
these are qualification timings, not throughput measurements.

Evidence: [audit](qualification/perf-round1-rechain-parity/audit.json),
[build/source receipt](qualification/perf-round1-rechain-parity/build-receipt.json),
[ledger results](qualification/perf-round1-rechain-parity/ledger-ic.json),
[Reader protocol results](qualification/perf-round1-rechain-parity/reader-protocol-ic.json),
[timings](qualification/perf-round1-rechain-parity/process-timings.json), and
[failed fixture attempts](qualification/perf-round1-rechain-parity/failed-attempts.json).
The same directory holds compressed native/build/IC logs, compact failed logs
and receipts, the qualification driver and a hash manifest. Native production
gates passed 40 Rechain tests, two authority compile-fail doctests and both ledger
tests. No failed fixture attempt is counted as a production qualification pass.

The later [dependency-origin audit](perf-round1-rechain-dependency-origin-audit.md)
found Store/derive metadata consistent with this lane's dedicated target and
unchanged SDK source. It also records a limit of this original qualification:
the fixed source snapshot does not by itself prove the content identity of
every cached compiled dependency. Cargo used mtime freshness, so complete
compiled-source attribution remains conditional pending the checksum-qualified
build process. The recorded actual Wasm behavior results are unchanged.
