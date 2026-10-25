# Reactor performance candidates, 2026-10-18

The first candidate replaces broad transport dirtiness with kind-specific
publication from the transport's maintained transient indexes. Receive changes
publish Receive, queueing publishes Send, and publication/fanout publishes Publish;
fanout separately queues its outgoing event. No driver callback opens a Store
scope from inside an application scope. Actual Control work and due Control
deadlines still defer Interactive inline work.

Shared callback capacity changes set one transient invalidation flag. The next
readiness publication or reconciliation marks capacity subscribers once. An
authoritative publication clears its own dirty state after marking the other
subscribers. Inline execution conservatively defers when capacity has changed
and an unresolved subscriber could publish higher-priority work. Acquisitions
and releases keep the same weights, limits and lifetime ownership.

The readiness part follows the previously isolated, qualified experiment in
[transport-readiness-followup.md](transport-readiness-followup.md). Its previous
native/PocketIC results describe that historical candidate, not the additional
capacity change here. No throughput claim follows from the native tests. The
integration gate is the complete incoming-batch → handlers → workflow → reducers
→ blocks workload, including deferred future polls and every callback entry;
moving work outside a receive-body timer does not count as an improvement.

Qualification for this branch is recorded below as checks complete. Matching
whole-workload IC measurements and actual updated-artifact lifecycle tests remain
required before a performance conclusion.

Readiness/capacity native qualification: the pinned compiler ran
`cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-reactor --all-features`
with a separate target directory and four build jobs. All 26 unit tests, one
opaque-parent lifecycle integration test and two compile-fail doctests passed.
This includes the three scoped transport-readiness cases and a capacity test
covering coalesced invalidation, authoritative owner publication and permit
release. The integrated phase-one actual IC qualification is recorded below;
later launch and payload changes have independent gates.

The unchanged Reactor fixture was built from integrated phase-one commit
`308b0a800c145347b33ae7666900fdaf8f745c6e` in a separate detached checkout.
Both canonical wasm64 revisions passed Candid validation and the actual
four-peer/three-application-subnet PocketIC suite: independent sibling callback
permits after another callback traps, a 1,899,000-byte payload, 1,024-frame batches,
newer-reader and blocked-inbox KEEP, failed-contact backoff KEEP and a truly
never-sent outbox KEEP. Every peer finished with zero incoming, outgoing,
active-call and callback-unit backlog. This fixture makes no throughput claim.

The v1/v2 artifacts were 2,049,638 and 2,048,867 bytes. The 322-file source
fingerprint stayed unchanged across both builds and execution; the artifact
hashes matched the actual runner's input hashes. The existing native PocketIC
runner was reused, with its embedded source hash checked against the frozen
runner source and its binary hash recorded. See the
[build receipt](qualification/perf-round1-reactor-phase1-build-receipt.json),
[IC results](qualification/perf-round1-reactor-phase1-ic-results.json) and
[audit](qualification/perf-round1-reactor-phase1-audit.json). Compressed build
and execution logs accompany these records. These results qualify the frozen
integrated phase one, which includes the first Reactor candidate; they do not
qualify the later Step or payload candidate.

The second candidate restores the source's physical-launch rotation boundary.
`Driver` and `WorkDriver` return an explicit `Step` carrying authoritative
readiness and whether a physical operation was launched. Synchronous work keeps
its 32-command batch; a launched command republishes immediately, allowing the
next equal-priority driver to compete for the remaining permits. Reactor Send
and Takt native/handler launches report this boundary. Takt coordinated requests
remain synchronous queue admissions. Takt also reuses the readiness returned by
its host's completed command instead of opening an extra root scope to read the
same state before any spawned future has polled.

This does not change Rust's first-poll execution boundary: queued future polling
can still happen in the launching IC execution after the scheduler's synchronous
loop. Complete-entry measurements must include that work. The regression test
uses two typed launch drivers with three operations each, checks alternating
launch order, and verifies that all six weighted permits remain held until
physical completion. Existing synchronous batching tests remain separate.

Launch-rotation native qualification used the pinned compiler and the same
isolated four-job target for Reactor and Takt together: all 28 Reactor tests,
47 Takt tests and two Reactor compile-fail doctests passed. This does not compile
the Wasm-only driver expansions or the remaining Rechain consumers; their
interface adaptations and actual Wasm integration are separate gates.

The third candidate shares immutable native byte slots during publication fanout.
The outbox attaches the publication's saved origin and body before the recipient
is removed; the last publication can then retire while pending outbox frames
retain the same resources. Normal request/notification queueing uses the same
sequence and ownership path. Persisted layouts, bytes, identities and ACK-prefix
rules are unchanged. Outbound Candid serialization borrows the already-loaded
origin, route, body and reply values from the owned exchange, replacing the
previous deep-cloned DTO. The public receive DTO and Nat/Int wire widths remain
unchanged.

All 30 Reactor native tests and two compile-fail doctests pass for this candidate.
The added ownership test uses a 65,537-byte body and 257-byte operation identity,
checks that fanout does not allocate more payload resources, reconstructs during
partial fanout, deletes the publication, partially acknowledges, reconstructs,
fails a contact, reconstructs again and verifies exact retry bytes plus final
resource reclamation. The wire test checks exact Candid type equality and every
payload case, including maximal finite IDs, optional expiry, non-ASCII routes,
large borrowed bodies and byte-identical re-encoding through the receive DTO.

The extended actual IC fixture adds rollback after shared-byte attachment,
partial-fanout KEEP, lost and late acknowledgements, held physical permits and
event-result consumption with a 131,073-byte shared body and 257-byte origin.
The updated artifact pair passed these cases and all original adversarial cases
on four canisters across three application subnets. The partial-fanout case uses
same-revision KEEP; the original newer-reader test separately covers a changed
binary. Fault injection is installed after KEEP while the failed peer is stopped,
so transient test state is not incorrectly assumed to survive startup. The
independent sibling's late ACK retains its two physical callback units while the
other callback traps. All event results match exact bytes and are consumed; all
four canisters finish with zero incoming, outgoing, active-call and callback-unit
backlog.

The native runner was freshly rebuilt. Both canonical wasm64 revisions are
2,166,993 bytes, with distinct hashes and validated Candid metadata. All 322
canister build inputs remained unchanged across both builds and execution; the
fresh runner's embedded source hash and actual Wasm input hashes matched the
receipts. See the
[payload build receipt](qualification/perf-round1-reactor-payload-build-receipt.json),
[IC results](qualification/perf-round1-reactor-payload-ic-results.json) and
[audit](qualification/perf-round1-reactor-payload-audit.json), plus compressed
build/execution logs. This qualifies Reactor commit `357cc3f9`, including
production payload commit `93be0ce1`, on SDK base `59e3bfa1`; it does not qualify
a later combined SDK/Takt/Rechain integration. The complete workload benchmark
remains the performance gate. No throughput improvement is claimed from these
behavior and lifecycle fixtures.
