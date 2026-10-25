Stable memory charging recheck, 2026-10-19
=======================================

**A repeated stable read is not automatically free.** In the pinned native
implementation, a read whose entire requested 4 KiB range was unaccessed in the
current execution reads the saved PageMap buffer directly into heap. A repeat,
or any request mixing previously accessed and unaccessed logical pages, copies
from mapped stable memory instead. That second path can pay the first stable
64 KiB access charge. Read/write bookkeeping, native page charges, heap-buffer
charges and the explicit API debit are separate state and costs.

This is an independent source review, with existing actual PocketIC evidence
rechecked rather than rerun. No simulator, production code, binary pin or build
changed. Exact source identities, newly fetched source hashes and the equality
check of all 22 saved calibration result objects are in
[source-verification.json](recheck-stable/source-verification.json).

| Source identity | Stable replacement and relevant difference |
| --- | --- |
| PocketIC 16.0.0, `fc21803c3c3a8dd452b3b58b959751c41fecb89c` | Baseline below. |
| PocketIC 16.1.0, `e9e42a6dd74acb9049017863e944cd5799be5b2b` | Replacement file is byte-identical to baseline. Heap helper uses the newer `Heap` wrapper; its caller supplies `Heap::unchecked`. |
| Observed deployed source, `4a0dbb9251df6da0b65ab7a4d35e9a9871f58510` | Replacement file is independently fetched and byte-identical to baseline; same newer helper wrapper. Deployment identity is the recorded dashboard observation, not an on-chain charge measurement. |
| Reviewed master, `ee8086a9773725fd1058832a9400297cf0990112` | Same nonzero helper selection and native tracker policy; moves `stable64_read/write` debit after zero-length return and preliminary bounds checks. See difference table below. |

The [pinned replacement](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/system_api_replacements.rs#L493),
[16.1 replacement](https://github.com/dfinity/ic/blob/e9e42a6dd74acb9049017863e944cd5799be5b2b/rs/embedders/src/wasm_utils/system_api_replacements.rs#L493),
[deployed-source replacement](https://github.com/dfinity/ic/blob/4a0dbb9251df6da0b65ab7a4d35e9a9871f58510/rs/embedders/src/wasm_utils/system_api_replacements.rs#L493)
and [master replacement](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L493)
are primary sources. Pin metadata records the sibling's historical identity as
`60344996`; sibling files were used only to locate paths. Current claims above
come from exact-commit cached or newly fetched source, not sibling working files.

**The native read/write path has two independent page geometries.**

| State | Granularity and role |
| --- | --- |
| Stable logical bytemap | One byte per 4 KiB stable page. Bit 1 means accessed; bit 0 means written. Reads set `2` by OR; writes fill `3`. This chooses the helper and enforces stable access/write quotas. |
| Stable native tracker | Independent 64 KiB accessed/dirty sets, initially empty per execution. A mapped read charges access once; a mapped first write charges access if needed and dirty if needed. |
| Heap native tracker | Its own 64 KiB accessed/dirty sets. Stable reads write heap destinations; stable writes read heap sources. Equal numeric heap/stable offsets are different memories. |
| Injected bytemap memory | Separate from both application memories; explicitly made read/write without a registered fault tracker. Its operations do not invent another application heap page charge. |

The [clean-page counter](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs#L1014)
counts unwritten and unaccessed logical pages separately. The
[read replacement](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/system_api_replacements.rs#L629)
uses the helper only when **all** requested logical pages are unaccessed, including
never written. The [write replacement](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/system_api_replacements.rs#L1093)
checks new access and new write counts, marks `3`, then copies heap to stable.
The embedder [registers heap and stable trackers](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder.rs#L394)
while [excluding the bytemap](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder.rs#L733).

For each first native access transition, the
[tracker](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs#L333)
charges all sixteen 4 KiB OS pages in the 64 KiB region. At the checked
[5,000-instruction OS-page price](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/subnet_config.rs#L141),
each transition is 80,000 instructions. First write on a cold mapped region pays
160,000; write after a mapped read pays another 80,000. These fees depend on
native faults and mode, not final byte inequality. An unchanged write still
faults; subsequent [dirty-page validation](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs#L564)
can narrow persistence without refunding the charge.

**The helper bypasses only the stable mapping.** The
[linker helper](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/linker.rs#L825)
passes the real application heap to
[`stable_read_without_bounds_checks`](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api/stable_memory.rs#L30).
That function validates the complete heap destination and calls
[`Buffer::read`](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/replicated_state/src/page_map.rs#L904),
which copies saved PageMap bytes into that heap range. It does not read the
tracked stable mapping. Its destination writes still fault normally; the saved
replica buffer is not another application heap source to price.

In 16.1, deployed source and reviewed master, the same helper obtains the slice
through `Heap::get_mut`. The [caller](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder/linker.rs#L286)
still constructs `Heap::unchecked`; its [check](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/interfaces/src/execution_environment/heap.rs#L16)
returns `Ok(())`. This wrapper does not establish an additional active heap quota
or alter native page-fault charging in those checked sources.

The following table concerns successful nonzero calls in `ModificationTracking::Track`,
with sufficient quotas and an already dirty heap buffer. Each sequence starts
with fresh native stable state unless its precondition says otherwise. Fees are
**stable tracking surcharges only**, excluding the API debit and caller work.
`p` and `q` are distinct 4 KiB pages in one 64 KiB region.

| Case | Path and incremental stable fee |
| --- | --- |
| First read `R(p)` | All logical pages unaccessed: helper, **0**. Stable native region remains cold. |
| Immediate repeat `R(p), R(p)` | Helper then mapped copy: **0, 80,000**. A third identical read adds **0**. |
| Neighbor read `R(p), R(q), R(q)` | Both initial reads use helper: **0, 0, 80,000**. If `R(p)` had already been repeated, `q`'s repeat adds **0**, because the native region is already accessed. |
| First read in next 64 KiB region | Still helper and **0** if every requested logical page is unaccessed; its repeat adds **80,000** if that native region is cold. |
| Mixed old/new logical pages | One mapped copy for the whole request. Charge **80,000 per still-cold native region actually read**, including the old logical portion if its prior helper did not map it. No helper exemption for just the new suffix. |
| First write `W(p)` | Heap-to-stable mapped copy: **160,000** on cold stable region; bytemap becomes accessed and written. |
| Repeat write `W(p), W(p)` | **160,000, 0**. A write to `q` also adds **0** native fee, though it consumes its own new 4 KiB logical quotas. |
| One helper read then write `R(p), W(p)` | **0, 160,000**. Logical read did not prepay native access. |
| Read, repeat, then write `R(p), R(p), W(p)` | **0, 80,000, 80,000**. This is the existing read-then-write calibration sequence. |
| Write then read `W(p), R(p)` | **160,000, 0**. The write prevents helper selection and already paid both native transitions. |
| One-byte request | Same transitions as larger in-region requests. Two bytes crossing a 64 KiB boundary can affect two regions; alignment and prior state matter. |

Add heap-buffer transitions separately. A cold heap destination for a stable read
adds 160,000 per region; an accessed but not dirty destination adds 80,000; an
already dirty destination adds zero. A cold heap source for a stable write adds
80,000 per region; an accessed source adds zero. Thus a cold-buffer stable write
can add 240,000 across one heap and one stable region; there is no unconditional
two-times fee or two-times copy-length debit. Different buffers on repeats can
introduce new heap fees. Source/destination alias shortcuts for heap-to-heap
`memory.copy(a, a, n)` do not carry over to these distinct memories.

**Quotas and instruction charges must remain separate.** Quotas count newly
accessed/written **4 KiB logical pages**, even for helper-exempt reads or a new
logical page in an already charged 64 KiB region. Repeats consume no additional
quota for the same class. Reads check access quota before marking and copying;
writes check access then dirty quota before marking and copying. Failed quota
checks do not touch payload memory. Pinned
[defaults](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/embedders.rs#L92)
are 2 GiB of logical pages for each regular-message limit, 8 GiB for install/upgrade,
and 1 GiB for query limits; the
[API-type selection](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L1937)
selects those limits independently of dirty-tracking mode.

The ordinary explicit replacement debit is **`length + 20` instructions** for
valid nonzero read/write calls in all four identities. The
[20 constants](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api_complexity.rs#L100)
are byte-identical across all four. Replacement installation
[follows ordinary Wasm metering injection](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs#L1585),
so do not also charge every instruction in the replacement body or add another
generic bulk-copy debit to its explicit length debit. Caller instructions and
native tracking fees remain chargeable.

| Boundary case | Pinned 16.0 / 16.1 / deployed source | Reviewed master `ee8086a9` |
| --- | --- | --- |
| `stable64_read/write`, zero length | Debit **20**, return before bounds/bytemap/copy. No page touch, even for invalid addresses. | Return before explicit debit and before bounds/bytemap/copy. No page touch. Caller cost still exists. |
| Nonzero invalid stable range/overflow | Explicit debit occurs first, then trap before bytemap or payload copy. | Preliminary stable range checks trap before explicit debit. |
| Nonzero heap address or length above configured address ceiling | Explicit debit occurs first, then trap before bytemap or payload copy. | Preliminary address checks trap before explicit debit. |
| Nonzero range within address ceiling but beyond actual heap length | Helper validates full heap destination; mapped `memory.copy` enforces actual memory bounds. Payload copy cannot succeed. The replacement may already have marked bytemap; the failed execution rolls that state back. | Same distinction: the preliminary ceiling checks are not the full heap-range check. Explicit debit precedes the eventual range failure. |
| Nonzero access/write quota failure | Explicit debit already occurred; no payload copy. | Same for requests passing preliminary checks. |

The source difference is preserved in
[master-stable64-debit.diff](recheck-stable/master-stable64-debit.diff).
These debit-order changes concern `stable64` replacements: the 32-bit
`stable_read/write` replacements still debit before the zero-length return in
reviewed master. The `length + 20` statement above describes valid sizes; do not
apply ordinary integer arithmetic to adversarial overflowing sizes in older
injected code or infer an exact failed-call total from this table.

**Reset is per execution attempt, not per function or API call.** The executor
[creates a new instance](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_executor.rs#L647),
with a fresh injected bytemap, new native trackers and
[reset quota globals](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder.rs#L567).
Persisted stable bytes do not make its first read logically accessed in the next
entry. New updates, callbacks and cleanup executions start over; ordinary calls
within one execution do not. DTS
[waits and resumes the existing worker](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/canister_sandbox/src/dts.rs#L325),
so all these sets survive a slice. An aborted and restarted attempt starts fresh;
committed canister counters cannot recover discarded attempt work.

Dirty tracking is also API-specific. Pinned
[`modification_tracking`](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L708)
uses `Ignore` for ordinary replicated/nonreplicated queries and inspect-message,
so native writes pay access only there. Composite queries and their callbacks
and cleanup use `Track`; calling every query dirty-free is incorrect. The stable
logical bytemap and stable write-quota bookkeeping remain separate from that
native mode choice.

**Existing measurements support the nonzero truth table.** In both releases the
same uninstrumented Wasm produced the following body Counter0 spans, in two
separate updates per case, with the heap buffer dirtied before each measured
sequence. Argument handling, prewarm and reply were outside these spans.

| Saved case | Body instruction sequence |
| --- | --- |
| Read 1 byte at stable 0 twice, 4096 twice, 65536 twice | **255, 80,255, 255, 255, 255, 80,255** |
| Write the same address sequence | **160,260, 260, 260, 260, 160,260, 260** |
| Read twice, write twice, read twice at stable 0 | **255, 80,255, 80,260, 260, 255, 255** |
| Read 1 byte at 65532; read 8 bytes there twice | **255, 160,262, 262** |

The last row first marks one logical page through the helper, then the mixed
8-byte range crosses 64 KiB and maps two cold stable regions. Exact requests,
repeated-entry rows and comparison are in
[pic16-results.json](calibration/pic16-results.json),
[pic161-results.json](calibration/pic161-results.json) and
[comparison.json](calibration/comparison.json). These establish the charged
differences for those bodies, not an exact complete-call total. Zero-length,
invalid-range, quota-exhaustion and master debit differences in this report are
source-derived; no new run is claimed.

A stable simulator therefore needs the 4 KiB logical bytemap and separate native
64 KiB accessed/dirty state for each application memory, reset at the actual
execution boundary. A heap-only placement simulator may explicitly exclude
stable calls; a simulator claiming stable costs cannot use a flat first-logical-page
fee or assume the second stable read is always free.
