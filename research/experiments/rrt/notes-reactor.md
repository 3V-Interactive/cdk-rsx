# RSX friction found while porting Reactor

- **Endpoint envelope blocker (fixed):** the original SDK imposed 128 KiB,
  while source Reactor supports 1.9 MB batches. Its additional decoding-work and
  type-table caps also rejected valid large ordinary values. The SDK now follows
  upstream envelope defaults, retaining the skipped-data quota and codec
  allocation scope. The IC applies context-specific transport limits. Actual
  PocketIC passed 1.9 MB cross-subnet request/reply, 3 MB same-subnet request with
  small reply, 2.9 MB query response, and over-limit rejection. Reactor's own
  portable 1.9 MB batching policy remains independent of those SDK defaults.
- **Persistent arrays:** `[Lane;3]` required FixedCodec while derived Persistent
  Lane did not implement it. Three named fields with a private index adapter
  preserve the three fixed lanes without handwritten codecs.
- **Persistent enum ergonomics:** named variant fields are currently rejected by
  Persistent. Explicit frozen payload structs in single tuple variants work and
  preserve the complete recursive signature. No SDK change was made for this.
- **Principal ordering:** Rust Principal Ord is length-first; Motoko compares raw
  bytes. Private persistent PeerKey plus Address/IncomingKey Ord keeps source
  cursor behavior, verified for empty/leading-zero/29-byte principals. This is a
  library port distinction, not an SDK corruption bug.
- **Map key limit:** topics are currently limited to512 bytes, a documented
  initial API restriction. Accepted transport payloads still retain full wire
  size and no accepted work is evicted.
- **Scope reentry:** source inline scheduler samples driver readiness freely.
  Rust root scopes cannot be reopened recursively. Inline uses known published
  readiness and yields only when higher-priority-capable drivers are uncertain.
  WorkDriver and Lease<WorkPriority> statically exclude Control, avoiding needless
  deferral on Takt's own dirty Interactive work. Three priority counters/deadline
  heads replace scanning registrations. Full pump reconciliation still runs after
  the outer scope; Lease.publish supplies readiness without another read.
- **Async sibling cancellation:** protected spawn tasks share method cancellation.
  Independent peer exchanges use migratory tasks; otherwise one callback trap
  can prematurely release a still-live sibling call's permit. Source review by
  the IC research lane established the issue. Actual PocketIC qualification held
  one peer callback open while another callback trapped; the live peer retained
  its two permit units until its own callback returned.
- **Schema transparency correction:** the first draft stored whole frame Candid
  in Blob. Replaced with typed frozen SavedOrigin/SavedPayload. The current native version
  stores frame slots inline and byte fields as compact small-inline/native-owned
  resources. Root signatures cover structure and child ABIs; no internal Candid
  pass or Cell-per-frame resource is needed.

This lane also contributed native Deque, HistoryRing and AppendLog primitives
with typed owning handles and scoped projections. Their mutation hooks use the
shared Store ownership machinery; reference-free variants do not allocate edge
buffers. All neighboring source repositories were read-only. Temporary logs/build products remain ignored; verification levels are
tracked in reactor.md.

The public Reactor `MemoryHandle` now has an explicit native layout and Retained
derive while preserving its private ModuleRef. Its parent-native-Map test passes:
create a child, queue a large exact payload, move and alias its opaque handle,
reopen and recover its transient runtime, remove one alias, then detach the final
alias and reclaim all child resources. A stale service cannot revive the retired
child. This uses the ordinary root/Bindings pattern and exposes no private memory.

Typed Endpoint codecs use the public SDK tuple encode/decode helpers, which keep
Candid scratch allocations in the codec arena. The wire bytes are unchanged;
there is no extra parsing or canonicalization pass.

Completion deposition now shares the inbox's immutable saved bytes instead of
lifting and saving a second copy. The completion acquires ownership before a
wake or inbox removal; requests and notifications retain their routed owned-value
path. Authentication, route/kind checks, duplicates, fences and public result
types are unchanged. The [full qualification](reactor-saved-completion-2026-10-19.md)
covers native resource identity, real-wire 1.8 MB replies, post-scope trap rollback,
retry, compatible KEEP and single consumption. Full Four8/Four16 instructions
fall about 2.2%; Chat is effectively unchanged. The short Four screen took one
more round, while full Four8 improved and full Four16 stayed level; retain these
different scheduling results rather than claiming a universal throughput gain.

The selected body layout now keeps up to 256 bytes inline, while route and
operation fields retain their 32-byte policy. Wide incoming/completion/publication
records use IndirectMap's compact index and private slots. Larger payloads keep
the native-byte fallback and unchanged admission/delivery behavior. The
[combined report](final-compact-body-qualification-2026-10-19.md) records full
workloads and actual KEEP/rejection/rollback checks, including a 198-byte partial
publication and recipient completion across upgrades. Focused small and larger
payload regressions remain in the body-policy research; inline capacity is a
workload tradeoff, not a new payload limit.

The first offline KEEP test had a false readiness assumption: a nonempty outbox
with zero active calls can mean "not sent yet," not "failed contact finished."
Waiting for an actual failure-counter increment and advancing the saved retry
clock made the intended failed-contact case pass. A separate fixture suppresses
only the first wake to test a truly unsent outbox across KEEP. This is recorded as
a test-harness correction, not a Reactor timer fix.

## Financial application follow-up

Before the native-retained conversion, the token participant and both unchanged
generated workflows compiled together and passed nine host tests (five reducer/
replay and four workflow cases). This is historical encoded-layout evidence.
The full composed root still triggers Rust's finite SHA const-evaluation progress
warnings. Its recorded build took 7m20s including the shared Cargo lock and common
dependency rebuilds; that elapsed value must not be attributed entirely to root
signature hashing. This is developer-experience friction to profile separately,
not a reason to move the contract checks into runtime.

The original financial diagnostics require the complete source Scheduler.Stats.
Our current snapshot exposes only drivers, ready work, callback units, permits,
turns, steps and instruction yields; controller state is exposed separately.
Inline counters, timer-arm counts, empty turns, current budget and saved deadline
must be exposed from actual maintained state before claiming full diagnostic wire
parity. Missing counters must not be filled with fabricated zeros.

A later source audit found a financial application adapter mismatch before its
IC qualification: Takt's `adapters/RechainCleanup.mo` assigns due pruning Control
priority and backs off known dispatch rejection from 1 second to 60 seconds. The
initial token helper used Maintenance and treated a known rejection as a fatal
private-dispatch error. The source 17-test ledger remains unqualified; the nine
native tests only covered successful cleanup. A single reusable Rechain cleanup
adapter with source priority/backoff and native regressions is now integrated in
Rechain, replacing the Fourcans copy; staged token/NFT applications use it too. Real Store failures
remain fatal; business rejection alone causes backoff. This correction does not
change the already archived stable/retained baseline or claim a performance gain.

## Financial native continuation

Native BoundedNat passed five Store integration tests plus its invalid-bound
compile-fail doctest. It preserves 256-bit values and the larger workflow bound,
with actual magnitudes up to32 bytes inline and larger payloads tracked through
native ownership. The numeric contract is distinct from arbitrary bytes.
Financial reducer/application conversion remains staged; the exact source-test
and publication gates are in `financial-native-integration.md`. Earlier actual
Reactor artifacts remain unchanged and are not qualification of the new financial
actors. Shared cleanup was handed to the Rechain lane and integrated there.

### Native financial staging: contract compile threshold

The full staged token actor reaches `Persistent` evaluation for generic Takt
`Memory<D,E>` and hits `long_running_const_eval`. Both library and test builds
fail there, after domain type errors were resolved. Do not present the old nine
encoded-layout tests as native qualification; keep the SDK compile gate visible.
No shared source or application lint allowance was changed while canonical
benchmark guards are active.

The staged native token ledger independently passes all five participant tests;
the four workflow cases remain behind the whole-actor const-evaluation gate. The
shared Cleanup adapter is qualified separately, so no local timer copy is needed.
