# Bounded control profile findings

[Pair 4](control-profile-pair4-audit.json) profiles the exact selected `89c6f4fe`
artifact on the frozen `6a9a75ad` server, with a 1,048,576-range origin cap and
1,024 MiB retention. The unchanged four-round Heavy16 arrival prefix is followed
by one drainage round. All 15 recorded on/off entries match complete and page
instructions, accessed/dirty sets, outcomes, commit dispositions and slice
boundaries. Before/after application state and cycle arrays, plus all 2,400
admission receipts, match exactly. Eight bounded instruction profiles have
reconciled ledgers, no unexplained I, complete static-block totals and complete
page detail. No trace truncation or dropped execution/instruction count remains.

The module's origin map still reaches its configured range cap. The main timer
executor and two large receive entries also set `stack_details_truncated`.
Those limitations do not invalidate their exclusive function/block/API ledgers,
but prohibit complete physical-stack, Rust inline or source-line attribution.
The retained [flat ranking](control-profile-on4-flat.json) uses exact installed
function indices and names from that artifact. Compiled names can represent
merged equivalent code; they do not establish per-workflow execution counts.
This diagnostic prefix is not a complete Heavy16 population profile.

The main timer executor costs 38,723,579 I:

| Exclusive component | I |
| --- | ---: |
| Static prepaid Wasm blocks | 19,088,550 |
| Dynamic bulk length | 5,170,322 |
| System APIs | 5,984,707 |
| Included heap page charges | 8,480,000 |

Five `call_data_append` calls alone cost 5,414,700 I: 108,244 argument bytes at
50 I/byte, plus 2,500 I in bases. Streaming the same bytes preserves that variable
tariff. There are also 761 `time` calls costing 380,500 I and 701
`performance_counter` calls costing 140,200 I. Those clock/budget calls participate
in existing safety and scheduling policy; removing them indiscriminately is not
an authorized optimization.

The largest flat original-function allocations are:

| Physical compiled function | Static + bulk I | Bulk subset |
| --- | ---: | ---: |
| `EngineView::process` (fanout symbol) | 1,969,344 | 1,079,616 |
| `tripwire::encode_batch` | 1,584,410 | 80,383 |
| `EngineView::save_node` (fanout symbol) | 1,387,104 | 897,216 |
| `EngineView::save_execution` (fanout symbol) | 1,204,060 | 336,069 |
| `EngineView::execution` (child symbol) | 930,559 | 155,439 |
| Nyxus `AllocatorHeap::allocate` | 890,176 | 0 |
| `memcmp` | 782,985 | 0 |
| `ReactorView::watch` | 764,681 | 3,936 |
| Runtime `PagePool::claim` | 734,160 | 720,896 |
| `EngineView::start_call` (fanout symbol) | 715,968 | 334,080 |

These are exclusive flat allocations; callees and APIs/pages are not added to
them. They are not whole-subsystem totals or upper bounds on a lane's possible
saving. In particular, outgoing-buffer allocation/zeroing can occur in callees.

The clearest next experiment is to investigate repeated complete Execution/Node
copies in `rrt/crates/cdk-rsx-takt/src/engine.rs`. Its current SHA-256
`5abccca57d986390749e82956f484f70af7686753bb69fad968173c5ecde2ccc` exactly
matches the profiled source archive. `execution` at line 236 and `node_entry` at
line 239 clone complete rows; `save_execution` at line 658 and `save_node` at
line 663 insert complete values. `process` at line 1182 and `start_call` at
line 1603 exercise this read/modify/save pattern. Existing `inspect_key` and
`edit_key` provide narrower infrastructure patterns. Any experiment must preserve
durable writes and release all guards before application callbacks, allocation
or destruction of displaced owning values. No persisted layout change or
memory-version edit is needed merely to investigate the call pattern.

[Exact original-operator/WABT proofs](control-profile-on4-bulk-proofs.json) bind
the captured bulk debits to installed operator offsets, independently of the
truncated physical-PC map. `save_node` contains a 432-byte copy executed 888
times and a separate 428-byte copy executed 888 times, costing 763,680 bulk I
together. `save_execution` has two 184-byte copies executed 888 times each,
costing 326,784 bulk I. `process` includes 400-byte and 432-byte copies executed
600 times apiece, plus further row-sized copies. These observations motivate
copy elimination; they do not prove which copies can safely disappear.

`PagePool::claim` has 11 `memory.fill` events totaling 720,896 bytes. Required
zero initialization and allocator ownership must remain intact. Two large
receive entries additionally allocate 1,084,800 and 1,211,454 static I to
`memcmp`; their exact caller paths deserve a later bounded study. With truncated
stacks, attributing all of that work to one key/comparison path would be an
inference, not an observed fact.

[Pair 3](control-profile-pair3-audit.json) remains preserved as a failed detail
capture. Its 256 MiB budget retained only two entries; the main timer's detail
and page/slice sets were omitted despite a reconciled ledger. Pair 3's matching
state/cycles and two recorded instruction totals do not prove complete trace
coverage. No absent detail is treated as zero work.
