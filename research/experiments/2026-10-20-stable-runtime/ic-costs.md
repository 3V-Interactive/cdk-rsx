# Stable64 costs on the pinned PocketIC 16.1 fixture

Stable memory copies are real copies on every API call. For every successful
**nonempty** `stable64_read` or `stable64_write`, the inspected implementation
explicitly charges `20 + requested_length` instructions. Repeating the same bytes
does not remove this charge. Tracking costs are separate and depend on the
execution's previous accesses, both in stable memory and in the heap buffer.

The pinned executable confirms this with 44 diagnostic cases, 132 measured
updates and three identical instruction vectors per case. This is a System API
probe, not a qualification of the new allocator, collections or Heavy16 runtime.

## Evidence identities

| Evidence | Identity | Scope |
| --- | --- | --- |
| Measured server | PocketIC `16.1.0`, SHA-256 `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c` | Actual Linux application-subnet measurements at `http://127.0.0.1:42653` |
| Read-only IC checkout | `/srv/shared/ic`, HEAD `ee8086a9773725fd1058832a9400297cf0990112`, branch `pocketic-memory-access-tracing` | Source explanation; file hashes in [ic-source-pins.json](ic-source-pins.json) |
| Probe source | [probe.wat](../../../ver1/canisters/stable-meter-probe/probe.wat), [run.mjs](../../../ver1/canisters/stable-meter-probe/run.mjs) | Direct wasm64 ABI; no SDK wrapper, allocator or generated profile code |
| Measurements | [probe-results.csv](probe-results.csv), [probe-receipt.json](probe-receipt.json) | All interval vectors, exact artifact/source hashes and configuration |

The executable's build revision was not recovered. Do not relabel this source
checkout as a proven build receipt for that binary. Ten of the twelve pinned
source files exactly match HEAD. `wasmtime_embedder.rs` and `wasm_executor.rs`
have local heap-trace instrumentation; stable tracker selection is unchanged. Source mechanisms
below explain independently measured behavior on the pinned binary.

The probe uses one owned PocketIC instance, subsequently deleted. It neither
clears shared traces nor stops the shared server/viewer. Install commits 2 MiB of
nonzero stable source data. An untimed no-op update precedes the measured
sequence. There are no warmup calls between measured calls. Heap targets start
at 64 KiB; arguments and reply occupy the already-dirty region zero. Explicit
heap warming is shown as its own measured operation, outside the following API
interval. The pinned runner records each case's operations; a warm interval is not a
complete-call result.

## Three different page units

| Unit | Role |
| --- | --- |
| 64 KiB | Public `stable64_grow`/Wasm growth page |
| 4 KiB on this Linux replica | Stable bytemap entry, PageMap page and stable accessed/dirty limit accounting |
| 64 KiB | Deterministic native-memory tracking region, for heap **and** mapped stable memory |

The public API guarantees that growth adds zero-filled pages and that read/write
copy the exact requested range. Stable memory survives upgrades, including
upgrades using heap KEEP. These public semantics do not prescribe the
instruction schedule or a directly dereferenceable stable pointer.
[IC system API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#stable-memory)

In source, `list_memory_infos` supplies both heap and stable memory to the
deterministic tracker. Its comment explicitly distinguishes stable bytemap
limits from native page-fault charging. The bytemap has its own untracked
read/write mapping; updating a bytemap byte does not itself acquire a charged
heap/stable tracking region.
[Tracker selection](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder.rs#L430)

The tracker charges the default 5,000 instructions for each constituent Linux
OS page when a 64 KiB region is first mapped, and again when first dirtied:
`16 * 5,000 = 80,000` for access, plus `80,000` for dirtying in an update.
The probe independently verifies the same rule for stable memory, rather than
assuming the known heap rule applies to it.
[Deterministic tracker](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/memory_tracker/src/deterministic.rs#L330),
[default charge](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/config/src/subnet_config.rs#L142)

## What each stable call actually does

For a nonempty read, the replacement checks the stable range and counts source
4 KiB pages whose accessed bit is still clear. If **all** pages in the requested
range were untouched this execution, it marks them read and calls
`stable_read_first_access`. That helper copies from the persisted PageMap buffer
directly into the heap destination. It avoids mapping the native stable source.

If **any** source page was already read or written, the entire read instead uses
native `memory.copy` from injected stable memory. It can then acquire the stable
64 KiB access charge. This includes disjoint byte ranges within the same 4 KiB
page. Conversely, a first read of a different 4 KiB page can still use the helper,
even inside an already-mapped stable 64 KiB region.
[Read replacement](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L491),
[first-read helper](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder/system_api/stable_memory.rs#L25),
[PageMap copying](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/replicated_state/src/page_map.rs#L906)

A write marks the covered 4 KiB pages read and dirty, then always copies from
heap into native stable memory. It has no analogous bypass. A first write to a
stable 64 KiB region therefore pays both access and dirty charges. Identical
bytes still count as a write: the probe's source and committed destination are
both initially `0x5a`, yet the first write pays the same charges.
[Write replacement](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L972)

The API copies do not borrow a stable pointer into application code. Repeated
reads overwrite the heap buffer again, and repeated writes observe the current
heap source. Two probe cases mutate the heap between calls and check the result,
in addition to measuring the byte-cost slope.

Heap buffer effects are independent. A read writes its heap destination:
a cold destination region adds 160,000 in an update; an already-read region
adds the remaining 80,000 dirty charge; an already-dirty region adds neither.
A write reads its heap source: a cold source adds 80,000, and a read/dirty source
adds neither. Moving to a different buffer can reintroduce these charges even
when the stable addresses are identical.

## Meter formulas

For successful in-bounds update calls with `n > 0`, the source-backed model is:

```text
stable_read = W_read + (20 + n)
              + 80,000 * newly_accessed_heap_destination_regions
              + 80,000 * newly_dirtied_heap_destination_regions
              + 80,000 * newly_mapped_stable_source_regions

stable_write = W_write + (20 + n)
               + 80,000 * newly_accessed_heap_source_regions
               + 80,000 * newly_mapped_stable_destination_regions
               + 80,000 * newly_dirtied_stable_destination_regions
```

`W` is the submitted application's metered Wasm work, including calling,
decoding, allocation and any instrumentation. `newly_mapped_stable_source_regions`
is zero on the wholly-untouched-4-KiB first-read path. Otherwise it counts newly
mapped 64 KiB native source regions across the **entire** requested range.
Access and dirty sets are execution-local; they are not host CPU cache state.
Already paying an access fee does not imply that the dirty fee was paid.

For a nonempty range `[a, a+n)`, candidate 64 KiB regions run from
`floor(a/65536)` through `floor((a+n-1)/65536)`, and the stable bytemap uses the
same formula with 4096. Previous accesses determine which candidates are new.
These are different sets: a stable first read updates 4 KiB accessed bits without
necessarily mapping a 64 KiB native region.

Do **not** add another `100 + n` bulk-copy charge for the injected stable copy.
IC first meters submitted Wasm and only afterwards replaces stable imports.
The generated bounds checks, bytemap scan, and native copy are not recursively
metered as ordinary submitted Wasm. The explicit `20 + n` decrement supplies the
API copy charge. An additional `memory.copy` or `memory.fill` emitted by our own
application is separately metered and can acquire its own page charges.
[Instrumentation order](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/instrumentation.rs#L1586),
[explicit overheads](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder/system_api_complexity.rs#L100)

Zero-length stable64 read/write return before the explicit `20 + n` decrement
and access tracking. They still incur the caller's Wasm work. The formulas above
deliberately exclude `n = 0`, traps, and failed calls.

The first/dirty sets and stable bytemap start anew for each execution. They do
not reset on each API call, scope, collection operation or timer read. An actual
callback is another execution; a helper called synchronously is not. A DTS round
boundary does not by itself create a new message execution. The probe repeats
the same sequences in separate updates and observes the same initial fees every
time. Source constructs fresh memory trackers in `new_instance`; these ephemeral
tracking sets are not persisted canister bytes.
[Instance construction](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder.rs#L466)

## Exact measured intervals

The probe timer contributes its second performance-counter charge of 200 plus
small fixed Wasm dispatch/call work. For this exact probe, a warm nonempty read
is **`239 + n`**, a warm nonempty write is **`244 + n`**, and the no-op span is
206. These constants are probe-specific, not universal API overheads. The API
overhead is the separately pinned `20 + n`. The measured length sweep covers
1, 8, 32, 256, 1,024, 4,096, 8,192 and 65,536 bytes and verifies these warm
formulas on every repeated sample. Zero-length read/write spans are 219/224.

| Update interval, eight-byte API calls unless specified | Measured instructions in execution order |
| --- | --- |
| Read same stable bytes; destination already dirty | `247, 80,247, 247, 247, 247, 247` |
| Read disjoint bytes of same stable 4 KiB page; dirty destination | `247, 80,247, 247, 247, 247, 247` |
| Read six untouched stable 4 KiB pages in one 64 KiB region; dirty destination | `247` each |
| Read six untouched stable 64 KiB regions; dirty destination | `247` each |
| Read same bytes; cold reused heap destination | `160,247, 80,247, 247, 247, 247, 247` |
| Read untouched stable 4 KiB pages into six cold heap 64 KiB regions | `160,247` each |
| Read straddling two stable 64 KiB regions; dirty heap destination | `247, 160,247, 247` |
| Write same stable bytes; source already read | `160,252, 252, 252, 252, 252, 252` |
| Write six distinct 4 KiB stable pages in one 64 KiB region; source read | `160,252, 252, 252, 252, 252, 252` |
| Write six distinct stable 64 KiB regions; source read | `160,252` each |
| Write same stable bytes; cold heap source | `240,252, 252, 252, 252, 252, 252` |

A first read bypasses native source mapping but marks its source accessed.
The second overlapping read then maps it; subsequent reads are warm. This
explains the apparently unusual cheap/expensive/cheap read sequence without
claiming that every stable read pays 80,000.

With a dirty heap destination, a header read of 8 bytes followed by 256 payload
bytes in the same stable 4 KiB page costs `247 + 80,495 = 80,742`. One bounded
264-byte read costs 503: **80,239 fewer instructions in these intervals**.
This includes one removed timer/dispatch interval and one removed API overhead;
it is not a universal 80,239 saving at application level.

Reading 8 bytes at offset 4096, then the mixed touched/untouched range
`[0,8192)`, costs `247` then `88,431`; its overlap selects native copy for the
whole range. Reading the entirely untouched `[8192,16384)` afterwards costs
8,431. The extra 80,000 is not a per-4-KiB source fee.

## Growth

`stable64_grow(0)`, successful `grow(1)`, successful `grow(256)` and a deliberately
failed oversized grow all measure **329 instructions per probe interval**.
The harness asserts the resulting page count: repeated successful growth moves
capacity from 256 to 4,882 pages; failure leaves it unchanged. No linear
per-page or per-byte instruction charge appears in these tested sizes.

Source charges the native helper a fixed 100 and performs resource admission,
then injects `memory.grow` after ordinary Wasm metering. Do not additionally
charge the submitted-Wasm `memory.grow` weight of 300 for this injected grow.
Growth reserves zero-filled address capacity; it does not eagerly copy or dirty
all new regions. Accessing/initializing them later can pay the ordinary charges.
Growth still consumes subnet capacity and can encounter cycle reservations,
freezing constraints or allocation failure; this probe establishes instruction
costs, not free storage or a guarantee of success.
[Grow helper](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder/linker.rs#L1071),
[growth admission](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder/system_api.rs#L3507)

## Implications for the stable runtime

1. Reserve stable capacity without clearing all unused capacity. Initialize only
   bytes made live. Fresh growth supplies zeroes; recycled storage requires its
   own explicit initialization/extent contract.
2. Read initialized authority and node bytes once where their bounded layout
   permits. Avoid repeated header/payload reads in one 4 KiB page. Keep decoded
   snapshots private to their access scope so rereads do not reacquire copies.
   Distinct records packed into the same 4 KiB page still share its accessed
   bit. Earlier allocator anchor reads can also map a 64 KiB region before a
   collection reads it. Do not multiply the isolated header/body saving by every
   node read; actual execution order determines the mapping savings.
3. Reuse a bounded heap scratch buffer when safe. It amortizes heap access/dirty
   fees within an execution, but every stable API call still copies `n` bytes.
   Reuse across messages does not preserve the execution-local page charge.
4. Co-locate metadata that is actually written together. Six tiny writes within
   one stable 64 KiB region share one 160,000 tracking fee; six remote regions
   pay six. Ownership and safe bounds remain separate from placement.
5. Avoid publishing an unchanged or oversized module snapshot on each short
   mutable guard. Fixed codecs make the path simple, but writing a 64 KiB record
   still copies/charges 65,536 bytes every time. Group business mutations within
   one guard and measure the actual saved extent and number of publishes.
6. Keep read-only snapshots from taking ownership of persisted collection
   allocations on drop. Writes, retirement and conversion must remain explicit
   owner actions; transport work and native references still need quiescence.
7. Validate the exact stable root/format contract before decoding offsets after
   upgrade. Stable survives independently of heap KEEP; fresh transient services
   are not evidence of fresh stable storage. A failed late conversion should
   roll back both stable bytes and retained directory/child changes.

These are design constraints and testable expectations. The selection gate
remains complete matched Heavy16 work, including wrapper instructions, transient
heap footprints, callbacks, draining, latency, memory and recovery. A stable move
can reduce scattered heap accesses while adding copies, decoding and guard
publication; this diagnostic alone does not establish its net workload benefit.

The first allocator/Store review proposes one combined small-record read through
a bounded stack workspace, and Store snapshots held under the existing native
Data/DataMut guard. The borrow lifetime correctly prevents retirement during an
edit. The workspace can introduce zeroing and an additional application copy;
the bridge's per-guard Vec can introduce allocation/zeroing and an unconditional
fixed-size publish. Check the emitted Wasm and measured workload before treating
either path as a net win. A correctly initialized byte buffer is required: an
ordinary `&mut [u8]` read contract does not authorize forming such a slice over
uninitialized `MaybeUninit` storage.

The formulas describe replicated updates with modification tracking enabled.
Source's ignore-modifications mode charges access without the matching dirty
fee, so do not transfer these update totals onto non-replicated queries. The
probe does not measure queries, DTS suspension, wall time, cycles, scheduler-only
round accounting, dirty-page limits or the upgraded SDK lifecycle. Heap traces
alone would not prove the stable source charges; the controlled interval deltas
and the separately pinned stable implementation are the evidence here.

## Final workload check

The final stable RRT artifact `3080b0ed` completes the same Heavy16 business work
as native control `d24e6087`, with no traps, exact workflow/block counts and a
drained maintenance tail. It is a substantial performance regression:

| Finished replicated work, including ordinary maintenance | Native | Stable |
| --- | ---: | ---: |
| Total instructions | 105,190,233,309 | 2,211,971,170,483 |
| Included heap tracking charges | 61,361,120,000 | 57,697,520,000 |
| Instructions after heap tracking | 43,829,113,309 | 2,154,273,650,483 |
| Complete rounds | 49 | 349 |
| Peer calls | 2,434 | 10,518 |

The total is **21.03 times native** despite lower heap charges. Archived source
comparison verifies identical scheduler production code, controller continuation
policy, root configuration and 500-million-instruction budget. Stable's 3,822
budget yields match its 3,822 `reactor_turn` continuation entries; native has no
such yields. Stable deliberately encodes transport batches before queuing the
deferred future so lazy stable values remain inside their active provider frame;
native encodes inside the future. Business work and configured policies match,
while execution phase, batching and entry counts differ.

The remainder includes untraced stable access/dirty fees as well as copies,
codecs and other instructions. These heap-only traces cannot divide the
regression among those causes. The [independent review](stable-heavy16-ic-review.json)
pins both artifacts, all 542 archived stable source inputs, all 16 raw trace
hashes, exact work, signed deltas, source-policy comparisons and scope limits.
The exact final artifact repeats the instruction/function totals, per-canister
capacities/counts and capacity bound of earlier candidate `fa431f1d`; its own
public application lifecycle also passes. The final identity/equality review is
recorded separately within that receipt, preserving the earlier raw audit.
The stable runtime's lifecycle and ownership tests pass; this candidate does not
establish a workload performance benefit.

The measured capacities also give a useful upper bound. Let `N_i` be canister
`i`'s `reactor_turn` entry count and `C_i` its final stable capacity in bytes.
Charging every final stable region both access and dirty on every turn gives
`sum_i(N_i * ceil(C_i / 65536) * 160000) = 189,923,840,000` instructions.
Successful updates cannot shrink stable capacity, and neither API calls,
collection scopes nor DTS slices reset the native tracker within an execution.
The injected bytemap has no separate native page tracker. This is deliberately
loose: first reads and partially visited regions can only lower the charge.

The 3,822 turns consume 1,911,331,131,037 instructions, including 7,037,760,000
measured heap charges. Subtracting both the measured heap charge and that maximum
stable charge leaves **at least 1,714,369,531,037 instructions (89.695%) outside
these two page-fee classes**. Explicit API byte-copy charges, growth charges,
codecs, collection operations and ordinary Wasm remain in that lower bound; it
is not pure computation. Profile those operations and copied extents before
attributing the dominant turn cost to first-touch placement. The independent
review records the per-canister capacities/counts and source assumptions.
