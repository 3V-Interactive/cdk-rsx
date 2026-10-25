# Review of old-code transient teardown

Source review of `b975f745d7761cf3abeae4ef34e77a1b693fea6f` and its SDK
dependency `44afb8c8` found no blocker in this slice. This qualifies the inspected
ordering and the recorded native evidence, not a changed-Wasm upgrade. The
[review receipt](minimal2-teardown-review.json) checks all 539 captured source
inputs against the frozen commit and verifies the compressed/raw native logs.

The generated pre_upgrade runs outside executor context. It checks physical
callback/executor drain, invokes the owner's business/root check and shutdown,
then releases SDK timers and empty executor backing. The owner's shutdown must
return before the final checks, so its service clones and temporary owners have
already dropped. Final success checks physical drain, every declared static
again, and zero transient allocation blocks before writing the clean word at
bootstrap+80. The successful path after that write allocates nothing.

The final inventory check occurs after SDK Drop, closing the case where a timer
future recreates an already-cleared static with a retained Rc clone. Such a clone
does not allocate, so the block counter alone cannot detect it. Reclaimable
inspection does not initialize an empty SlotMap or recreate its backing. Timer
shutdown separately rejects registrations recreated by its destructors.

Scheduler, controller, workflow-binding and cleanup hooks detach their owning
containers under RefCell borrows, then drop the detached values outside those
borrows. The shared scheduler's final registration clear breaks driver/service
cycles. Transport and workflow hooks reject unresolved original addresses,
physical permits and pending work; they do not erase durable work to obtain a
clean state. Root composition still owns the order of these hooks and must
enforce its complete business drain first.

The peer's receipt reports 134 passing native/doc checks; the reviewer verified
their source/log identity without rerunning Cargo. These cover empty SDK backing,
restart and physical refusal, real scheduler/driver and cleanup/command cycles,
registered Rc clone release, late static recreation and allocator accounting.
They are not evidence of a complete static census: undeclared owning statics,
forgotten clones and arbitrary retained-data cycles remain outside the stated
contract.

Integration still needs the actual allocator-typed retained Rc fixture, repeated
KEEP, the early guard's fresh clean-marker check, and changed-Wasm rejection
before retained interpretation. After a rejected upgrade, call the old services
again and verify the old data and allocator/accounting state. The inspected IC
install_code rollback path restores old-code teardown mutations; no local undo
journal is required. Until those target tests pass, the frozen `f627e1f5`
exact-artifact control remains the only qualified minimal-runtime Heavy16 result.
