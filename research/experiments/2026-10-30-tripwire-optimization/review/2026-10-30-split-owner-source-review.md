# Split shared owner review — 30 October 2026

Reject this owner policy on complete Heavy16 cost: instructions increase
5.517062% and cycles increase 2.602822%. Source/native ownership checks and the
compiled catalog diagnostic pass, but they do not establish a performance gain.
No subsequent IC KEEP, ordinary-Wire performance run or owner composition is
needed for this rejected candidate. This reviewer ran no Cargo command, builder,
server or canister.

The reviewed runtime is SDK `38b9b3067de0a8c543dd043e5088516a5ef13cfc`, carried
unchanged by documentation-only successor
`5ea57ab490e091f27850311932e63670e63abe33`. Factory `73cbc111` retains the original
65,520-byte chunk limit. It does not include the rejected 4,048-byte policy.
The frozen source hashes and patch are retained by the packet lane in
`../packets-owner/frozen-source.json` and `../packets-owner/sdk.patch`.

The old SharedSlice custom header, checked dynamic tail, construction guard,
release guard and manual strong-count/Drop implementation are removed. The sole
private field becomes the existing retained `Rc<nyxus::Vec<T>>`. Both carriers
already use the Nyxus allocator. The public owner remains thin, and SharedBytes
still contains that owner and its checked u32 start/length. This is nevertheless
a different retained-pointee representation.

```mermaid
flowchart LR
    Span["SharedBytes: owner + start + length"] --> RC["Nyxus RcInner: counts + Vec descriptor"]
    RC --> Buffer["Separate Nyxus element buffer"]
```

The private Rc/Vec wrappers expose no mutable or weak owner through SharedSlice.
Reference-count cloning and non-final Drop therefore write the owner allocation
without writing element storage. Final Drop may also write allocator metadata
on the buffer's pages while freeing it. An extra allocation and metadata
indirection are real costs; neither this diagram nor a separate native address
proves a net page-charge reduction.

`from_reader` reserves its final byte buffer with Vec length zero. The callback
receives only its spare capacity. It must return an initialized slice with the
exact destination pointer and requested length before set_len publishes those
elements and Rc owns the Vec. A callback panic, foreign slice or short slice
unwinds with a zero-length Vec, so no uninitialized elements are dropped.
Empty input still skips the callback. Generic copy/clone/transfer constructors
delegate partial initialization and destruction to Vec. A foreign-allocator
`from_std_vec<A>` moves elements into a new Nyxus buffer; it does not relabel an
allocation. Only an existing Nyxus Vec is adopted directly. That adoption now
retains the source Vec's spare capacity as well as its live elements.

The append builder still zero-initializes its bounded complete byte capacity
before publishing a span, retains the original raw tail capability and writes
only the disjoint unused range. It never exposes its complete owner. The existing
unpublished-tail reset guard and exact initialization check remain unchanged.
Selected-range projection resolves through Rc/Vec metadata to std Vec::as_ptr,
which does not materialize an element slice, then constructs only the checked
published range. It does not first form a whole-buffer slice covering the tail.
No scoped source, builder or mutable loan crosses await.

The physical fixture visits the actual SharedBytes graph and requires the real
RcInner<Vec<u8>> at five native words, the real std Vec at three words, u32 and
u8. On wasm64 those carrier sizes are 40 and 24 bytes. It also binds the packet
module through its parent catalog and verifies shared ranges and owner counts.
There is no engine, allowlist, compatibility-alias or digest-waiver edit. The
new source recipe and actual pointee graph must remain visible to canonical
admission. Unchanged outer size is not old-layout compatibility, and this source
review does not authorize interpreting old Header allocations as RcInner.

Retained tests cover exact copy destinations, foreign/short/panicking readers,
partial-clone destruction, ordinary final Drop, zero-sized elements, 256-byte
alignment, generic owner identity, UTF-8 adoption and retained span aliasing.
New checks prove an existing Nyxus Vec's buffer is adopted and inspect a large
native buffer whose owner descriptor is in a separate charged-size address
region. The latter is a native placement observation; actual IC charge geometry
and complete costs still come from the frozen server's trace.

SharedSlice is used by ordinary RRT Wire's SharedBytes paths as well as
Tripwire. Existing Wire canister measurements do not qualify this replacement.
RRts/Hylix transport uses its separate Hylix carrier; it must not be silently
treated as the same implementation. Any selected owner change needs matching
compiled physical/catalog evidence, actual install/KEEP/recovery evidence and
complete affected-workload instruction/page/cycle/memory results. No saving is
claimed by this source review.

The packet lane's [native receipt](../packets-owner/native-gate.json) subsequently
passes 233 unit/integration tests and 26 documentation tests, with no source
fixes. It records the actual native physical-node sizes, the two-module private
fixture and 17-module application catalog. Shared/span, constructor failure,
generic owner/Drop/alignment, Store/ABI, Reactor Tripwire/Wire and application
checks pass. The one ignored case is the explicit producer-corpus printer; the
golden comparison passes. This strengthens native qualification without claiming
a fabricated Wasm inventory, actual KEEP or measured performance.

The [canonical audit](owner-canonical-review.json) verifies installed Wasm
`b2168a039dd67ee548bc21c638f76d23d6e0884997ff000823c2469814bad7a1`,
3,659,222 bytes (0.339389% above fresh control). All 994 archived source payloads
match the manifest, all 18 outputs verify and the build source is unchanged.
Only the reviewed shared/span implementations, two test files and transport
comment differ from fresh control. The compatibility alias list is empty. The
shared-source policy identity changes from `748a16ff…71e09c85` to
`30dd0cfc…2338a24` rather than retaining a compatibility identity.

[The local catalog diagnostic](owner-compiled-catalog-probe.json) executes the
exact raw compiler modules' catalog admission exports in Node WebAssembly, with
all IC imports replaced by throwing functions. No IC import is invoked. WABT
confirms each raw admission operation sequence equals its installed counterpart.
The control's compiled catalog is
`e6016148e02f02bcf3cac4d9980964a38aa00a938e33eec8e4cd75dd84aafce6`;
the owner's is
`2b0efead04b94635e6e24f668993a04effe408daa006a48110631e6c199be257`.
Each admits its own saved digest and rejects the other's before any retained
pointer opening. The probe reads only the compiled catalog result and injects
the fixed saved-digest anchor; it is not an IC install, upgrade or KEEP test.
Its script and bounded WABT bodies are retained here.

[The independent full raw audit](owner-raw-audit.json) then verifies 1,648 shards,
44,252 execution rows, all source/output hashes, capture completeness and every
page-charge equation. Cycle residual is zero.
[Matched results](owner-matched-comparison.json) are:

| Complete finished replicated scope | Owner candidate | Change from fresh control |
| --- | ---: | ---: |
| Instructions | 87,257,872,663 | +4,562,362,654 / +5.517062% |
| Included page instructions | 46,209,280,000 | +3,890,240,000 |
| Other instructions by subtraction | 41,048,592,663 | +672,122,654 |
| Charged cycles | 359,695,189,326 | +9,124,725,308 / +2.602822% |

The additional page cost represents 24,017 more first-access and 24,611 more
first-dirty events. Transport replies add 3,331,011,732 instructions, including
3,179,200,000 page instructions; timer and receive costs also rise. These entry
buckets do not identify individual faulting objects, which were not profiled.
Request/reply/ingress bytes, physical calls, all completed work, 29.4-second model
time, root p50/p95/max 4.8/12.6/19.8 seconds and grown Wasm/stable memory
269,484,032/0 bytes are exact. All cycle increase is the captured execution
charge. No part of this variant enters the selected composition.
