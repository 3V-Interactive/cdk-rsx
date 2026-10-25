# Direct typed arena hot-path screen

The native-only shared prototype at `24242a46` removes per-edge ownership ledgers
and generic resource admission from its object model. It stores eight-byte local
IDs, 40-byte dense object metadata and packed nonmoving payloads. Scoped typed
access edits records directly. A precise incremental tracer runs outside loans,
with dirty-source barriers, resumable scans and bounded sweep. Opaque module
anchors are admitted once per command; their attachment aliases are counted at
that coarse boundary.

This is evidence for a larger architecture experiment, not a persistent IC Store
or an RRT performance claim. The existing Store remains the production runtime.

The final screen used five rotating pairs, 17 cases and 340 fresh processes.
The arena follows an actual typed balanced search tree through saved ObjectId
children. It has no ordinary-heap BTreeMap index. Cell and ordinary-heap controls
use the same logical tree/search order; the Cell tree owns its weak handle cache
through a durable Map registry. The selected NativeMap is also measured as a
separately labelled alternative with a different index. All arms perform the
same queries, scalar updates, immutable-body replacements and exact final body
checks. Their checksums, query counts and same-tree comparison counts agree.

The primary total sums construction, work, final verification and complete
cleanup. All final tracer cycles and Store retirement work are included. Every
GC/reclaim slice uses at most eight of its own work units; these units are not
instruction-equivalent. Diagnostic stats and process startup/teardown are kept
in the separate process-wall metric. Reserved backing is not reported as live
memory. These host timings do not establish IC latency or metered instructions.

Ratios below are arena/control; below 1 is faster. Scalar and 198-byte rows use
64 passes, 65,537-byte rows 16, and 2 MB rows four. Replacement occurs every
eighth pass except the 2 MB rows, which replace every second pass.

| Nodes and body | Total / NativeMap | Work / NativeMap | Total / ordinary heap |
| --- | ---: | ---: | ---: |
| 128, scalar only | 0.0653 | 0.0507 | 2.6052 |
| 128, 32 bytes, replacements | 0.1119 | 0.0952 | 3.4574 |
| 128, shared 198 bytes, scalar edits | 0.0676 | 0.0492 | 2.6070 |
| 128, 198 bytes, replacements | 0.0638 | 0.0540 | 3.2900 |
| 1, 65,537 bytes, replacements | 0.4217 | **2.1708** | 2.2039 |
| 16, 65,537 bytes, replacements | **1.0020** | **1.3980** | 2.5000 |
| 128, 65,537 bytes, replacements | **1.1793** | **1.3582** | 2.2537 |
| 16, 2 MB, replacements | **1.2426** | **1.5620** | **1.2257** |

The large-body negatives are material. The simple arena allocator zeros complete
power-of-two classes and then copies the actual payload, so 65,537 bytes consume
a 128 KiB class. It retains chunk capacity and floating garbage until tracing
finishes. At 128 nodes with 65,537-byte replacements, arena reserved backing is
33,816,576 bytes; Store allocated bytes after work are 17,083,648. At 16 nodes
with 2 MB replacements, the arena has 49 objects and 66,017,024 live payload
bytes before final collection, versus 19 Store resources. Final cleanup reaches
zero arena objects and the Store's three-resource empty-root baseline. The
prototype does not yet match the Store's large-payload placement or reclamation
policy. Any narrower initialization policy must still initialize before
publication and preserve panic/trap safety; none is included here.

For small owning/scalar records, source structure supports the measured direction:
`Frame::with` reads selected fields from a typed loan, and `Frame::edit` writes
the scalar or pointer fields in place. It does not lift/lower a 1,064-byte head,
compare old/new reference multisets or publish a generic resource revision.
The Store head is 1,096 bytes; its saved bytes and normal owning reconciliation
remain unchanged. The arena is still 2.6–3.5 times the ordinary heap on the
populated small-body cases, so there is substantial remaining access/allocation
cost even before adding the omitted production guarantees.

The shared prototype's 18 focused tests cover cycles, aliases, partial-grey
mutation, sweep mutation, stable root slots, newborn/floating garbage, collector
claims, stale reuse, alignment and module attachment aliases. Native identity,
Rust-owned catalogs/frontiers and process memory do not qualify KEEP, root
conversion, queries, 500 GiB stable storage or IC rollback. Pointer-bearing
publication remains an explicitly unsafe trusted-author surface. A complete
safe service API and persisted structural trace plans are required before
application adoption.

[Compact receipt and all rows](experiments/direct-hotmap-native/receipt.json)
record the exact source, commands and final artifact. The source and initial
collector evidence are in [the shared experiment](experiments/tracing-arena/README.md)
at `24242a46`. The exact committed-source rebuild took 6.78 seconds, with 298
source inputs unchanged; the full final matrix took 3.16 seconds. The earlier
pre-freeze artifact/results remain external and are excluded from this table.
No actual IC build follows this native screen. Persistent RRT qualification
continues separately on the selected Store.
