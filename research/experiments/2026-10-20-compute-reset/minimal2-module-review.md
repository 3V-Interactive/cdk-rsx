# Review of scoped modules and native service views

Source review of module core `440bf362`, binding helper `e13b3074` and Takt's
private cell `51fbbabe` found the inspected ownership and frame mechanisms
coherent. The later pointer follow-up is resolved by `04fa7eae`, as described below.
The [receipt](minimal2-module-review.json) pins those sources and the checked
native evidence. This is a core/source checkpoint; it does not qualify the whole
port, the startup guard or an actual retained-root upgrade.

The initial module/directory publication used `.addr()` for a later integer
round trip, which did not establish exposed provenance. The reviewed `04fa7eae`
correction explicitly exposes the published module/directory pointers and uses
the matching reconstruction APIs; see the [Rust pointer contract](https://doc.rust-lang.org/std/primitive.pointer.html#method.addr).
Bounds and generation checks remain separate. The concrete PhysicalCell<Data,
Children> carrier also replaces an associated-type reflection failure without
omitting fields or guessing their layout. Integrated exact-source/target checks
must cover these source follow-ups together.

Ordinary read/write resolves one module directory slot, checks its identity,
binding epoch and pointer, then acquires one RefCell borrow and frame loan. Native
collection operations through that data guard add no Store check per entry.
Attachment changes additionally update ownership and the frame's orphan list;
ancestor traversal occurs only for an owning attachment. Service bindings lend
the existing frame, including projections between services, without opening a
nested scope, allocating or cloning an owning service Rc. These source facts
are not an instruction-cost measurement.

The frame Loan counter is not redundant with native RefCell flags in the current
API. `ModuleRef::children` returns a direct `&Children` projection; it does not
borrow the Data RefCell. Inside an upgrade callback, safe owner code can take a
child ticket, obtain `ticket.reference().children(up.scope(), key)`, convert that
ticket, and then use the still-live projection. A check of only the target Data
RefCell would succeed, while conversion consumes and drops the old cell/Children.
That later use could access freed memory. HRTB lifetimes prohibit escape from the
frame, but do not prohibit this ordering within it. Current `convert` checks
`no_loans()` before moving the cell and therefore rejects the case. Retirement
at frame end alone cannot protect immediate conversion. This is a source-level
counterexample, not a newly compiled probe; keep the qualified counter unchanged.
Its conservative handling of forgotten Data, Children and nested Takt Cell
guards also avoids treating destructor/alias behavior as an unproved replacement
for that conversion boundary.

The cell separates mutable Data from opaque owning Children. Slots/maps expose
no mutable ownership projection and cannot appear in RetainedData. Binding an
owner is unsafe kernel infrastructure, preventing a safely created transient
slot from impersonating a retained parent. Conversion keeps the old and target
groups kernel-owned and lends only immutable projections. Forgetting a projection
cannot strand attachments. The frame's ledger retires forgotten detached
tickets, and retirement waits for all typed views to end.

Conversion marks the slot unavailable before moving its old cell. A separate
binding epoch invalidates old typed references even if allocation reuses the
same address while stable identity is preserved. Construction keeps its typed
Box until recoverable registration succeeds. Converter failures trap on Wasm;
native support instead poisons the image and quarantines raw cells. Poisoned
outer-child retirement avoids a second panic during nested unwinding. Active's
RAII guard remains installed while converter locals drop and clears on exit.
This is not a native rollback journal.

The owner-private Takt Cell has no public raw borrow API. Its guards tie the
actual Ref/RefMut to both the cell and root capability; read has no mutable
projection and write requires Scope. The actual borrow drops before its frame
Loan. Forgetting the complete guard fails frame finalization. The wrapper proves
borrowing and write capability, not module ancestry: engine-facing service
operations must still validate their ModuleRef. Neither a cell nor an ordinary
Rc clone introduces per-value ownership metadata.

Rc aliases may intentionally keep ordinary values alive beyond a module view;
they do not own the module. Supported owning TLS aliases require the explicit
old-code teardown inventory. Forgetting an ordinary retained Rc/Vec or forming
a strong value cycle remains an ordinary leak, outside that inventory and the
default-transient allocation sentinel. This differs from a forgotten Detached
ticket, which the frame ledger handles. No automatic cycle collector or repair
of forgotten reference counts is claimed.

The committed Takt state packet verifies 520 source inputs, seven native passes
and the expected query-write/guard-escape compiler failures. Its two fixture
symlinks resolve to the tracked Reactor wire sources. The binding packet verifies
18 source pins, three native passes and three intended compiler rejections.
The later [integrated native packet](minimal2-module-native/receipt.json) at
`7601784e` verifies all 591 before/after source pins against the frozen commit,
including carrier/provenance fixes and the consumed clean marker. Its 46 passing
checks comprise 11 Store units, three bindings, 10 compile-failure docs, six
nested fixture tests across two revisions, and 16 transformer cases. Compressed
logs and locked metadata accompany the packet. This closes the native receipt
gap. The later [actual-IC typed-root checkpoint](newminimal2-upgrade-ic-review.md)
at `e8b99fba` passes the bounded nested-root lifecycle gate. No reviewer rebuild
was performed.

Port parity remains a separate gate. In frozen `f627e1f5` source `23b38be1`, Takt
Runtime counts, all seven cumulative WorkflowMetrics fields and tracing settings
are root-attached Modules and must remain retained in the port. Its Coordinator
bindings and Ready indexes are transient; original addressed event/completion
bytes belong to Reactor saved state. Full drain must still reject unresolved
physical work before teardown. The nested fixture now demonstrates changed-Wasm
KEEP/conversion and rejected upgrades followed by working old services. The
complete port still needs its own parity/lifecycle qualification and a new
matched Heavy16 result.
