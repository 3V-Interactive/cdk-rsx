# Physical review of the combined allocator

**Pass for the declared nonmoving heap-placement model.** No unresolved physical
correctness blocker was found in the final snapshot. This is independent simulator
assurance, not qualification of a production allocator, retained format or IC app.
Shared implementation/tests were read-only; no Cargo, PocketIC or commit was run.

Reviewed SHA-256 identities, also present in the final qualification receipt:

| Source | SHA-256 |
| --- | --- |
| `sim/model.py` | `85c7d8af82688a7906a02d79f314ac816704a0004fb009e659b567ec2254d389` |
| `sim/policies.py` | `60b4ce2275a9c767e45252ba3a424c20f724b52f48b25b916d1f8d5a8cc1b1c1` |
| `sim/ledger.py` | `1a2a739db8c20efa07f3364a1e124c5a11588f31a4d819fc84dcb858e57b57ad` |

## Independent evidence

[physical_probe.py](physical_probe.py) expands each sparse `populate` into ordinary
setup allocations in the same order. All **33 sparse/materialized pairs pass**:
three policies; offsets 0, 4, 16 and 60 KiB; 128/4032-byte payloads; multiple cold
prefixes sharing a class; pre-existing allocations and free holes; partial tails;
128-row descriptor-page crossings; cold-slot read/write/copy/free/reallocation;
cross-class empty-segment reuse; persistent neighbours; transient scratch work.
Each pair compares every sampled/resolved address, size and stride, every measured
execution record, pre-resolution and final physical-memory accounting, and logical/
placement diagnostics. Only host representation counts (`materialized_objects`,
`materialized_segments`, `population_objects`) differ intentionally. Source hashes
are guarded before/after the run; [physical-results.json](physical-results.json)
records 24 population cases, nine reuse cases and the separate root-pointer check.

[ledger_byte_probe.py](ledger_byte_probe.py) applies emitted copies to independent
byte arrays with memmove semantics, rather than trusting the simulator's write
history. After each mutation it checks node headers/entries, root/count controls,
reachable children, leaf sibling links, and concrete value contents against a
separate dictionary. **880 mutations pass** across two seeds and both sparse and
materialized bases, including cascading splits and deletion shifts. Their final
snapshots match. Injecting the old split ordering fails this oracle.
[ledger-byte-results.json](ledger-byte-results.json) pins the final ledger source
and the probe; writes/initial allocations use the declared intended-value contract.

The saved [qualification.json](qualification.json) has **75 successful replays,
25 complete equivalent-work groups, unchanged source hashes**, and the same three
source pins above. Its larger replays complement the small physical oracle; they
are not a second implementation of allocator or B+tree semantics.

## Corrected findings

| Finding and severity | Small reproducer / effect | Minimal fix verified in final source |
| --- | --- | --- |
| **High: wrong sparse stride after empty reuse.** Real correctness bug. | Allocate/free a 4032-byte object, then populate 128-byte objects in the reused dense segment. The old lazy handle kept the segment's original 4096-byte stride instead of 256 and failed on a valid read. Old materialized setup succeeded; this could invalidate reuse comparisons. | [Population.resolve/get](../sim/model.py#L367) carry the actual population-part stride. Six independent cross-class pairs and three free-hole pairs now agree physically. |
| **High: split overwrote bytes before copying them.** Real trace correctness bug. | Full leaf keys 0/4/8/12, then insert 1: rewriting the left prefix first destroyed old key 4 before the right copy. Logical dictionaries could still look correct. Identical page totals would not rescue invalid contents. | [Split copying](../sim/ledger.py#L319) preserves right-side old bytes first; insertion/deletion shifts emit explicit overlapping copies. The byte oracle passes and rejects the injected old order. |
| **Medium: unpaid persisted radix-root read.** Real surcharge undercount. | At arena offset 61,440, a nonfull free has control/root-field and directory/payload in different 64 KiB regions. Omitting the root-field read loses one access transition (80,000). | [row_address](../sim/model.py#L387) unconditionally reads the stored root field. Independent byte enumeration gives A64=2, D64=1, charge 240,000. |
| **Low: root pointer counted twice in residency.** Real accounting bug. | Root field was included both inside the 64-byte arena control and in external pointer bytes; no page-traffic effect. | External pointer residency includes only directory-page pointer fields; [memory accounting](../sim/model.py#L831) counts the control once. |
| **Input-domain gaps: negative keys / oversized values.** Scope correctness, not a demonstrated ranking error. | Negative keys could violate the implicit Nat-key fence assumptions; arbitrary Python values did not fit emitted eight-byte fields. Generated selected workloads used valid values already. | [Nat64 key validation](../sim/ledger.py#L262), [value updates/inserts](../sim/ledger.py#L302) and MapSpec initialization enforce exact unsigned 64-bit integers. |

## Physical accounting conclusions

The final design has **no bitmap and no in-segment 64-byte control**. A 64 KiB
segment with 32-byte strides therefore holds 2,048 slots. A freed slot stores its
eight-byte next link within its existing 16-byte header. This is reusable storage,
not an extra reservation or permanently unavailable capacity. Active free-header
residency, reusable capacity and stale empty-segment headers are reported separately.
The earlier provisional 2,046-slot/bitmap gate does not apply to this design.

[Class/empty heads, list neighbours and free-slot operations](../sim/model.py#L475)
have explicit metadata accesses. [32-byte descriptor rows](../sim/model.py#L372)
reside in paid 4 KiB leaves, reached through paid 512-pointer radix pages whose depth
comes from the arena bound. Full cold runs reserve occupied slot intervals and
descriptor state before any lazy host handle exists; [population](../sim/model.py#L759)
preserves partial-segment and free-stack order. Resolving an existing cold object
does not allocate, initialize or choose its position using future accesses.

[Retained/transient extents](../sim/model.py#L605) are disjoint. Reservation checks
and live-slot interval checks reject overlap before payload access; an emptied
segment can change class, while a live segment cannot. Both arenas still enter the
same execution tracker. The address gap between 16 MiB and the retained base at
256 MiB contributes to required Wasm size/highwater even when untouched; it is not
hidden inside occupied bytes. Metadata reservation, initialized residency, class
slack, alignment gaps and minimum Wasm size remain distinct quantities.

## Remaining limits

All three policies share the same metadata kernel, so their comparison isolates
geometry and does not separately establish compact metadata's benefit. A 32-byte
descriptor is a declared layout hypothesis: actual Store authority/reference,
crash/upgrade and stale-handle guarantees are excluded. Admitted direct payload
addresses deliberately avoid a generic allocator lookup on each field access.

Population construction is unmeasured setup, not a claim that multi-GiB memory can
be initialized in one IC message. Concurrent measured mutations are explicit event
sequences with splits, copies, pointer/control writes and allocator growth; there
is no simultaneous host-thread execution or relocation. Moving objects would need
a new trace of destination capacity, copying, publication, reference repairs and
old-storage retirement; this review does not authorize free compaction.

State/placement accumulators are algebraic diagnostics, explicitly not concrete
payload commitments. Trace SHA-256, exact small address/accounting comparisons and
the independent content oracle supply separate checks. The reported objective is
the heap transition component `80000 * (A64 + D64)`, not CPU complexity, complete
instructions, throughput or production safety.
