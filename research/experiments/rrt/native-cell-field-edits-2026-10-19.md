# Native Cell field-change opportunity, 19 October 2026

Small native workflow graphs do repeatedly publish wide Node heads after changing
few fields. There is a plausible opportunity, but a generic projection API should
wait: every ordinary native Cell read currently copies its payload into the shared
control cache, and every direct write refreshes that complete copy. Avoiding that
payload cache may remove work with a smaller implementation than nested field
projections and batched edits.

Motoko workflow records refer to immutable application objects; they do not imply
that a 304-byte Rust native payload slot is copied into every containing record.
The selected RSX ValueSlot removes separately managed payload resources while
increasing head width. This report measures that Rust representation's mutation
pattern, not a literal Motoko byte layout.

## Diagnostic source and method

The isolated tree uses combined phase4 production source `38a2a499`, with unchanged
production files at research parent `b236a3cb`. Node slots are 1632 bytes and
Execution slots 968 bytes for the three Data shapes and Error u32. The
[cfg-only patch](experiments/native-cell-field-probe/instrumentation.patch) adds
diagnostics at the existing Cell publication boundary. It changes no retained
layout, reference changes, validation, admission, scheduling or reclamation.

Derived record slots compare corresponding fields through their ordinary Retained
writes. Initialized Some payloads recurse; different option tags compare the
complete typed option extent. Enum leaves and immutable ValueSlots remain whole
fields. Fresh byte buffers avoid uninitialized Rust padding. The probe independently
sorts exact visited owning identities, including multiplicity, to distinguish
reference changes from pure values. This does not rely on false meaning inequality
in the SDK's conservative `same_references` proof.

The [existing degree fixtures](experiments/owning-degree-probe) run unchanged:
six loops with 16 executions and eight transitions each, one four-execution graph
with three rounds of four ordered branches, and eight two-peer durable Reactor
roundtrips. Tiny Data has an 8-byte native slot. Representative Data is 304 bytes
with a real 96-byte external child. Fallback Data is 1 KiB and therefore owns an
ordinary Cell. The fixtures assert exact outputs, original immutable input and
bounded cleanup to the original resource count. All eight scenarios pass.

This is a host diagnostic run with an exclusive target and both checksum/content
freshness flags. The initial compile exposed a probe-only Stats type typo; the
corrected build passed in 1m56s. There is one unchanged unused fixture helper
warning. Instrumented elapsed fields are not cost or throughput measurements.

## Node publication results

The byte totals below sum complete typed extents for changed fields, not merely
the bytes that happen to differ. Independent projection writes would still need
all type, liveness, ownership and revision operations. Nested counts additionally
assume safe traversal through an already initialized Some task.

|Scenario|Node sets|Sets with only reference-free changed fields|Full slot bytes|Changed top-level field bytes|Changed nested-leaf bytes|
|---|---:|---:|---:|---:|---:|
|Tiny control loop|128|128|208,896|50,176|50,176|
|Representative control loop|128|0|208,896|50,176|50,176|
|Fallback control loop|128|0|208,896|50,176|50,176|
|Representative four-branch rounds|84|48|137,088|12,072|12,072|
|Reactor roundtrips|40|24|65,280|42,192|12,912|

Each local loop has exactly the same structural counts as its corresponding
control row. The loop changes only Data (384 bytes) and visit (eight bytes), or
392 of the 1632 bytes per publication. In representative and fallback loops the
new immutable Data changes owning targets on every publication, so narrowing does
not eliminate that lifecycle work. Tiny Data owns no references. A field classified
as reference-free is not necessarily a small scalar.

The parallel graph has 36 updates that change only `remaining` and 12 that change
`remaining` plus `queued`. Other publications prepare branch collection handles
or advance to a fresh immutable Data value. This is the cleanest flat-field
opportunity: 48 of 84 Node sets publish four or five changed field bytes without
changing owning edges.

Each Reactor request has five Node publications: task preparation; launch changes
to phase, attempt and wake; storing the address; receiving reply with phase, wake
and queue changes; and clearing the exact completed address. The 24 reference-free
publications are launch and address changes. Attempt and address live inside
`Option<Task>`, whose slot occupies 1040 bytes. A flat top-level projection would
still copy that task, explaining why its byte total is much larger than the
nested-leaf estimate. An API that blindly computes offsets inside an optional
payload would be unsafe; it must preserve the tag and initialized-active-variant
proof as well as the existing exact callback fences.

Execution sets are already skipped on most running transitions. The loops publish
16 terminal executions; the parallel graph publishes 12 `next_node` updates and
four terminal records; Reactor publishes eight terminal records. Their remaining
full-slot counts are in the archived summary. No zero-change Node/Execution set
was observed in these fixtures.

## Existing access machinery and simpler next check

Native Cell `get` calls `slot`, which calls Store's typed `with_retained_root`.
For roots at most 4096 bytes, that operation puts the complete root bytes in the
bounded control cache, then lends the retained region. Collection directory
headers also use this API. Cell ignores the region and lifts the copied slot.

Cell `set` lowers the next value, reads the old slot when the type can own
references, applies ordinary ReferenceChanges, writes the complete slot, then
publishes the next resource revision. Direct payload mutation calls
`refresh_controls`, which rereads every overlapping cached control extent. A
cached Node therefore incurs a full 1632-byte cache refresh even if its data write
were narrowed to a scalar. Using several independent scalar setters could repeat
admission, revision and refresh work.

Store already has `with_retained_block`, which admits a live resource and current
block identity and lends retained bytes directly without caching their payload.
A narrow experiment can use Cell's exact typed kind/schema and retained-storage
validation, resolve its saved current root, and use that existing direct block
capability. This keeps resource serial, owner, liveness, block incarnation, flags,
extent and revision checks. Collection header caching need not change. The
additional metadata admission calls must be included in any matched cost screen;
a direct borrow is not automatically faster for every Cell width or access mix.

No field API, dirty-range framework or unchecked owning-field edit is implemented
by this diagnostic. Full Data/Error fallback, aliases, error and timeout behavior
remain unchanged. The separate private-head-slot investigation removes per-head
resources while keeping full value access; narrow edits or avoiding copied head
payloads could compose with it, but neither direction implies the other's gain.

The [receipt](qualification/native-cell-field-probe-2026-10-19/receipt.json)
pins source, instrumentation, exact binaries and output hashes. The
[summary](qualification/native-cell-field-probe-2026-10-19/summary.json),
[table](qualification/native-cell-field-probe-2026-10-19/summary.csv), compressed raw
traces, full source-hash snapshot and build logs preserve the evidence. These
small graphs do not establish actual Fourcans/Chat frequencies, IC instruction
savings, lifecycle qualification or complete Motoko feature parity.
