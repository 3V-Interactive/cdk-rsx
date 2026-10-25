# Coordinated admission parity: complete heavy16 results

The standalone Wire correction `1703534d` reduces complete instructions in both
families. Persistent RRT also completes sooner. HRRT needs an additional normal
publication round and has a higher maximum latency. Both independent audits pass.
This qualifies the component on the prior Wire controls; it does not qualify its
composition with subsequent Candid main `6b8b0723` or claim additive gains.

| Whole workload | Persistent RRT | Heap HRRT |
|---|---:|---:|
| Complete instructions, before → after | 534,809,567,869 → 527,220,295,683 | 185,574,923,298 → 183,243,578,605 |
| Instruction change | −1.41906% | −1.25628% |
| Ordinary cycles | −1.50246% | −1.00902% |
| Primary + normal tail rounds | 85 + 1 → 80 + 1 | 54 + 0 → 54 + 1 |
| p50 / p95 / maximum latency | 32.4 / 44.4 / 47.4 → 30.6 / 40.8 / 45.6 s | 6.0 / 16.2 / 24.0 → 6.0 / 15.6 / 24.6 s |
| Physical batches | 2,558 → 2,337 | 2,291 → 2,226 |
| Logical Wasm growth | 594,542,592 → 609,222,656 B | 254,869,504 → 254,279,680 B |

RRT's growth increases by 14 MiB. HRRT's complete duration increases by 600 ms,
and its maximum admission-to-completion latency increases by 600 ms; its median
is unchanged. Each candidate's ordinary and observer placement matches exactly.
Growth is post-tail logical Wasm allocation, not RSS or live payload. Direct
Store retired-resource backlog was not observed or forced to zero.
Ordinary Wasm sizes increase from 5,292,445 to 5,352,542 bytes for RRT and from
2,634,349 to 2,679,477 bytes for HRRT.

The measured Motoko source `b7d42910:src/Engine.mo:578–587` saves a new coordinated
request and starts it synchronously if logical capacity exists and its older
coordinated FIFO is empty. Both Rust ports previously queued every such request.
The correction shares `start_call` between FIFO and immediate admission, publishing
request/key/attempt/deadline before Reactor enqueues the exact bytes and attaches
its response address. It takes no Takt physical permit and does not toggle queued
lane preference. Native calls, older FIFO work and exhausted logical capacity
keep the deferred path. No timer, wire or saved-layout change is included.

Each driver registers its exact error mapper, opaque Reactor service and weak
completion wake once. RRT reprojects through current Access without reopening a
root or keeping a memory loan. Synchronous send failures enter only the current
admission-ready queue, including its remaining inline budget. Registration errors
remove only the attempted wake's binding. The private safe type erasure is
transient composition; no persisted type registry is introduced. HRRT's owned
error type now has a `'static` bound.

Native gates pass 51 HRRT and 75 RRT checks, including nine new tests per family
for immediate publication, FIFO, both logical limits, physical/lane accounting,
mapper equivalence, unresolved timeout identity, maintenance priority, synchronous
inline continuation and failed/duplicate startup. Four complete locked/offline
native/Wasm metadata checks pass. Fresh interfaces, content/checksum compilation,
source guards and unchanged-original-body observer proofs pass. The first
private-access compile failure and a pre-Cargo missing sparse config are retained.
No new broad suite or actual upgrade matrix was run for this unchanged layout.

Each actual arm completes 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 endpoint operations, 27,600 blocks and 360,000 wire items. All 1,024
canonical checks and sixteen final tips at 1,724 pass; traps and protocol tails
are zero. Independent audits include every returning entry, callback and the
normal publication tail. RRT closes 3,060 SDK and 185 timer callback pairs; HRRT
closes 2,226 SDK and 829 timer pairs.

The initial queue correction is visible: first-two-round backlog rises from 13
to 1,721 in both Rust families. Their initial visits/blocks remain 1,750/16,
whereas Motoko has 5,920/40 then 11,840/80. First `sentBatches` publication remains
round 3; first processed endpoints remain RRT round 4 and HRRT round 5. The
remaining admission-priority difference is separate. These counters still do not
prove a Rust-only timer delay: Motoko publishes its send counter in a different
async stage, and saved per-round first-receive/acceptance entries are unavailable.

The [compact receipt](qualification/coordinated-admission-2026-10-19/receipt.json)
contains candidate raw results, source/build/native proofs and both unchanged IC
audits. Qualified controls and artifact binaries are reused by path and hash.
Implementation is `1703534d`, following the source-only correction `0f6f82bd`;
[the source note](coordinated-admission-boundary-2026-10-19.md) records the timer
and admission evidence. The region experiment, rejected HRRT cached-wake patch,
borrowed receive and new Candid composition are absent from this measurement.
