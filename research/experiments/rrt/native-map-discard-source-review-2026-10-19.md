# NativeMap discard: source review

No source blocker was found in generic API `e7d5d12e` and Takt adaptation
`50c7c7ec`. This is read-only review, with six exact source pins in the
[receipt](qualification/native-map-discard-source-review-2026-10-19/receipt.json).
Native tests, host probes and actual IC performance remain separate evidence.

`NativeMap::discard` calls the same `IndirectMap::remove` as `remove`: checked
typed index access, current slot read, full owning-reference removal, and private
slot release. It retains the same mutation/error boundary. The returned retained
slot is Copy; discarding it neither releases ownership again nor runs a domain
destructor. The new API skips domain `Native::lift` and the resulting value's
destructor, as its documentation explicitly states. Existing `remove` is unchanged.

This distinction matters for arbitrary custom Native implementations: lift may
fail or have effects, and a domain destructor may be observable. `discard` is an
explicit operation that omits those actions, not a general proof that an ignored
`remove` result costs nothing. No extra checks or trusted raw-address path is
introduced.

The three Takt sites remove private derived Node/Execution heads whose returned
values were ignored. Their owning application payloads are immutable ValueSlot
tokens; lifting the head does not invoke application D/E lift or Drop. Completion
already holds the node and preserves result publication, join decrement and
queue ordering. Forget reads the execution before removing it and keeps the
same wake/result removals. All three calls still propagate Store errors. Neither
layout nor root contract changes, and no view crosses an await.

The plausible saving is detached domain reconstruction and any temporary domain
allocation. Slot reads, reference visitation, typed authority checks and bounded
reclamation remain. Native timing or saved bytes alone cannot predict whole IC
instructions, batching or drain time. The existing tests for custom lift/drop,
owning fallback, alias multiplicity and same-scope last-detach/reattach are useful
targeted tests; they do not replace an eventual selected runtime gate.
