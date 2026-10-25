# Simulation trace contract

Python dictionaries are the interchange format. Each workload exports
`scenarios()`, `events(config, seed)` and `expected_work(config)`; ledger also
exports `describe(config)` to disclose population and scope. Policies receive
only the event stream, never future accesses or a future free timestamp.

Every successful physical execution is contiguous:

```json
{"kind":"begin","canister":0,"execution":"turn-7","phase":"turn","measure":true}
{"kind":"alloc","id":"workflow-7","size":128,"owner":"engine","collection":"executions","role":"state","lifetime":"workflow","arena":"retained","pool":"shared"}
{"kind":"read","id":"workflow-7","offset":0,"size":16}
{"kind":"write","id":"workflow-7","offset":16,"size":8}
{"kind":"work","name":"step","count":1}
{"kind":"free","id":"workflow-7"}
{"kind":"end"}
```

Object IDs are canister-local. Live IDs cannot be allocated twice. Reads/writes
stay inside the live object's payload. Zero-length ranges touch nothing. Setup
uses `measure:false`: occupancy persists, but setup accesses do not enter
steady-state charges. No nested executions, implicit frees, hidden touches on
`work`, or cross-canister object resolution. Sender and receiver messages are
separate objects, not a shared pointer.

## Event fields

| Event | Fields besides `kind` |
| --- | --- |
| `begin` | `canister`, `execution`; descriptive `phase`, `time`; `measure` |
| `end` | None |
| `alloc` | `id`, `size`, `owner`, `collection`, `role`, `lifetime`, `arena`, `pool` |
| `populate` | Allocation fields, replacing `id` with `id_prefix`, `count` |
| `read`, `write` | `id`, `size`, optional `offset` |
| `free` | `id` |
| `copy` | `src`, `dst`, `size`, optional `src_offset`, `dst_offset` |
| `work` | `name`, optional `count` |

Unknown fields are rejected. Canister IDs are nonnegative integers, not strings
or booleans. This is unmetered model assurance: it prevents unsupported API,
stable-memory, failure or continuation annotations from being silently ignored.
The result's `model_scope` declares the execution and metric semantics.

`arena` is `retained` or `transient`; `pool` is `shared` or `tree`. Lifecycle
arenas occupy disjoint extents. They still share the same canister-wide heap
tracking sets. Actual tree nodes request `tree`; a map value or a workflow record
does not become a tree node merely because a map owns it. Owner, collection,
role and lifetime describe logical objects; they do not add a runtime lookup or
partition the allocator into one region per module. Cohort hints are removed.

## Sparse setup

`populate` is legal only in unmeasured setup. It is a compressed sequence of
`count` ordinary allocations with identical labels and size. `id_prefix` ends
in `:`; the identities append canonical decimal ordinals `0` through `count-1`.
The allocation order, partial segment tails, occupied slots, headers, compact
controls and physical addresses must equal the expanded sequence. The host may
represent untouched objects implicitly; they are fully allocated and live in
the modeled canister. Accessing one later does not allocate or initialize it.

A small materialized oracle checks this equivalence, including reuse and
mutations. The sparse representation does not provide a free canister-side
object directory: normal access follows already admitted direct addresses.
Tree search routing and allocator metadata accesses remain explicit and paid.

## Tracking and initialization

Every update, timer/self-call receiver, reply/reject callback and cleanup entry
starts a fresh `begin`/`end` pair. Internal functions, future polls and DTS
continuations within that entry do not. `phase` is an aggregation label, not an
API mode. Ordinary/composite queries, failed attempts, stable-memory helpers,
upgrades and instruction-budget feedback are outside this model.

Default `alloc` initializes its logical payload once in the placement engine.
The workload must not duplicate this initialization. Header/control
initialization is also modeled. Reservation alone does not touch unused capacity.
Subsequent application writes and copies are explicit. An optional
no-payload-initialization sensitivity applies equally to all compared policies.

Payload, allocator metadata, retained records and transient scratch enter the
same absolute 4 KiB diagnostic and 64 KiB charged-region sets. Category counts
can overlap and are not independently priced. Logical `copy` reads the source
and writes the destination; exact self-copy can overestimate actual IC dirtying,
a documented limitation checked against saved calibration.

The generator owns application queue heads, tree nodes, business values and
saved messages. The allocator owns its physical controls and slot headers.
`work` records semantic counts without inventing Wasm instruction costs.
