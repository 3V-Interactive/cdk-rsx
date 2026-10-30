# Flattened outgoing argument carrier — source candidate

Factory `403ef79ba754e7dafc195b920303b6d772cf9348`, SDK `8758691374c3769e37ada878a44fd965e064154a`, in the independent proper sparse
`playground/tripwire-r3-20261030/streaming-flat` factory and nested SDK Git
worktrees. Bases are factory4305fc0f and SDK6f9b0805. Original streaming worktrees
remain clean and unchanged for root's canonical build. All181 native tests and full metadata pass for this variant. Actual native
layout restoration is measured below; no Wasm or performance gain is claimed.

## Change and ownership

RawArgs now has direct Borrowed(&[u8]) and Owned(Vec<u8>) cases, with multipart
storage in Parts(Box<RawArgParts>). The public Call and RawArgParts signatures
are unchanged. The parts append function has inline(never), so the bounded
4096-byte scratch belongs to its own function rather than being inlined into
ordinary argument submission. The compiler's actual output still needs review.

The public parts carrier still owns the metadata-prefix Vec and one flat Vec of
borrowed immutable payload descriptors. Call owns a Box containing that same
carrier. Existing first-poll Prepared destruction releases the Box, prefix and
descriptors on successful or failed perform; Executing and callbacks keep no
argument or scratch reference. Borrowed payloads stay on the original owned
Exchange spans outside Store. No unsafe conversion, pointer cast, lifetime
extension, guard across await, durable-layout change or retry re-encoding is
introduced. The existing small-prefix scratch initialization proof is unchanged.

One small Box allocation is added before the IC builder opens. If it fails,
ordinary allocation failure/trap semantics apply before submission. There is no
new allocation or application callback inside the active IC builder. Clone and
Drop remain ordinary derived recursive ownership, not manual alias handling.

RRT production code and byte oracle are byte-identical to4305fc0f. RawArgParts'
construction, sum checks, cap, slice ordering and coalescing bodies are unchanged,
except for the non-inline attribute. All test assertions are unchanged; one
private enum construction in the failed-perform fixture now wraps its carrier
in Box. Future, callback and cleanup source is byte-identical to6f9b0805.

## Qualification plan and risks

The original 181 passing native tests qualify6f9b0805 only. This variant must
repeat SDK/RRT full locked offline metadata, SDK lib25 tests, Reactor Tripwire66,
Reactor Wire46, Fourcans Tripwire44 (one ignored corpus printer), and callback
fixture Tripwire all-targets compilation under its own exclusive target lease.
Keep frozen source checks around every invocation, as in the first candidate.

Use the resulting unmodified SDK test binary's DWARF to measure RawArgs, Call,
CallFutureState for ordinary and buffered responses, RwLock(state),
ArcInner(state), RawArgParts and the future handle. Do not assume Vec's capacity
niche makes the three-case enum fit24 bytes. The prior candidate's actual native
RawArgs and RawArgParts are56 bytes, Call/state160, RwLock176, ArcInner192, and
future handle8. Baseline Call/state128 remains an inference unless independently
compiled and measured. Native size does not prove actual Wasm allocator class or
page effects.

Root canonical compilation should inspect actual parts append separation and
stack frames, installed Wasm growth, and default contiguous submission. Run the
matching frozen-server callback/retry/lifetime gates and Heavy16 with exact
work, calls and concatenated bytes. Compare instructions and charged cycles to
both the selected control and initial streaming candidate. The new Box may cost
more than the reduced shared Call state saves. Ordinary Wire/RRts still need a
matched cost guard if selected; equal representation alone cannot prove equal
computation or page fees. No generic argument-type redesign has been attempted.

## Source checks completed

Pinned rustfmt, clean diff checks, SDK documentation check (383 links in64 files),
selected sparse-pattern equality, all four workspace member manifests, exact RRT
source equality, algorithm/bounds equality, test-assertion equality and unchanged
future/callback/cleanup source checks pass. Independent source-only IC review passes; see [source-review.json](source-review.json). Native metadata, actual sizes, all181 tests, canonical Wasm and actual
IC behavior are pending; this source candidate remains frozen until lease.

## Concrete compiled-layout gates

The independent [original Wasm review](../../review/streaming-wasm-review.json)
measures the ordinary future's stack144→176, Call copy128→160, allocation
request160→192 at alignment16, and state copy136→168. Its common append helper
reserves4096 stack bytes before the Bytes/Parts branch; the scratch is not zeroed.
That reservation itself proves instruction/stack-placement work, not a dirty
region fee. The flat variant should restore the control's exact ordinary sizes
and keep4096-byte scratch only in the outlined parts helper. See
[layout-gates.json](layout-gates.json) for explicit measured-original versus
unmeasured-flat tables. No current flat native or Wasm layout is asserted.

## Native qualification completed

[Native receipt](native-1/summary.json) records the unchanged181-test suite:
SDK25, Reactor Tripwire66, ordinary Reactor46, Fourcans Tripwire44 plus its existing
ignored golden-corpus printer. Full SDK/RRT metadata and Tripwire callback-probe
all-targets compilation pass. Pinned compiler and checksum/content freshness are
recorded; every frozen source hash and clean Git state is checked around each
command. No runtime or test assertion changed during qualification. The lease
was released to root immediately after native tests and layout extraction.

[Actual native layout comparison](native-layout-comparison.json) measures the
unmodified SDK test binaries: RawArgs56→24 bytes, Call/state160→128, RwLock176→144,
and ArcInner192→160. RawArgParts remains56 and the future handle remains8. Call/state, RwLock and ArcInner alignment stays16; RawArgs and RawArgParts
alignment stays8.
Cow<[u8]> is24 bytes in both binaries. An independent pinned standard-type
[fixture](native-1/native-size-baseline.json) also compiles the real Cow/Vec/slice
types and measures24/24/16, without mirroring any private declaration.

These sizes establish native representation restoration. The shared target
reuses executable paths, so the two receipts identify binaries by checksum and
preserve their DWARF separately. Wasm common-path frame/allocation restoration,
outlined scratch, Box cost and matched workload performance remain separate
root-owned gates. Source stays frozen at403ef79b/87586913.
