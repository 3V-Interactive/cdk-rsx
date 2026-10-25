# Source-only heap candidates after Wire

No code, build or IC run was performed for this review. The qualified Wire heavy
artifact remains `230e996d`: start 88.098B, receive 29.257B, SDK callbacks 28.282B
and timer executor 48.526B complete-entry instructions. Those entries include
application work and queued future polling, not just their wrappers; they do not
attribute a cost to any allocation below.

## First candidate: bind the base workflow wake closure once

HRRT `crates/hrrt-takt/src/driver.rs:99` allocates a new `Rc<dyn Fn(Target)>`
capturing only the same `Weak<Driver>`. Every ordinary `Driver::step` calls it
before `Host::step` at line 131, including Progress/Idle paths that never use the
callback. Current RRT has the identical pattern at `driver.rs:100/132`. The
per-request wrapper at HRRT line 359 separately captures key/attempt and must
remain distinct. Target already carries key, attempt and response address.

Cache the base Wake per driver and clone that Rc. Initialize after assigning
`d.weak = Rc::downgrade(&d)` and before RRT recovery, or lazily only after binding.
Capture Weak rather than Rc to avoid a driver/closure cycle. Return the cloned
Wake before invoking Host or any callback; hold no OnceCell/RefCell borrow across
user code. This removes repeated closure allocations without moving scheduler,
queue, transport or callback publication boundaries. It needs no new allocator,
pool size, unsafe waker, queue format or persistence contract. Independent IC
source review agrees this is the cleaner first candidate. Allocation count and
instruction savings remain unmeasured.

## Second candidate: remove ephemeral Work queue allocations

`Engine::apply_reply` creates an empty VecDeque at HRRT engine line 1409, queues
one Copy Work, saves/traces, then appends it to the persistent ready queue and
drops the temporary. RRT engine line 1682 matches. `run_one` also creates an
output deque per ready work item at HRRT line 1096/RRT line 1319; send, timeout,
event and resume paths have similar local buffers. VecDeque::new itself does not
allocate; pushes do. The healthy workload has 178,800 remote result items, but
that is not yet an allocation counter for this path.

Start with the singleton reply path: keep the same queued flag, trace/save order
and final ready publication point while enqueueing its one Work directly. For
multi-output paths, a private owned FIFO with inline Work slots and ordinary heap
fallback can remove churn. Preserve exact FIFO order through spill and flush,
reentrant handlers and inline admission. Do not borrow the global ready queue
across handlers or share a resettable scratch buffer. Any inline capacity is an
experiment; check actual stack size and recursive join/failure depth before
choosing it. IC review found no source objection under these conditions.

## Allocation origins and deferred changes

Public/raw argument copying already selects codec allocation in heap SDK
`wasm.rs:3`; it is not an unscoped System path. Candid and Wire scopes may return
owned allocations that escape, so the pool cannot be treated as empty scratch.
Canonical published blocks already allocate directly on System and should stay
there. SDK callback success instead uses unscoped `msg_arg_data()` at
`call.rs:997`. CallFuture allocates Arc/RwLock state at line 752; the shared executor
boxes task futures and allocates an Arc task waker per poll (`machinery.rs:254`).
Those task/control allocations use System outside codec scopes. Their current
instruction shares and addresses are unknown; replacing Arc/locks or introducing
a second pool before evidence would expand the safety/API scope substantially.

Receive also decodes owned Vec/String fields and then converts them to Rc slices
and strings (`reactor/transport.rs:72`). This introduces ownership allocations
and copies. Direct shared-byte decoding deserves a later placement review: moving
Rc construction ahead of accepted-prefix budget checks changes where work is
charged, and retaining an entire batch buffer can pin unrelated suffixes. Neither
is a free optimization. Keep exact retry/ACK semantics and count allocation,
copy, drop and IC tracking work in any future selected heavy comparison.
