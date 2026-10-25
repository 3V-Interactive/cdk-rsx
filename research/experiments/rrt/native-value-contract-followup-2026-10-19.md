# Native value semantics: prefer a clear contract to a proof subsystem

The fresh-Local assessment in `43f69b5f` establishes the conditions for eliding
an unused reconstruction; it does not justify a new proof API. The cleaner
design direction is to make Native's intended value semantics explicit, then
measure the one lexical Local shortcut if it remains useful after tiny vectors.
This is a proposal only. No public contract, API or runtime implementation is
changed by this follow-up.

Native currently documents a compiled pointer-free representation, allocation
during lower, and a detached value returned by lift. It does not explicitly
promise the full exactness, conversion-effect and destruction conditions from
the earlier assessment. Therefore the engine must not silently assume those
conditions today. The existing Codec contract does require deterministic
canonical bytes, and Takt requires immutable payloads plus pure, truthful size
functions; these point toward value semantics rather than application hooks in
materialization.

A proposed clarification would require successful lowering of a valid domain
value to represent that same logical value, with a matching fresh lift restoring
it without business effects. Conversion invocation counts and intermediate
owned-value destruction would not be workflow hooks. Application effects belong
in the authored handler/Rechain dispatch boundary. This must cover logical
size observations and user destructors, not just equality or encoded bytes.
Persistent reads could still reject stale identities, incompatible schemas,
invalid bytes or other genuine storage errors; arbitrary stored get calls would
not become infallible. Diagnostics may count conversions, but those counts
would not become application behavior guarantees.

This clarification must preserve Native::lower's permitted allocation and
supported Store reentry. Collection publication still resolves its current
index after lowering and cannot retain a raw arena loan across it. A pure
logical representation contract is not permission to cache private addresses
through an arbitrary lowerer, skip tracked owning changes, defer finalization,
or reuse fresh-value facts in a later command. If authored converters currently
rely on behavior outside the clarified contract, that is an explicit API/design
decision to review, not a silent compatibility fallback.

Carrying the fresh owned Data through consume is an alternative implementation,
but it does not by itself solve the contract issue: it still removes the old
fallible lift and the separately created value's destructor. It could retain
the second size callback while avoiding materialization. Today ValueSlot::new
consumes Data, including its Cell fallback, so retaining the original Data also
needs borrowed construction or an additional domain clone. The clone can copy
the same buffers we are trying to avoid and can have custom behavior. A new
borrowed-construction API only for this shortcut is not presently justified.

If the clarified value contract is adopted, the smallest implementation is to
keep the current successful size check and lowering, save the exact same task
reply, and forward that fresh success slot through advance_saved in the same
Local arm. This needs no opt-in annotations, capability propagation, persisted
flag, cache or constructor change. It still requires an incremental ordinary
native workflow comparison, and there is no IC gain claim. Existing tiny-vector
work may lower the opportunity's value.

For the next measured candidate, private-head discard is simpler: NativeMap
currently lifts a removed Node/Execution even when Takt ignores the return.
Those private records have no user destructor or application Data/Error lift;
payloads remain opaque ValueSlots. A new discard operation can preserve the
exact existing IndirectMap removal and ownership publication, avoid only that
unused private reconstruction, and leave general remove behavior intact. That
candidate needs no Native-wide semantic change and is being evaluated
separately from migration correctness and the completed-mailbox candidate.
