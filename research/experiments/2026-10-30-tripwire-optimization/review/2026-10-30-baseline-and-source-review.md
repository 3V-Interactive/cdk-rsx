# Heavy16 optimization review — 30 October 2026

The frozen control independently reconciles. This reviewer ran no Cargo command,
builder, server, canister or benchmark. The review reads exact indexed artifacts
and raw trace shards and writes only dated evidence in this directory.

The measured control is factory `74097538053e61286544fc120b5d3518e52181f0`,
SDK `54d7c40cd69aaa6d0c97fa84f780515a500a6c03`, installed Wasm
`ae0023042551eaec4a45bb153853d0147716d5db9d9c73463e956e03b85b03ae`
(3,644,159 bytes), with frozen PocketIC
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Main SDK `74b4e6c` adds only documentation/tests to the measured SDK; that does
not rename the measured artifact.

[The independent audit](baseline-raw-audit.json) rehashes all 1,648 explicitly
indexed gzip/raw shards, 994 archived source payloads and 18 listed artifact
outputs. All 44,252 trace rows reconcile with the completed summary. No dropped
execution/instruction count or capture truncation is present. There are 25,073
finished replicated entries and 19,179 discarded query entries. The latter are
reported separately. Finished entries do not prove absence of aborted DTS
attempts or cover scheduler-only billing.

| Finished replicated scope, including maintenance | Instructions | Included page instructions | Other instructions by subtraction |
| --- | ---: | ---: | ---: |
| Ingress `start`, 18,000 entries | 13,267,370,251 | 12,896,160,000 | 371,210,251 |
| Timer executor, 856 entries | 45,212,570,664 | 9,514,000,000 | 35,698,570,664 |
| `reactor_receive`, 2,428 entries | 10,425,093,012 | 6,665,360,000 | 3,759,733,012 |
| Transport reply callback, 2,428 entries | 13,008,342,858 | 12,476,320,000 | 532,022,858 |
| Global timer, 505 entries | 323,189,947 | 310,880,000 | 12,309,947 |
| Timer reply callback, 856 entries | 458,943,277 | 456,320,000 | 2,623,277 |
| Total | 82,695,510,009 | 42,319,040,000 | 40,376,470,009 |

Callback indices 1929/2376 identify transport/timer roles in this artifact only.
The timer executor contains 88.4% of the non-page remainder. That remainder
still includes API, copy and runtime work; it is not isolated CPU cost. Ingress
and transport replies contain 25,372,480,000 included page instructions together.
In 16,848 of 18,000 ingress entries, the exact geometry is five accessed and four
dirtied 64 KiB regions. Whole-call repeated placement cost merits investigation,
but these totals do not identify individual objects or faulting instructions.
The control has no instruction-profile module dictionary, so it cannot provide
fine source stacks retrospectively.

Every recorded row satisfies exactly:

`page_access_instructions = 80,000 × (accessed64 + dirty64)`.

This uses the actual frozen server's captured rules and effective configuration:
4 KiB OS pages, 64 KiB charged regions and `scheduler.page_overhead=5000`.
The preserved explain document is
`playground/tripwire-heavy16-20261029/profiling/pocket-ic-explain-frozen6a.json`,
SHA-256 `bc0db6fdf63d0a2e237f57f7505f845d83e23f203eaaffbcb498be3142b34229`.
Its `ic.memory.heap.access.v1` and `ic.memory.heap.dirty.v1` describe separate
first-access/write fees, shared by host copies and Wasm accesses. A callback or
new message starts fresh tracking; DTS slices retain their physical execution's
tracking. A slab allocation, chunk, copy or 4 KiB logical page is not itself a
separate metered event.

The cycle ledger closes exactly:

| Captured net charge | Cycles |
| --- | ---: |
| Ingress | 30,123,776,000 |
| Replicated execution | 290,756,020,018 |
| Request transmission | 29,656,972,000 |
| Settled response transmission | 33,696,000 |
| Total | 350,570,464,018 |
| Balance residual | 0 |

The captured Normal/Application/13-node configuration prices Wasm64 at two
cycles per instruction, five million per execution, 260,000 per call pair,
1,000 per request/reply byte and ingress at 1.2 million plus 2,000 per signed
envelope byte. The trace contains 28,760,428 charged peer request bytes across
2,428 calls and 42,704 timer self-call bytes across 856 calls. Request bytes
include method names; peer arguments alone occupy 28,724,008 bytes. Actual
replies total 33,696 bytes after allowance refunds. Signed ingress bytes inferred
exactly from the captured fee are 4,261,888. No additional cycle assumption from
current replica source enters this calculation.

Completed work is 18,000 roots, 1,200 children, 19,200 workflows, 594,000 steps,
202,800 attempts, 180,000 endpoints, 27,600 dispatches, 360,000 protocol frames,
and 1,024 canonical block checks. Traps, rejected ingress and reoffered frames
are zero. Complete model time is 29,400 ms. Root p50/p95/max is
4,800/12,600/19,800 ms, covering all 18,000 roots. Grown Wasm/stable memory across
16 canisters is 269,484,032/0 bytes; this is capacity, not live payload or RSS.

Local IC source is `/srv/shared/ic` at
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. The tracker at
`rs/memory_tracker/src/deterministic.rs:341` and `:366` corroborates the charging
mechanism. The checked host heap destination path is in
`rs/embedders/src/wasmtime_embedder/linker.rs:304`. This source checkout is not
asserted to have produced the frozen binary.

## Candidate source notes

SDK candidate `fa4477a44f7fcede7c7ca6b6d27b2b714ef02ec7` changes only one runtime
line: `#[inline]` on `SliceSource::copy_range`. The `checked_add`, source range
check and destination copy remain unchanged. No unsafe operation, ownership,
lifetime, persistent representation or message contract changes. The maintained
entry-path text accurately describes inline visibility without promising
elimination. Source review passes; exact code generation and complete Heavy16
performance remain measurement gates. Native validation is recorded by the SDK
lane separately.

The canonical SDK candidate subsequently installs Wasm
`c8427a7e87c356c2e50c4e3dd732c445f8e2f572102ce6b6d48dfafc1403268e`,
3,644,441 bytes, 2,404 fewer than the fresh control (0.066%). All 994 source
payloads and 18 listed outputs rehash. Its source archive differs from the fresh
control only in the annotated `source/mod.rs`. Bounded WABT disassemblies establish
an actual code-generation change: FrameListIter::next changes from 3,077 to 2,634
body bytes; all five direct SliceSource::copy_range call sites disappear. Total
direct calls change from 21 to 16, i32 stores from five to three, and i64 stores
from 70 to 54. Neither version has an indirect call or memory.copy in this body;
the old calls entered the checked copying helper. The candidate directly loads
the selected scalar header fields with fewer temporary stores. This supports
the elimination hypothesis independently of global placement effects. See
[the exact static comparison](sdk-frame-list-static-review.json), with its
separately retained control/candidate disassembly excerpts. Full Heavy remains
the performance gate.

The SDK candidate then passes [independent complete raw audit](sdk-raw-audit.json)
and [matched comparison](sdk-matched-comparison.json). All 1,648 shards and
44,252 execution rows verify; cycle residual is zero. Complete instructions fall
134,119,856 (0.162185%) to 82,561,390,153; cycles fall exactly twice that amount,
268,239,712 (0.076515%), to 350,302,224,306. Page instructions remain
42,319,040,000. Traffic, calls, work, model time, queue/workflow/root latency and
grown memory are exact. Timer executor saves 58,902,000 instructions,
reactor_receive saves 74,848,800 and transport reply saves 369,056; other roles
match. The exact canonical symbol table maps transport reply index 1929 to 1931
and timer reply 2376 to 2380, rather than comparing those indices as identities.
This qualifies the standalone code-generation gain without a page-placement
gain. A selected combination still requires its own exact artifact/run.

The packet lane's smaller retained chunks are a plausible placement experiment.
The current Nyxus small threshold is 16,384 bytes with alignment at most 32.
SharedSlice contributes 16 bytes of owner header on wasm64, and slabs contribute
a separate 32-byte header. A 4,048-byte payload requests 4,064 bytes of shared
allocation and a two-slot 8,192-byte slab span. A 4,080-byte payload instead
requests the 4,096-byte stride class and a three-slot 16,384-byte span. Likewise
16,336 bytes fits one slot in a 16,384-byte span, whereas 16,368 bytes reaches
the next span geometry. These are allocator facts, not measured region savings.
More owners, zeroing, reference-count lifetimes and fragmentation can offset
co-location. Exact owner/range safety must remain unchanged.

Packet candidate `1e523c3a4157117ced1e14b09c94435d43e65766` contains only the
4,048-byte chunk constant and its explanation. Source review passes: incoming
count/byte/authentication/sequence/instruction checks still precede retained
copies; private append owner/range publication is unchanged; a larger frame
still receives an exact-size chunk and the following frame replaces that owner.
No message format, persisted record type, allocator authority or `await` path
changes. Actual native, callback/recovery and performance gates remain separate.

The packet canonical bundle passes [independent verification](packets-canonical-review.json):
Wasm `4ac2ffdf3b35ca9aaa272c1c66fc7cd939a187dd1a909f0ccdfadbb12c778133`,
3,646,828 bytes, 17 fewer than fresh control. All 994 archived source payloads
and 18 outputs rehash, with unchanged build sources. The only source-content
delta from fresh control is the reviewed transport Tripwire file.

The packet candidate fails the performance selection gate. Its
[complete raw audit](packets-raw-audit.json) verifies all 1,648 shards and 44,252
rows with zero cycle residual; [matched comparison](packets-matched-comparison.json)
finds 599,091,409 more instructions (0.724455%) and 1,198,182,818 more cycles
(0.341781%). Included page instructions increase by 605,920,000, representing
3,742 additional first-access and 3,832 additional first-dirty events. The other
remainder falls by 6,828,591 instructions. Receive adds 219,360,000 page
instructions and transport replies add 392,400,000; other role changes partly
offset them. Exact traffic, calls, work, model time, all latency and grown memory
remain unchanged. Reject this chunk policy. Specific faulting objects are not
profiled, so the measured placement cost is not attributed to a particular
reference-count field or slab header. The original policy already used
`min(remaining_payload, CHUNK_BYTES)` capacity: a small received payload did not
automatically allocate a full 64 KiB chunk. Outer request bytes also include row
metadata and do not establish the retained-payload allocation size.

Encoding candidate `919991ed` source review passes. Its private `Layout`
constructors admit exactly 48 width codes: sequence and ID each use 1/2/4/8
little-endian bytes, and reader uses 1/2/4. The reader cast is lossless. The
producer folds bitwise OR into its existing sizing pass; OR and maximum have
the same highest set bit, so the selected widths cover every frame. Notify
consistently omits an ID. Dynamic prefix offsets flow through fixed row extent,
principal lengths/tails, cumulative payload validation and subsequent typed
iteration. The generated variant-body contracts and their pinned relative
positions remain shared by producer/consumer. No unsafe access, owner change,
schema registry, fallback decoder or borrowed value across `await` is added.
Native boundary tests and actual canister qualification are separate gates.
This intentionally replaces the outer batch contract for fresh installs; it
does not authorize converting live unresolved bytes on an old contract. Its
byte reduction must earn any dynamic-width dispatch overhead in complete
instructions and cycles.

The encoding canonical bundle passes [independent verification](encoding-canonical-review.json):
Wasm `50f92a4b2878cd1321537ad8ed6a7c5730eb752d4ea61641207b0f58b101ad7f`,
3,652,438 bytes, 5,593 more than fresh control (0.153%). All 994 archived source
payloads and 18 outputs rehash, with unchanged build sources. Only the three
reviewed Tripwire source/test files differ from control. The final factory pin
is `a12169723a693b501cddffd4295ed4ce266c2cb9`; its sole delta from initially
reviewed `919991ed` corrects the independent row-vector test's expected length
from 47 to 30. Runtime source is identical between those two pins.

The encoding candidate passes [independent complete raw audit](encoding-raw-audit.json)
and [matched comparison](encoding-matched-comparison.json): all 1,648 shards and
44,252 rows verify, including source-manifest matching, and cycle residual is
zero. Complete instructions fall 129,772,609 (0.156928%) to 82,565,737,400;
included page instructions fall 118,880,000 to 42,200,160,000. The other remainder
falls 10,892,609. Receive's non-page remainder rises 83,027,011 while timer
executor's falls 93,918,132, so the dynamic-width decode tradeoff is real even
though the complete result improves.

Peer charged bytes fall from 28,760,428 to 23,367,143, saving 5,393,285. Calls,
self-call bytes, actual reply bytes, signed ingress, work, model time, all latency
and grown memory remain exact. The cycle saving reconciles exactly as
5,393,285,000 fewer transmission cycles plus 259,545,218 fewer execution cycles,
total 5,652,830,218 (1.612466%). This qualifies the standalone candidate for this
Heavy numeric population. Correctness covers full u64/u32 width transitions;
performance for a population dominated by maximum-width values is not measured.

Ingress candidate `1fb8676b0678c05395c0bd565d8f09b6a1f98022` source review passes.
`Nat::from_le_bytes` has one canonicality restriction: a nonempty magnitude's last
byte is nonzero. The at-most-eight-byte stack read returns exactly the existing
zero-padded u64 conversion. Wider magnitudes check that same last-byte invariant
and retain `None`, rather than rejecting a valid wider natural at the protocol
boundary. Workflow, run, job, three principals, units and delay still validate in
their original order; overflow reaches the original owner's Busy decision only
after the remaining protocol validation. Ownership, numeric bounds, queue and
receipt limits remain with that owner. Wire's public argument/result types are
unchanged. The stack reply uses the original generated AdmissionPacket encoder
and canonical NatBytes, occupies exactly 2–10 bytes and preserves all 11 problem
tags. It introduces no persisted schema, workflow or transport change and holds
no borrowed source across await. Native and actual artifact qualification remain
separate gates.

The ingress lane's [native receipt](../ingress/native-summary.json) subsequently
passes 44 Tripwire, 18 Wire and three Common tests, including eight new cases and
the 75-recipe producer corpus. All 1,026 guarded source/config hashes are
unchanged. The one ignored test is the existing explicit corpus printer; its
corpus comparison passes. Actual canonical/Heavy/recovery qualification remains
with root.

The ingress canonical bundle passes [independent verification](ingress-canonical-review.json):
Wasm `ec4631c9f799c6f31c997deba8614a9e3301b7d5a34e345ff451c875f442f46b`,
3,644,526 bytes. All 995 archived source payloads and 18 listed outputs rehash and
match the manifest. The extra path is the new ingress test module, and the only
changed existing source contents are the three reviewed application files.

The ingress [complete raw audit](ingress-raw-audit.json) and
[matched comparison](ingress-matched-comparison.json) subsequently pass all
1,648 shards and 44,252 rows with zero cycle residual. Complete instructions
fall 125,267,520 (0.151480%) to 82,570,242,489 and cycles fall 250,535,040
(0.071465%) to 350,319,928,978. Page costs, traffic, work, calls, model time,
latency and grown memory match control exactly. Start saves 125,267,488
instructions; timer executor differs by only 32. This qualifies the standalone
normalization/reply change, not a sum with other candidates.

The separate SDK stack-output helper `110c5c84711fb1c7c97e801d65359cb303ea2d93`
also passes source review. StackEncoded owns a completely initialized private
array and an exact length. Its higher-ranked FnOnce encoder runs once; success
must return the destination's base pointer with length no greater than capacity
before the owner publishes that prefix. Error returns publish no owner. AsRef
and as_slice borrow only the completed owned prefix after the mutable loan ends.
Generated Args statically reject capacity below their fixed area and reuse the
existing checked encode_into, retaining field, child and dynamic-capacity errors
without another size pass. No unsafe operation, source-lifetime escape, format
change or persisted record is introduced. Native boundary tests cover foreign,
shifted, oversized and failed writers, empty/exact/spare capacities, typed
children and lists, and owned output leaving a scoped source. Its application
adoption is separate from the already measured inline candidate.

Composition `9c58a3e8339656e9016a00bb55665a6a255290e6`, SDK
`5f59c5b6d464869ff4b0b7f900ed3320c77f2e00`, passes
[source comparison](combined-source-review.json). Its encoding files, admission
owner/tests, source copier and stack helper match the reviewed components
exactly. The minimal adaptation removes the application-owned reply buffer and
uses generated StackEncoded<10>, with identical checked response bytes. The
original chunk policy remains. The composed native receipt passes 169 tests and
doctests with 1,027 guarded source/config hashes unchanged. Its exact canonical
artifact and complete measurement remain separate gates.

The composed [canonical review](combined-canonical-review.json) and
[complete raw audit](combined-raw-audit.json) subsequently pass. Exact Wasm
`89c6f4fe6a9b8a84e486aae7603e65edbf000fe72cac02009f3c57eb7c661b60`
is 3,648,656 bytes (0.049659% above fresh control). All 996 archived source
payloads match their manifest receipts, all 18 outputs verify, and all 1,648 raw
shards / 44,252 rows reconcile with zero cycle residual.
[The actual matched result](combined-matched-comparison.json) is 82,316,839,464
instructions, 42,200,160,000 included page instructions and 344,419,837,928
cycles. This saves 378,670,545 instructions (0.457909%) and 6,150,626,090 cycles
(1.754462%). The cycle saving is exactly 5,393,285,000 transmission plus
757,341,090 execution cycles. Peer charged bytes are 23,367,143; all other
traffic, completed work, calls, model time, queue/workflow/root latency and grown
Wasm/stable memory match the fresh control. Summing standalone instruction
savings would overstate this actual result by 10,489,440. Historical SDK 54d
callback/KEEP checks remain tied to that earlier artifact, rather than being
renamed as a new measurement of this composition.

The newer split-owner hypothesis has its own
[source/physical/aliasing review](2026-10-30-split-owner-source-review.md). It is
not included in the measured standalone results above.

## Fresh control identity

The independently built factory `4287cf9c` / SDK `74b4e6c` control installs Wasm
`793174b35135577e30fa1dd0e6d897d00356f25b6728adc737009dd400db7b57`,
3,646,845 bytes. [Section comparison](fresh-control-identity.json) uses WABT's
section bounds and exact installed bytes. Its Code section has the same length
(1,956,241 bytes) as the frozen control but a different hash. Data shrinks by
216 bytes, Elem grows by 12, and the name custom section grows by 2,890. Type,
Import, Function and Global also have different hashes despite equal lengths.
Both source archives have the same 994 paths; only two SDK test files differ in
content, with all runtime source contents identical. Equal source/operator
counts do not establish equal generated placement or page charges. Root is
measuring this fresh control; old measured numbers must remain explicitly tied
to their original artifact.

The fresh control subsequently passes [independent full raw audit](fresh-control-raw-audit.json):
1,648 shards, 44,252 rows, 994 source payloads and 18 listed outputs verify, with
zero dropped/truncated capture flags, page-geometry failures or cycle residual.
[Matched reconstruction](fresh-control-matched-comparison.json) finds exact
equality with the old artifact in complete/discarded instruction and page totals,
all function buckets and their full page-count histograms, cycle components and
event counts, request/reply bytes and calls, completed work, both latency
populations and grown Wasm/stable memory. The source-path/code/data differences
have no observed cost effect in these two full runs. Their artifact identities
remain distinct. Selection will use the fresh control without another control
rerun.

The exact frozen server's `system_api_costs.call_data_append` separately states
a 500-instruction base plus 50 per input byte. The archived CALL_DATA_APPEND
constant is in `system_api_complexity.rs:23`, source SHA-256
`5088046458dfa282f5efe526ce1f3ae0f1d57d6ba29b844c409bb86aaf886a43`.
Current local `linker.rs:928` corroborates the byte factor, which is 50 at line
33. Equal bytes split across more append calls retain the per-byte term and add
500 per additional call, before any changed Wasm copy or heap tracking work.

The first audit attempt incorrectly tested decimal string `"0"` for truthiness
and marked every shard's zero drop counts as a failure. It is preserved as
`baseline-raw-audit-attempt1-string-zero-error.json`. The corrected auditor parses
those counters as integers and reports no failures; raw totals and hashes in
the two attempts are identical. This is an audit-script correction, not removal
of trace failures.
