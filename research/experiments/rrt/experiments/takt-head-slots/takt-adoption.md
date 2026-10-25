# Isolated Takt head storage prototype, 2026-10-19

The child of `e757e488` stores private Node/Execution heads as NativeMap domain
values. No head Cell identity is exported. Captured execution writes use their
logical ID; captured node writes use the typed owning map and original key.
These writes replace existing entries and ignore missing, preserving absence
without recreating a removed head. This is not general identity preservation
across arbitrary removal/reinsertion of the same key. Checked monotonic private
Takt IDs and the [sole-owner audit](native-adapter.md) are essential.

Explicit admissions and new nodes insert normally. The saved Execution progress
elision is unchanged. Key-only scans snapshot iteration keys without allocating
a vector of all wide heads; each head is lifted when used. Request/result Cells
and immutable Data/Error ValueSlot fallbacks remain. Definition migration builds
the same converted graph using the new typed collection; its admission, physical
call and unresolved-effect checks remain. No Store closure, unsafe address, Slot
conversion, timer, budget, tracing or wire change enters the engine.

The fixed head widths fit the private-slot bound independently of large generic
Data/Error slots. A focused native gate passes **52 tests**: 45 engine tests,
two fixed-slot/fallback tests (including million-byte generic contracts), two
payload lift/allocation-count tests, two durable Reactor address tests, and one
migration admission test. A new dynamic-ID case runs 70 two-branch rounds with
only three active nodes, reaches node ID140, removes each completed child,
preserves terminal bytes and drains bounded cleanup to the original resources.
The [receipt/log](evidence/takt-adoption/) identifies this exact source.

This remains an unselected native prototype. The [real native screen](../native-head-engine/results.md) improves timed work
but reveals retained empty-pool backing overhead. Actual IC lifecycle and
whole-app qualification remain pending. The separate result-retention parity
fix `32b1b3be` is included in both matched native models.
