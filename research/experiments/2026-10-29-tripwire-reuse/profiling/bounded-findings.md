# Bounded profile findings

These are diagnostic observations of the preserved candidate `e5a830308f73e76b6d74def7a20195bb839047f9`, installed Wasm `04651408df266006f026aaef8f73eb0e7e9ba19963fe08c1183f30fd3fba3071`, on the original benchmark PocketIC binary `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. They do not replace the complete Heavy16 runs. The diagnostic uses 16 roots, four canisters and bounded profile windows; its exact physical-attempt mix is recorded in each raw trace. The preserved guest was installed after the original 1,001 build-input/output files were verified. Later live source edits were not rebuilt into this guest.

## Start: schema constant opens a read-only region

The two profiled `start` executions in `candidate-small-03/round1-xp3jw-ot777-77777-aaaaa-cai.json.gz` report 985,252 and 660,095 instructions, including 960,000 and 640,000 heap page instructions. Their argument-copy aggregates are six calls/152 bytes and five calls/151 bytes. The static, dynamic, API and page-detail sums each exactly equal their respective ledger components; both ledgers reconcile with zero unexplained instructions.

Both executions first access heap region 17 in original function 1141, `ingress::response`, body offset 207/operator 89. The mapped native-fault origin identifies installed Wasm offset `0x10c709`: `v128.load` from absolute heap address 1,131,240 (`0x1142e8`). The next store writes these 16 bytes into reply header offset 8. Official WABT disassembly and formatted Data-section output show that the loaded bytes are exactly the AdmissionPacket schema `15a91c7eaa98eace289d517b77a71974`, also present in the canonical `tripwire-ingress.json` manifest. This confirms a schema-constant access, rather than a CurrentSource trait-vtable access.

Both executions also first access read-only heap region 26 in original function 1031, `scheduler::Lease<WorkPriority>::changed`, body offset 192/operator 84. Its operator is an `i64.load` at offset 16 from the wake trait-object vtable, before another vtable load and an indirect call. That scheduler path exists in the original Wire implementation too. A matched Wire diagnostic is required before treating this region as an additional Tripwire charge: identical logical code can touch different regions after link-layout changes.

The first-fault site identifies the instruction that opens a region during this attempt, not every later user of the region. These two start samples alone do not prove that all 18,000 ingress attempts incur the same schema-origin charge. The full-run aggregate and a matched control capture remain separate evidence.

The schema write originates from `Builder::new` copying the 16-byte schema into header bytes 8..24. A focused code-generation change could test immediate schema emission. Rust scalar writes do not guarantee immediate Wasm instructions: the compiler can combine constants into another vector load. Inspect the resulting installed disassembly and actual page charges before claiming that such a change removes a region. The confirmed site does not justify a broad Source-dispatch redesign.

## Timer: complete flat accounting, incomplete stacks

`candidate-small-04/round2-xp3jw-ot777-77777-aaaaa-cai.json.gz` contains a profiled global timer and internal timer executor. The internal executor's sequence 10 totals 5,415,738 instructions:

| Component | Instructions |
| --- | ---: |
| Static Wasm | 2,482,577 |
| Dynamic Wasm | 835,550 |
| System APIs | 497,611 |
| Heap page fees | 1,600,000 |

All four detail sums equal the ledger; it reconciles with zero unexplained instructions. This executor makes one `msg_arg_data_copy` call for 16 bytes. Its API work instead includes three outgoing `call_data_append` calls, 128 time calls and 115 performance-counter calls.

The largest flat static-plus-dynamic function charges are:

| Function | Instructions | Non-inlined entries |
| --- | ---: | ---: |
| Fanout EngineView::process | 328,224 | 100 |
| Fanout EngineView::save_node | 231,184 | 200 |
| Global transient AllocatorHeap::allocate | 160,741 | 580 |
| Nyxus AllocatorHeap::allocate | 149,933 | 501 |
| Page pool::claim | 131,768 | 2 |
| Transient::slots | 129,808 | 1,657 |
| Global transient AllocatorHeap::release | 128,042 | 503 |
| Fanout EngineView::save_execution | 126,919 | 152 |
| Fanout EngineView::start_call | 119,328 | 48 |

These charges exclude API and page components. Entries are hits of original entry-weight blocks, not arbitrary block hits. They identify emitted function entries, not allocation sizes, object lifetimes or fully expanded/inlined source call sites. Paired control profiles are needed for differential optimization conclusions.

## Receiver and ACK: actual copy calls, allocation entries and page openers

Capture 05 profiles eight attempts on one canister, reaching the requested receive and peer-ACK paths. The second window is `candidate-small-05/round2-xp3jw-ot777-77777-aaaaa-cai.json.gz`, encoded SHA-256 `cd34da442db0c661af8c8fd91f1bb86181053545af4552ec67b5e84cdd255785`, raw SHA-256 `d4361e40db2f694d02c0662a023f70cebeaee448070e404b6d3e54a625c24ad1`. Its trace is not truncated and reports no dropped executions. All eight profiled ledgers reconcile with zero unexplained instructions; each static, dynamic, API and page-detail sum matches its ledger component.

| Sequence and entry | Complete instructions | Heap page fees | Argument-copy calls | Argument-copy bytes |
| --- | ---: | ---: | ---: | ---: |
| 7 reactor_receive | 1,581,373 | 1,360,000 | 52 | 3,346 |
| 8 reactor_receive | 1,426,794 | 1,200,000 | 52 | 3,346 |
| 9 reactor_receive | 1,278,202 | 1,200,000 | 16 | 885 |
| 10 peer ACK callback, table 2372 | 1,388,618 | 1,360,000 | 1 | 42 |
| 11 peer ACK callback, table 2372 | 1,407,964 | 1,360,000 | 1 | 42 |

The 52 receiver calls cost 26,000 instructions in API base charges plus 3,346 byte instructions. The four-frame receiver has 16 calls, costing 8,000 base plus 885 bytes. The pattern is consistent with four initial header/table reads plus three reads per admitted frame; the profile counts alone do not establish the exact source offsets, non-overlap, or full argument size.

Receiver sequences 7/8 enter `SharedFrame::from` 16 times and the Nyxus transient allocator 86/84 times; sequence 9 enters them 4/22 times. Global transient allocator entries are 22/21/9 respectively. These are emitted allocator-function entry counts, not a complete allocation object/size log. The largest receiver flat charges include the Nyxus allocator, ReactorView::receive, Host::receive, SharedFrame::from, transient slots, memcmp and BatchRef::materialize. That supports focusing on per-admitted-frame reads and ownership construction. Authentication, version, sequence, duplicate and admission checks must remain ahead of payload fetch and retention.

ACK sequence 10 spends 1,360,000 of 1,388,618 instructions on heap pages; sequence 11 spends 1,360,000 of 1,407,964. Each makes only one 42-byte IC copy. Bulk argument-copy CPU is therefore not the principal ACK cost in these samples.

Both ACKs first access read-only region 26 in `transport::tripwire::decode_ack`, original function 3177, body offset 398/operator 165. Official disassembly identifies `i64.load` at installed offset `0x1a115d`, loading vtable slot 40 from constant pointer 1,752,920. Official Data/Elem output resolves that exact vtable to `SliceSource as Source`: size 16, alignment 8, len function 3573, is_empty 3580, copy_range 3756 and copy_range_uninit 3757. This is direct evidence for a SliceSource dynamic-dispatch page opener; it is a different cause from the ingress reply-schema load.

It is **not** proof that removing Source dispatch removes that region's fee. Both ACKs also execute original `Lease::publish` block 60162, body range 151..247, once. It contains the wake-vtable load at body offset 196 that first opens region 26 in receiver samples. Later accesses can keep a region charged after its first opener is removed. A candidate's ordinary compiled page sets and complete workload totals must decide the actual saving.

Both ACKs first access region 17 in an inlined Store::with/write_frame specialization, original function 3168, body offset 420. The exact operator is a dynamic-vtable `i64.load` at offset 16. Its concrete vtable type/address cannot be recovered from this page-origin record alone. Receiver region 17 similarly opens at a dynamic-vtable alignment load in original function 3164/body 487. No approximate source line or concrete type is inferred for these sites.

Receive sequences 7/8 have truncated stack details; sequence 9 and both ACKs have untruncated stack lists. The module origin map remains truncated for all of them. Direct complete flat charges and individually mapped first-fault sites are usable; this does not make every frame/PC attributable. A matched Wire profile was not available for this review, so the candidate-only observations cannot establish the cost difference of any individual allocator or region.

## Quality and reproducibility

The first two diagnostic attempts retained no usable origin dictionary. Their API/ledger aggregates can be checked, but raw instrumented function indices and PCs must not be mapped directly through the ordinary installed Wasm's function-name table.

Capture 03 raises the per-module origin capacity to 1,048,576 ranges and the trace limit to 256 MiB. Its first window retains mapped origins for the two read-only start regions above, but the module origin map remains truncated. Its second window retains the timer ledger but drops the detailed block/API lists. That timer window must not support function/API-count claims. The first window alone records 255,932,592 estimated retained bytes; a small retained limit can be consumed largely by the module dictionary.

Capture 04 uses 512 MiB. Its timer executor has `truncated=false`, `module_origin_map_unavailable=false`, and complete block/API/page sums, but `module_origin_map_truncated=true` and `stack_details_truncated=true`. Direct flat original-function accounting is usable; missing mapped frames and complete inclusive stack attribution are not. Exported profile flags, detail sums, trace loss counters and ledger reconciliation must all be checked per execution. A complete ledger alone does not imply complete detail lists. Persisting then clearing old trace windows can limit retained execution details; increasing an origin-map limit requires the setting before module compilation.

The local profiler also has fixed per-execution limits of 2,048 unique stacks, 8,192 stack-charge keys, 16,384 stack observations and 20 frames. Increasing the retained trace budget does not remove those limits. Smaller diagnostic work can help capture complete stacks, but it changes the diagnostic workload and must stay distinct from full-run qualification.

A scan of all 12 files available in capture 04 found that the profiled attempts are starts or global-timer/internal-timer pairs. The two-execution budget is consumed before receiver and ACK work. Advancing virtual time by 600 ms before every selected tick repeatedly prioritizes the timer pair; the mere presence of unprofiled receiver rows is not receiver profiling. A next targeted capture should arm after a send tick and perform a drain tick without advancing virtual time, then verify its actual method mix. The existing `profile-instance-step.py` asserts `round_millis > 0`, so a zero-advance tick requires the direct API/JS operation rather than passing zero to that helper.

Reproducible reductions were written only beside the raw captures, without modifying them:

- `extract-profile-review.py` reads a saved trace and an exact installed-Wasm function-name mapping. It checks module-hash equality and emits detail sums, flags, API aggregates, flat function charges and mapped page origins.
- `candidate-small-03-start-review.json`: SHA-256 `b25e01139c980d6153850c60c7b14e88f59aa7211ab1a9e1046eee017da5ed01`.
- `candidate-small-04-timer-review.json`: SHA-256 `8bacd7ed63c5f2e6756f4db75ecdc6da2bcb3acf1fc5b9843005e52f58590b47`.
- `start-selected-wasm-sites.json`: SHA-256 `6427ba6d3bc2953566eec07ee51532356389b1dc3792d1582e97cbe343f20cf6`; includes exact official WABT executable/version/hash, installed Wasm hash, selected disassembly and the schema-byte match.
- `candidate-small-05-receive-ack-review.json`: SHA-256 `05c4d5df8ad7f2c3f1d829415d379c86bec14da6434dbf2cfc2aa90be3bce957`.
- `ack-selected-wasm-sites.json`: SHA-256 `fc59d1fec0be212c6fd39de3d5adb160369c0a19699b5b3baad480a50245deb3`; includes exact official disassembly, vtable slots/Elem resolution and the later wake-block hits.

The reductions include each original raw/encoded trace hash. They are derived review artifacts, not replacements for the raw trace and capture receipts. No more captures were requested by this reviewer after the successful bounded receiver/ACK window.
