# Reactor behavior review: Motoko and RSX

Code-only review, 2026-10-18. No builds, tests, benchmarks or production edits were performed for this review. References describe the working-tree sources at review time, including uncommitted port work; they do not assert that every current file is in a previously measured Wasm. The Motoko sources are `/srv/shared/code/reactor`, with the installed `core@2.6.2` Timer facade and the local compiler in `/srv/shared/code/motoko_experiments/motoko_sha`. The Rust sources are `rrt/crates/cdk-rsx-reactor`, the shared Takt Runtime, and `ver1`'s executor/timers.

The transport preserves its central delivery model: persist before acknowledging, retain exact queued bytes and sequence identities, authenticate completion deposits, retry without inventing replacement effects, and leave newer-reader messages durable but unscheduled. The principal differences found here are scheduling and allocation behavior, plus one owed-output retention restriction that conflicts with the original contract. This report cannot assign any fraction of observed benchmark cost to these differences.

## Findings to prioritize

| Finding | Classification | Confidence | Consequence |
|---|---|---|---|
| Rust first-polls spawned transport/handler futures after its scheduler loop, in the same IC message; Motoko ordinary local `async` uses another message | Intentional runtime adaptation with a budget gap to assess | High for code paths; no measured message counts | Encoding, call setup and arbitrary handler first-poll work can accumulate after the last scheduler budget check |
| Rust allows up to 32 physical launch steps before rotating a driver; source rotates after one launch | Likely scheduling parity bug | High | A sender or workflow driver can reserve several permits before equal-priority drivers get a turn |
| Production transport changes dirty all three Control-capable drivers | Conservative scoped-access adaptation, unnecessarily broad | High | Inline Interactive work yields even when the actual change is only Interactive or a future retry |
| Owed reply/publication bodies above 1,900,000 bytes cannot be saved | Likely correctness/liveness regression | High | A reply or post-commit notification can trap and roll back the enclosing business message rather than remain queued for repair |
| Fanout recreates immutable payload storage; outbound wire conversion clones already loaded bytes | Avoidable representation/copying overhead | High | Work and allocations scale with payload size and recipients beyond the source's sharing model |
| Wake requests arm Timer0 before determining whether work is actually ready | Scheduling overhead opportunity | High | Empty timer turns are possible after changes/removals or future-only work |
| Shared capacity changes and logical replies invalidate more drivers than source | Reconciliation overhead opportunity | High | More repeated readiness work; cost scales with drivers, not all executions |

The already staged cached-readiness experiment is **not production**. It addresses the third row, not the whole table. The Takt execution-order issue is covered by [the Takt/app review](takt-and-apps.md); it must not be conflated with Reactor's driver queue or with the independent launch-rotation difference.

## Zero-delay timers and async boundaries

### A zero delay requests a future wake in both implementations

Motoko's `arm` reconciles readiness and deadlines before arming, suppresses a new immediate timer while a serial continuation is active, and calls `Timer.setTimer(#nanoseconds 0, async job)` only when there is runnable work. The job verifies a generation ticket, clears the registration, then `await* pump()`. Its deadline callback either pumps or defers to an existing immediate wake. See [Scheduler.mo:238](/srv/shared/code/reactor/src/Scheduler.mo:238), especially lines 245–275. Local paths are also reproduced in the reference index below.

Rust's `request_wake` likewise coalesces an existing immediate timer and suppresses it while `pumping` or `continuing`; it registers `Duration::ZERO`, then the future clears the registration and awaits `pump` (`ic.rs:107–117`). `arm` keeps a single future deadline (`ic.rs:118–142`). Neither implementation's zero-delay registration runs a Reactor driver synchronously at registration time.

It is incorrect to contrast a direct Motoko global-timer pump with an additional Rust self-call:

1. The Motoko facade is `reactor/.mops/core@2.6.2/src/Timer.mo:80–82`, forwarding to primitive `setTimer`.
2. The compiler's `src/lowering/desugar.ml:948–954` invokes `@timer_helper` from the default timer hook. The helper itself is an ordinary `async ()` function (`src/prelude/internals.mo:520`); it gathers at most ten expired jobs, updates the global timer, then invokes each async thunk (`internals.mo:527–608`).
3. Local ordinary async lowers to `SelfCallE` (`src/ir_passes/async.ml:292–313`). An `async*` computation instead lowers to a directly invoked continuation (`async.ml:315–326`). The Reactor timer thunk is ordinary async, with `await* pump` inside it (`Scheduler.mo:250–254`). This compiler path implies an async helper message and an async job message; it is a code-derived boundary model, not a newly observed trace of a particular artifact.
4. Rust's `canister_global_timer` scans due timers and issues the internal `timer_executor` self-call (`ver1/crates/cdk-rsx-timers/src/global_timer.rs:29–78,141–188`). That method retrieves the task and spawns its protected future (`timer_executor.rs:28–80`). The executor polls it after the wrapper closure (`cdk-rsx-executor/src/machinery.rs:99–108,225–274`).

Therefore the existence of Rust's timer self-call does not, by itself, demonstrate an extra Rust message relative to the checked Motoko implementation. The two timer implementations do have different batching limits and scaffolding: the Motoko helper gathers ten jobs; Rust has a separate global allowance of 250 in-flight timer calls and a timer-dispatch instruction heuristic (`global_timer.rs:42–57,91–101`). These are timer-library limits, not Reactor's callback budget. Reactor normally has one immediate and one deadline registration, so the difference only becomes relevant with other timers or concurrent timer invocations. No claim of identical cycle or instruction cost follows.

### Continued work already uses serial self-calls in both

The original `pump` runs one turn, then, while it exhausted its budget with work remaining, executes `await async { ... runTurn() }`. It catches rejection, clears `continuing`, and rearms (`Scheduler.mo:327–344`). Rust runs one turn, then awaits the guarded `reactor_turn` self-call while the returned wake plan still has immediate work (`ic.rs:144–177`). The controller reset releases the continuation flag and reconciles/rearms on exit (`ic.rs:183–202`).

These are serial continuations rather than an ever-growing chain of new controllers. Under ordinary execution, Rust's scheduler returns immediate work when it stopped at its budget; it otherwise drains available drivers (`scheduler.rs:345–387`). The implementations express the return condition differently—source computes `ready && counter >= budget`, Rust returns `WakePlan.immediate`—but no extra normal continuation was established just from that distinction.

### F1: same-message async tail is outside the Rust scheduler's soft budget

**Source:** `Transport.mo:423–451` prepares a batch and invokes `ignore exchange(...)`; `exchange` is ordinary async (`Transport.mo:377`), with the remote send at line 387. Consequently the actual exchange body is deferred through the local-async compiler path above. Source Scheduler explicitly documents that async launches/replies obtain separate host contexts (`Scheduler.mo:388–389`).

**Port:** `ic.rs:239–269` prepares the exchange synchronously, then uses `spawn_migratory`. Spawning only enqueues the future (`machinery.rs:389–412`). `poll_all` subsequently polls queued futures until the wake queues are empty (`machinery.rs:225–274`). The first poll clones the network DTO and constructs/encodes the Candid call before its first await (`ic.rs:247–258`). That work occurs in the same complete IC message after the scheduler's current task yields/finishes. Takt's native and arbitrary-handler driver has the same broad pattern; see the separate Takt review.

The scheduler checks the **absolute current-message** instruction counter, not a counter reset at its own entry (`ic.rs:148–155`, `scheduler.rs:354,369–375`). This correctly includes work already spent before the loop. It cannot include future polls that have not happened yet. A turn can therefore spend its soft allowance on preparation and then execute several queued encoding/launch prefixes. A callback can similarly wake more migratory tasks before its wrapper finishes.

**Trigger:** multiple launches prepared during a full turn, or expensive first-poll handler work.

**Consequence:** an aggregate post-loop instruction tail. The IC still meters it and enforces its actual message limit; the Reactor soft budget does not preempt that tail. Neither source nor port can preempt one arbitrary synchronous handler. Source also has encoding costs outside its scheduler loop, but normally in the exchange's separate message, so simply assigning both to “outside the timer” misses the relevant difference.

There is also a submission-order distinction: a full first Rust pump poll reaches its `reactor_turn` await before the executor polls its queued migratory exchange futures (`ic.rs:168–174`; `machinery.rs:225–274`). Source schedules the local exchange async calls during launch (`Transport.mo:447`), before the pump schedules its next continuation (`Scheduler.mo:338`). These are source-code call-submission orders, not a claim about replica execution order or measured latency.

**Classification:** deliberate adaptation to Rust futures, with a concrete budgeting boundary that needs profiling and an explicit policy. High confidence in placement; size, frequency and any hard-limit risk require measurements. It is not evidence that Rust needs additional self-calls by default.

The existing `ControllerTurn` phase encloses `scheduler.run`; `WireEncode`/`WireDecode` are separate phases (`profile.rs:34–44`, `ic.rs:148–155,249–264`). Root entry/body/exit are partitions of a root scope; Router, FrameRead, SchedulerReconcile and other nested phases overlap enclosing phases. Do not add all phase totals. A complete-message counter is required to account for runtime wrappers, deferred polls, call/reply framing and work after the final scoped probe. The independent [async runtime review](async-runtime.md) expands this boundary.

### F2: physical launches lost their one-launch rotation boundary

**Source:** one driver may execute up to 32 synchronous steps, but `#Launch` or `#Prepare` returning a launch exits that batch immediately (`Scheduler.mo:300–308`). The scheduler executes that one launch and republishes the driver (`Scheduler.mo:316–320`). Transport registers as a launcher (`Transport.mo:511–513`), and shared Takt Runtime uses the prepared-driver path (`takt/src/Runtime.mo:228` onward).

**Port:** all `Driver::step` results use the same 32-step loop (`scheduler.rs:369–382`), with no launch/done distinction. A Send step prepares an exchange and queues a migratory future (`ic.rs:239–269`), then returns readiness. The same driver may repeat while its priority and capacity remain eligible.

**Trigger:** multiple ready peers or workflow effects alongside another equal-priority driver, with multiple permits available.

**Consequence:** one driver can reserve several physical slots before the other driver runs. This changes fairness and which messages are available when a batch is formed. The global callback limit and Control reserve still apply, so this is not an unbounded-launch claim. It also increases the number of first polls potentially accumulated for F1.

**Classification:** likely port parity bug, high confidence. Preserve efficient batching of synchronous commands; the lost distinction is physical launch versus synchronous work, not a recommendation to make every command its own turn.

### F3: broad dirty publication suppresses otherwise eligible inline execution

**Source:** queueing into an empty, non-in-flight lane refreshes only the sender (`Transport.mo:156–171`); ingress refreshes only the receiver (`Transport.mo:303`); publication refreshes its Events driver (`Events.mo:25,48–54`). Source inline execution flushes actual readiness and yields only to an actually higher-priority driver (`Scheduler.mo:373–386`).

**Port:** `Runtime::changed()` marks every transport lease (`transport.rs:111–118`). All three are registered as general Control-capable drivers (`ic.rs:58–66`). Because inline code is inside an active Store scope, it correctly cannot reopen root-backed driver scopes; it conservatively yields on any dirty higher-capable driver, due higher-capable deadline, or known higher-priority readiness (`scheduler.rs:400–449`, especially 423–428).

**Trigger:** an Interactive transport enqueue dirties Receive/Send/Publish, or a Control-capable sender is changed to a future backoff with no immediate Control work.

**Consequence:** an Interactive inline prefix may be deferred to the pump even though the actual runnable change would not outrank it. This is avoidable over-invalidation rather than evidence that scoped access itself requires timer deferral.

**Classification:** scoped-access safety is intentional; all-kind invalidation is unnecessarily broad. High confidence. The isolated candidate under `rrt/tmp/transport-readiness-experiment` uses kind-specific leases and publishes maintained transient readiness. Production still has the `Vec<Lease>`/all-kind loop cited above. That candidate does not change launch rotation, async boundaries, owed-output bounds, payload sharing or general timer cancellation. Its historical qualification is separate evidence and no new benchmark claim is made here.

### F4: some wake requests can create unnecessary empty turns

**Source:** `Lease.changed` only marks dirty; `refresh` then reconciles and arms (`Scheduler.mo:346–356`). `arm` checks actual highest readiness before setting Timer0 (`Scheduler.mo:238–256`).

**Port:** `Lease.changed`, `Lease.publish` and removal invoke the wake callback immediately (`scheduler.rs:509–543`), and `request_wake` tests only controller flags/existing timer, not readiness (`ic.rs:107–117`). A published empty state or future-only retry can therefore arm an immediate timer whose eventual run finds no work and installs the real future deadline. Coalescing bounds it to one pending immediate registration per controller; it is not one timer per changed frame.

Rust also cancels a timer by removing its task only (`cdk-rsx-timers/src/lib.rs:197–199`), leaving its heap entry and possibly an earlier IC global timer armed (`state.rs:96–115`). The future global-timer callback skips the absent task (`global_timer.rs:89`). Motoko removes its tree node and explicitly disables the global timer when the tree becomes empty (`internals.mo:648–670`). Both can retain a stale earlier global wake when other timers remain; Rust additionally retains one when the final timer is canceled.

**Consequence:** unnecessary timer-dispatch or empty pump messages are possible. Do not call a canceled Rust task a stale-work execution bug: `timer_executor` checks the generational task ID again, so cancellation after dispatch but before executor entry makes it a no-op (`timer_executor.rs:52–68,139–142`). The source's explicit callback tickets and Rust's task-table lookup are different protections.

**Classification:** optimization opportunity, high confidence in possible paths; incidence and cost unknown.

## Delivery, uncertainty, bounds and payload ownership

### F5: retaining an owed oversized output is not equivalent

Source retains a reply or committed publication even if it cannot fit the configured transport batch. It explicitly retries an oversized first frame alone and leaves it for repair (`Transport.mo:435–438`). Publication itself detaches the subscriber bucket and saves the supplied Blob without a size rejection (`Events.mo:45–54`). This does **not** mean an oversized message can be successfully delivered: the receiver's own batch admission can reject it. The guarantee is that the owed output remains represented without rejecting the business commit merely because of delivery backlog or size.

The port hardcodes all saved byte fields to `ByteSlot<1_900_000, false>` (`memory/v1.rs:188–189`). `save_bytes` calls that bounded constructor (`transport.rs:481–484`), whose input check returns `Error::Bounds` (`ver1/crates/cdk-rsx-store/src/retained/dynamic.rs:490–493`). This affects owed outputs, not only locally admitted requests:

- A handler executes at `transport.rs:1014–1031`; its reply is then queued at 1033–1045, and `save_frame` saves the response bytes at 505–511.
- Publication saves the body after selecting/detaching the topic bucket (`transport.rs:1351–1369`). Rechain commits reducers and saves its chain before calling its fallible listener (`cdk-rsx-rechain/src/lib.rs:273–290`). The source listener is expressly nontrapping and returns unit (`rechain/src/lib.mo:224–225,259–263`).

The ordinary adapter traps a Store failure (`ic.rs:35–36`), so the IC rolls back the entire affected message. A >1,900,000-byte owed reply can repeatedly roll back processing of its inbox entry. A subscribed post-commit publication of that size can roll back its business dispatch. This is not silently lost committed money—rollback preserves message atomicity—but it violates the intended liveness and “delivery must not reject a business block” behavior. A caller that catches Store errors without trapping would be even less suitable: the Store does not supply a second transaction rollback layer.

**Classification:** likely guarantee regression, high confidence. Keep public request admission limits; do not apply the same bound blindly to retention of already owed output. Physical memory exhaustion exists in both systems and is a separate limitation.

### F6: immutable payload sharing was lost on hot paths

Source publication stores a Blob reference, and each fanout step passes that same payload into a frame (`Events.mo:53,61`; `Transport.mo:156–163`). The outgoing batch stores saved frame references (`Transport.mo:433–441`). Ordinary Candid serialization still has a cost, but there is no explicit per-recipient payload reconstruction in these paths.

The Rust port lifts a publication's bytes into an owned `Vec` on each recipient (`transport.rs:1392–1393`), then re-saves them through `queue → save_frame → save_bytes` (`1394–1404`, `584–590`, `519–527`). For larger-than-inline bytes this creates distinct native payload storage per recipient. On send, `read_frame` loads the saved payload into owned vectors (`transport.rs:214–258`), and `wire::network::Batch::from(&Batch)` clones the body, route and origin again (`wire.rs:295–337`) before Candid encoding (`ic.rs:249–257`).

**Trigger:** fanout with multiple subscribers or payload-heavy batch sends/retries.

**Consequence:** avoidable copying/allocation proportional to payload bytes and recipients. Exact logical bytes remain preserved. This is a transport representation opportunity, not a reason to change Map algorithms or remove ownership tracking. A native immutable payload handle can be shared by several owned frames; typed/borrowed wire serialization can avoid the second DTO copy. Those are proposals, not changes made in this review.

**Classification:** high-confidence overhead difference; quantitative importance remains unknown.

### Deliberate finite representation differences

Core `reactor_receive` wire DTOs retain Motoko `Nat`/`Int` labels and types (`wire.rs:174–226`), then perform checked conversion to internal u64 sequence/address IDs, u32 reader versions and u64 timestamps (`wire.rs:228–290`). Negative expiry timestamps map to zero, which is already expired for ordinary IC time. Values outside the positive supported range are rejected as Version. Source uses arbitrary-width `Nat`/`Int`. These are explicit finite representation limits, not silent wraparound; they should be part of the public compatibility profile.

The public Rust `Address` itself derives Candid with `id: u64` (`memory/v1.rs:66–72`). Directly embedding that type in a custom cross-language payload yields `nat64`, not source `nat`; the core batch wire and the Takt coordination WireAddress adapter convert explicitly. Developers must not mistake internal DTO convenience for arbitrary Motoko wire equivalence.

Topics are fixed to 512 bytes (`memory/v1.rs:142–161`) whereas source `Events.subscribe/publish` accepts Blob keys (`Events.mo:29–54`). This is another finite profile choice. Publication checks the topic bound before seeing whether subscribers exist (`transport.rs:1351–1355`), so a larger topic also returns a Store error on an otherwise empty publication. Unlike the exact-byte body bound, the acceptable application topic profile needs an explicit decision; this report does not assert that current examples exceed it.

Batch limits themselves match source: at most 1024 items, configurable byte bound at most 1,900,000, positive retry settings and call timeout at most 300 seconds (`Transport.mo:74–77`; `memory/v1.rs:48–63`). They are not maximum durable backlog counts.

## Semantics that remain aligned

| Behavior | Source code | Rust code | Assessment |
|---|---|---|---|
| Authentication precedes durable batch acceptance; at most one segment per priority | `Transport.mo:265–276` | `transport.rs:848–875` | Preserved for the supported wire profile. Runtime sender is the IC caller; `Origin.caller` is provenance, not peer authentication. |
| ACK means a prefix was stored, not effects completed | `Transport.mo:280–304` | `transport.rs:881–934` | Both accept only the next sequence, stop on gaps/budget, suppress duplicates, and cap ACK at the last offered sequence without rewinding the durable cursor. |
| Sender retires only acknowledged sent prefixes | `Transport.mo:397–413` | `transport.rs:1249–1291` | Both validate ACK range against the stored previous ACK and sent batch. Rust's Deque prefix removal is equivalent because enqueue is ordered and one exchange per peer is active. |
| Exact identity/bytes survive transport retries | `Transport.mo:156–175,377–451` | `transport.rs:565–602,1124–1314` | Frames remain until ACK; retries build batches from saved frames, not a newly admitted request. Rejection/timeout is not authorization for a replacement financial effect. |
| Failed contact and no-progress lane replies back off separately | `Transport.mo:389–413` | `transport.rs:1245–1297,1414–1420` | A network/call failure delays the peer; a response resets contact backoff but a lane with no accepted progress retains lane backoff. Delay grows by about 1.5× to the cap. |
| Newer-reader entries are durable but unscheduled | `Transport.mo:291,494–506` | `transport.rs:447–463,908–917` | No decoder or business handler is invoked for the incompatible saved reader generation. Startup reconstructs eligibility with the new reader. Explicitly Blocked entries require resume, not automatic replay. |
| Completion is matched to producer, kind and optional route | `Transport.mo:225–263` | `transport.rs:800–838` | Fencing consumes an eventual matching completion; it does not authorize a replacement effect. An unmatched or second completion blocks instead of overwriting the mailbox. |
| Requests/notifications cannot use reserved Control business lane | `Transport.mo:317–362` | `transport.rs:970–1060`, `typed.rs:85–89` | Rust additionally excludes Control from public WorkPriority at compile time; raw incoming Control requests are blocked. |
| Handler effect, response enqueue and inbox removal are synchronous | `Transport.mo:317–362` | `transport.rs:937–1119` | No await crosses a Store view. The IC atomic message is the rollback boundary. Later/Blocked must have no effects in both APIs; neither statically proves arbitrary handler purity. |
| A publication captures its current recipients before fanout | `Events.mo:45–63` | `transport.rs:1351–1411` | Later subscribe/unsubscribe cannot alter that captured set; each fanout step removes a recipient only after queueing. Subject to the output bound in F5. |
| Backlog has no admission quota or eviction-to-make-room policy | `Transport.mo:156–171`, `Events.mo:48–54` | `transport.rs:565–602,1351–1411` | No explicit frame-count eviction found. Finite store/memory capacity and the extra saved-body bound remain real constraints. |
| Startup rebuilds transient indexes, not replacement durable identities | `Transport.mo:78–80,494–514` | `transport.rs:408–479`, `ic.rs:38–68` | Both reject binding with active physical callbacks, increment owner epoch and restore queue/deadline indexes from durable state. Unsent queues and retry queues use their saved sequence/bytes. |

Reader compatibility is a protocol convention, separate from Store schema compatibility. Keeping a frame does not make its application payload decodable by old code. Both rely on the saved required-reader generation and compatible typed wire evolution, rather than runtime structural comparison of each message.

## Shared Runtime, permits and failure boundaries

Both systems share a Reactor scheduler across Takt workflows. Native workflow operations reserve two callback units and have independent logical and physical call counts (`takt/src/Runtime.mo:113–116,198–219`; `cdk-rsx-takt/src/runtime.rs:107–117,154–187`). A logical reply releases logical capacity; it does not release the physical handler's lease. Coordinated durable Reactor requests consume the Takt logical slot, with physical capacity owned by Reactor transport instead. This prevents timeout from pretending the underlying effect was canceled.

The two-unit weight is a launch policy, not an automatic count of arbitrary nested calls in a user-supplied future. Additional parallel raw IC calls still need a declared/shared budget. Timer executor and serial continuation self-calls are also outside the scheduler's permit ledger. Source and port reserve Control capacity rather than introspecting every IC callback. See source `Scheduler.mo:391–405` and Rust `scheduler.rs:457–485,561–587`.

### F7: shared invalidation performs more work than the original

Source permit acquisition/release sets a coalesced `capacityDirty` bit, and the next flush marks capacity-sensitive drivers once (`Scheduler.mo:198–209,395–404`). Rust materializes a vector of capacity driver IDs and marks them on each acquire/release (`scheduler.rs:475–480,572–575`). Marks are themselves coalesced, but the registry walk and temporary vector recur.

Source Takt `replied` notifies other drivers only when the logical limit reopens (`takt/src/Runtime.mo:208–213`). Rust calls `changed_all` on every logical reply (`runtime.rs:174–180`, helper 75–79). This is valid conservative invalidation but more work. Combined with generic wake behavior it can also request an unnecessary immediate timer outside a running pump.

**Trigger:** many physical launches/completions or logical replies across several registered workflows. **Consequence:** redundant work proportional to driver count; not a scan over executions. **Classification:** performance opportunity, high confidence, no measured percentage.

Rust transport exchanges use migratory tasks and an owned `ExchangeGuard`; normal completion calls `finish`, and cleanup drops the guard to record failed contact and release that exchange (`ic.rs:242–290`). This avoids binding all exchanges to one protected parent task. Source uses its async exchange's `finally` to remove in-flight state and release the permit (`Transport.mo:417–421`). Callback traps and whole-message traps are different boundaries; a synchronous trap rolls back that message, while a later cleanup can mark a failed physical attempt and schedule durable retry. The independent async-runtime review covers executor cancellation details. No new execution test was performed here.

Upgrade reconstruction is startup work. The port's `recover` short-circuits after initialization (`transport.rs:408–412`), and normal scheduling uses maintained transient indexes. It does not re-scan every durable frame on each canister call. Binding a live runtime over physical calls is rejected in both implementations; a root upgrade cannot safely bypass that condition just because Wasm memory is retained.

## What the counters do and do not establish

`scheduler.ready` is a **sum of driver backlog**, not a count of scheduler tickets or immediately executable operations. Source sums `driver.backlog()` for queued entries (`Scheduler.mo:231–236`); Rust sums cached `Readiness.backlog` for queued entries (`scheduler.rs:490–499`). A workflow driver can publish thousands of pending executions while owning one scheduler entry. Driver notifications coalesce (`scheduler.rs:138–147`); stale queue tickets are compacted once they exceed roughly twice the driver count plus eight (`scheduler.rs:210–215`). This audit found no basis for treating a large `ready` aggregate as an O(pending-executions) Reactor queue scan.

Rust `steps` increments after each successful pump step, while inline work increments the source's separate `inlineSteps`; the current Rust public Stats omits inline counters, immediate/deadline arm counts, empty turns and actual timer deadline (`scheduler.rs:490–505` versus `Scheduler.mo:411–416`). The controller exposes actual booleans (`ic.rs:84–101`), which can establish that a wake/controller is active, but cannot recreate missing counters. Fewer visible steps do not prove fewer graph operations without matching these definitions.

Both budget checks sample Counter0 before a bounded step. Neither guarantees a step will finish below the soft budget, and both have reconciliation/arming work after the last check. The port additionally has F1's deferred same-message future work. Interpret “instruction yield” as the scheduler observed its soft budget exhausted with work available, not as the IC charging a penalty or a measurement of the whole endpoint.

## Follow-up order suggested by the code

1. Keep complete-message, scheduler-body, and deferred-future measurements distinct. Attribute wrapper/encode/poll/finish work without summing overlapping phases or counting elapsed time across awaits as instructions.
2. Restore the source distinction between synchronous batching and a physical launch boundary; separately assess Takt's local-ready versus remote-launch ordering with its owner.
3. Evaluate selective cached readiness and cheaper shared invalidation. Preserve scoped-access safety and genuine Control priority; do not restore root reentry to avoid a timer.
4. Remove the owed-output retention mismatch while retaining public request admission policy. Preserve exact bytes and sequence when an output needs administrative repair.
5. Preserve native immutable byte sharing across publications/outgoing frames, and avoid cloning already owned DTO bytes solely to bridge the Motoko wire types.
6. Optimize Timer0 only from the actual runtime boundary model. The source already uses async self-calls; removing a needed isolation boundary without equivalent cleanup behavior is not justified by the presence of a Rust timer self-call.

No recommendation here has been applied. Prior isolated experiments and benchmark rows remain separately identified; this audit is evidence about code behavior and likely mechanisms, not a new performance result.

## Reference roots

Line references above use these exact files:

- Motoko Reactor: `/srv/shared/code/reactor/src/{Scheduler.mo,Transport.mo,Events.mo}`.
- Motoko shared Runtime: `/srv/shared/code/takt/src/Runtime.mo`.
- Motoko Rechain: `/srv/shared/code/rechain/src/lib.mo`.
- Motoko timer facade: `/srv/shared/code/reactor/.mops/core@2.6.2/src/Timer.mo`.
- Motoko compiler: `/srv/shared/code/motoko_experiments/motoko_sha/src/{prelude/internals.mo,lowering/desugar.ml,ir_passes/async.ml,pipeline/pipeline.ml}`.
- Rust Reactor: `/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-reactor/src/{scheduler.rs,ic.rs,transport.rs,wire.rs,typed.rs,profile.rs,memory/v1.rs}`.
- Rust Takt Runtime: `/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/runtime.rs`.
- Rust Rechain: `/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-rechain/src/lib.rs`.
- Rust executor: `/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-executor/src/machinery.rs`.
- Rust timers: `/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-timers/src/{lib.rs,state.rs,global_timer.rs,timer_executor.rs}`.
- Native byte bound: `/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/retained/dynamic.rs`.
