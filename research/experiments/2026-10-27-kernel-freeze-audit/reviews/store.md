# Store kernel freeze-readiness review

Reviewed source: `cdk-rsx` HEAD `931f8c8087fa15cfeab56eb2f3979f7010e3f06d`.
This is a read-only readiness audit, not a request to freeze the current image
or implement engine/kernel migration. No product source was changed and this
reviewer ran no builds, Cargo commands or canister executions. The campaign's
root agent owns execution and evidence. Read `AGENTS.md`, `docs/README.md`,
`convention.md`, `upgrades.md`, `kernel.md`, `runtime-memory.md`, `status.md`
and the maintained entry trace.

Scope: Store directory/identity, scopes, ownership containers, bindings, Hylix
module adapter and memory derive. Concrete carrier/allocator representation
proofs are separate reviews. Line references below are for the audited HEAD.

## Findings to resolve before an eventual production freeze

### P2 — Fallible provider finalization can return after retained ownership changed

Relevant sources:

- `ver1/crates/cdk-rsx-store/src/backend.rs:172` accepts a public, safe
  `Storage` implementation through `with_hylix`.
- `backend.rs:200–205` maps a failed Hylix `using` frame to an ordinary
  `Err(Error::Hylix)`.
- `ver1/crates/cdk-rsx-engine-hylix/src/context.rs:186–190` invokes the callback,
  then uses `storage.frame_finish()?`. Its `WorkingFrame` discard guard remains
  armed on that returned error (`context.rs:163–170`).
- `ver1/crates/cdk-rsx-store/src/scope.rs:540–547` has already run retained
  ownership retirement and module publication before that provider finish.

Trigger: attach an ordinary wrapper around `Arena` which forwards operations,
but once reports an error from `frame_finish` before delegating. In a successful
write callback, create a Hylix `Record<u64>` module and attach it under the native
root. The directory slot and attachment survive the ordinary returned error;
the wrapper's forwarded `frame_discard` discards the stable allocation/header
bytes and allocator changes. The child remains discoverable through its
retained attachment but its stable record cannot be read. An update handler
returning that error normally would commit the mismatched image; returned
business errors intentionally do not supply rollback.

This is a provider-boundary correctness risk, **not a reproduced default-Arena
flush failure**. Default `Arena::frame_finish` aborts actual physical write
errors through `WorkingSet::abort` (`working_set.rs:389–395`). The engine README
also normatively says “Mutation failures abort through the provider.” If that
sentence excludes every recoverable finalization failure from supported
providers, the example is a provider contract violation; however `Storage`'s
safe trait and `Result` method signatures currently do not state this stronger
post-callback rule. Make that contract explicit and enforce the finalization
boundary once, rather than adding checks throughout ordinary reads/writes.

Lean fix: a failure of the final `frame_finish` after callback execution must
trap. Pre-entry capability/provider rejection may remain recoverable. A direct
abort at the finalization call in `using` is smaller than attempting to infer or
undo which retained and stable mutations occurred. Do not map all `using`
errors indiscriminately to a trap: nested-context rejection is currently an
ordinary error and happens before the callback.

Confirmed by the root agent's native public-API fault probe:
`probes/native-audit/src/bin/finalization.rs`. It uses generated memory
declarations, forwards an Arena and injects one ordinary finalization error.
The probe exited 0 and observed `existed_before=false`, `returned=Err(Hylix)`,
`discarded_on_failure=1`, `attachment_after=Ok(true)` and
`stable_value_after=Err(Hylix)`; see `logs/finalization.stdout` and
`logs/finalization.stderr`. It deliberately forgets its invalid native store
before reporting assertions; native execution has no IC rollback. This remains
P2 custom-provider robustness with a documented normative abort-policy nuance,
not a default-Arena corruption blocker. A regression should require a trap,
followed by actual IC rollback of both retained and stable memory; a stable-only
native checkpoint cannot establish that rollback.

### P2 — Every creation scans the directory's full live prefix

`ver1/crates/cdk-rsx-store/src/backend.rs:317` uses
`d.slots.iter().position(|s| s.state == VACANT)` on every insert. The slots Vec
never shrinks, so the bound is historical high-water size and vacancy position,
not the small amount of work requested by the caller.

Concrete trigger: keep N sibling modules attached and create one more child in
each subsequent write frame. Each create probes the N live slots before it can
append. Filling N live sibling entries from an empty tree performs a triangular
number of Slot probes, Θ(N²), excluding business data work. Repeatedly retiring
and replacing the highest slot still reopens the whole live prefix for every
replacement. Splitting creation into small actor calls does not bound this
scan. The same path serves both Nyxus and Hylix modules.

This is a scalability/charged-page blocker for large dynamic module sets, not
an identity-corruption bug and not a problem for collection rows that remain
inside one module. No instruction/page measurements were made by this reviewer.

Lean fix before freeze: keep one vacant-slot head in `PhysicalDirectory`, and
reuse a word of each VACANT Slot for the next link. `remove` pushes the slot;
`insert` pops or appends. A zero/one-based index can fit the existing
u32-limited slot domain even on wasm32. Keep the global checked generation
advance and the conversion binding epoch; a free list must not revive old
references. Do not introduce an allocation or map entry per free slot or sweep
the directory to reconstruct the index on normal calls.

Qualification: fill/churn increasing live module populations, preserving equal
logical operations, then verify creation no longer visits unrelated live slots.
Keep stale-generation, slot reuse and exhaustion tests. Current
`src/tests.rs:186` covers slot reuse and `:472` covers recoverable generation
exhaustion, but no large-directory cost test accompanies the present scan.

## Documented limits and performance tradeoffs

- **Retirement is iterative but synchronous and unbounded by descendants.**
  `Context::finish` drains the entire pending list (`scope.rs:186–196`);
  ChildMap destruction enqueues all its children (`children.rs:267–272`). This
  avoids Store-tree recursive stack growth. `ChildMap::clear(limit)`
  (`children.rs:251–264`) bounds detached roots, not all descendant modules,
  their native values or their bytes. Clearing one large subtree can exceed a
  message budget, trap and leave that subtree attached through IC rollback.
  The kernel guide describes owned-subtree reclamation and no tracing GC; this
  is not hidden corruption. Owners requiring bounded removal should empty their
  dynamic children through bounded business operations before detaching the
  parent. Do not add a deferred collector casually during this audit. A deep,
  wide-tree retirement test would qualify the intended iterative behavior and
  an application workload must establish its removal budget.
- **Directory storage retains its high-water capacity.** Slot reuse preserves
  identity safety but does not return the slots Vec's peak capacity. A free list
  fixes lookup work, not compaction. This is a capacity tradeoff, separate from
  the unnecessary per-creation scan above.
- **Hylix frame lookup is linear in modules touched in that frame.**
  `hylix.rs:79–82` searches FrameRecords; `:120–130` searches on removal.
  Accessing M distinct modules in one frame therefore has quadratic lookup
  comparisons. It does not sweep unrelated persisted modules across calls.
  Profile it for bulk multi-module work before choosing a transient keyed index;
  keep its boxed pointees stable under table growth. This is secondary to the
  persistent directory scan and does not require a frozen-layout change.
- **Generic memory physical hashes remain runtime work.** The derive's generic
  branch calls `Self::__CDK_RSX_ABI.digest()` on every `physical_contract`
  invocation (`cdk-rsx-store-derive/src/lib.rs:170–177`), while concrete markers
  cache it. The validation metadata is compiled, so this is unnecessary repeated
  source-known hashing rather than a missing runtime safety fence. Consider
  emitting a compiled digest if generic-child binding is a material workload;
  measure before expanding the hot binding representation.
- Arbitrary compiler/profile conversion, unresolved-effect migration, tracing
  collection and moving compaction remain documented exclusions. Current root
  catalog admission includes selected Store/kernel policy; predecessor schema
  conversion does not authorize interpreting a changed kernel representation.
  Keep engine/kernel migration deferred as requested.

## Ownership and representation conclusions

No additional Store identity/ownership correctness blocker was established in
the reviewed paths:

- The Wasm directory is pinned and retained; slots Vec growth does not move its
  directory object or module cells (`backend.rs:117–120`). The persisted
  directory and module anchors contain no destructor/vtable dispatch. Native
  destructor dispatch is explicitly nonpersisted test-host state (`:68–75`).
- Module generation allocation uses `checked_add` before slot publication
  (`backend.rs:313–335`); conversion separately checks and increments
  `binding_epoch` before consuming source data (`scope.rs:224–243`). Binding
  resolution checks namespace, generation, vacancy, conversion state, pointer
  and epoch before constructing a data pointer (`backend.rs:271–293`).
- Attachment consumes a same-frame Detached ticket, checks the live owner and
  follows only that owner's ancestors to reject cycles before changing the
  existing attachment (`scope.rs:117–153`, `children.rs:97–106`). The pending
  list owns forgotten tickets, so transient services do not retain detached
  memory. Destruction waits for frame loans, then enqueues descendants.
- Data and Children guards participate in the shared frame loan count. Ordinary
  write-frame alias checks remain RefCell-based; read-only native access uses
  the unguarded shared carrier only under the exclusive outer read frame
  (`lib.rs:159–212`). Nested Store entry is rejected. NyxusData excludes mutable
  application interiors and Runtime-backed pointers; custom unsafe proofs are
  a separate author obligation, not a reason to add redundant access checks.
- V1→V2 owner conversion keeps module identity, replaces typed data and Children,
  preserves adopted child maps without rescanning rows, updates binding epoch
  and leaves leftover source owners on the pending list (`scope.rs:239–308`).
  Existing tests cover adopted child identity, same-address stale bindings,
  remaining children and native converter quarantine (`src/tests.rs:351–519`).
- Hylix guards retain both the native record loan and decoded value borrow;
  boxed FrameRecords pointees survive Vec growth. Retirement removes the
  current buffered value before freeing the record; pending retirement precedes
  dirty module publication, which precedes provider flush. Queries do not call
  module publication, and provider read frames discard without flushing.
- Returned business errors still finalize writes intentionally. Converter
  failures after mutation trap, and native failed conversion is quarantined
  rather than destroyed through a guessed type. Native panic/rollback behavior
  is intentionally different from an IC commit/rollback proof.

The root agent's focused native platform/Nyxus/Hylix/Minima/Store/ABI cohort
passed 238 tests in 29 groups with no failures or ignored tests; see
`logs/native-kernel.log` and `logs/native-summary.json`. These checks and the
confirmed fault probe do not establish actual IC lifecycle behavior. Before an
eventual freeze, supplement the present targeted tests with binding-epoch
exhaustion and a fixed provider boundary, then qualify populated matching-target
install → KEEP → explicit owner conversion → restore and late-trap rollback.
Do not infer those guarantees from the existing native conversion tests alone.
