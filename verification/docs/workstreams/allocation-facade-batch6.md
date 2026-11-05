# Direct resize failure, fast path and guard checks

Starting factory `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. This work changes no SDK source,
production layout or instructions. It extends the [allocator foundations](../foundation.md)
with complete actual resize paths on an explicitly supplied pre-existing run.

## Checked source and admitted old run

The runner retains the entire production `transient.rs` prefix verbatim and
appends only the proof module. Actual `AllocatorHeap::resize_layout`, `resize`
and, for failed replacement, `allocate` execute without high-level stubs,
experimental function contracts or replacement algorithms. Both ordinary Heap
and Hinted policies pass. This is not the Wasm RuntimeAllocator startup wrapper.

Each fixture requests one native allocation of 65,536 bytes with 131,072-byte
alignment. The standard allocator contract and the caller's pre-existing
aligned allocation supply the fixture premise. Nonnullness and integer-address
alignment assertions check Kani's native object encoding; they do not prove host
or VM physical alignment. Under that premise the supplied run is one page with
a 37-byte logical old Layout. Source-domain identity, exclusive access and the
history that a production PageSource issued the run remain outside this check.
No fixture boolean is treated as physical ownership evidence.

One arbitrary old position from 0 through 36 is initialized with an arbitrary
byte and checked after resize. Other bytes need not initialize. This is a
pointwise frame over the 37-byte old logical extent, not an arbitrary-size
allocation theorem. Fixture deallocation occurs after all checked local uses;
it is native test-domain teardown, not an allocator release transition.

| Complete actual path | Qualified fixed Layouts and guarantee |
| --- | --- |
| Failed direct replacement | Old `Layout(37,65536)`, new `Layout(65537,65536)`. Actual resize calls actual allocate; the provider records exactly one request for two pages aligned to one page and returns None. Result is null, no release callback occurs, and the old base/count record and selected old byte remain unchanged. |
| Equal direct geometry | Old `Layout(37,64)`, new `Layout(99,128)`. Both occupy one page. Resize returns the exact original pointer, performs no provider call and preserves the selected byte and an independent arbitrary slab/bin coordinate. The assumed aligned input satisfies the new fixed geometry; integer-address congruence remains a model sanity check. |
| Invalid new Layout | Old `Layout(37,64)`, new size `usize::MAX`. Actual resize returns null before delegation, with zero provider calls and unchanged old identity and selected byte. |

The refusing provider is proof infrastructure. Its allocation failure models
resource exhaustion without granting a replacement. Unexpected release panics;
other fast-path provider callbacks also panic if reached. Nonexecution is checked,
not assumed. The source fixture is not a theorem admitting a built-in provider,
and its bookkeeping does not prove physical ownership transfer after release.

## Qualification and controls

```sh
python3 verification/tools/allocation_facade.py all
python3 -m unittest discover -s verification/tools -p test_allocation_facade.py
```

Historical frozen-source qualification at factory
`112bb4583d1d2333deed41038965f8424406f384` passes **six positive harnesses and six mandatory
covers** across separate growth, fast and invalid scopes. Their total solver
times are 46.894, 62.746 and 34.775 seconds. Its old owner-retirement negative
negated an inert fixture flag, which independent review correctly identified as
insufficient observation of a computed effect. That control is superseded; its
past rejection is not qualification of the current control. The original
integer-address alignment wording also exceeded the native model's guarantee.

The current failed-replacement control consumes the count incremented by the
actual allocation callback, then falsely asserts that no attempt occurred.
The required positive producer checks one attempt with the exact page request
and zero release callbacks. The fast-pointer control still falsely claims the
admitted in-place resize returned null. All inert ownership flags are removed.
Fresh qualification of all six positive cases and both exact controls is
recorded below at a new frozen source identity. The checked unwind bound is 80 with normal
unwinding assertions; per-harness timeout remains 90 seconds. These checks add
no production behavior or instruction cost.

The reviewed source manifest declares each actual semantic assertion and cover
before execution. Complete reports, exact source/staging hashes, factory/SDK
revisions and clean status, original `inputs.json` bytes, diagnostic logs and
authenticated installed-tool inputs are rechecked before result consumption.
Missing/changed obligations, unrelated failures, metadata/staging symlinks,
changed identities and dirty source fail admission. Native-model unsupported
operations may remain only on unreachable paths; a reachable unsupported or
failed safety check rejects the result.

At the historical qualification, five runner regressions and forty shared Kani
regressions passed. They
exercise exact source prefixes, every declared assertion/cover, only the named
negative failure, changed source/staging/metadata, symlinked artifacts, changed
factory/SDK identities and dirty source. Historical documentation checks
passed 1,473 local links in 224 Markdown files; research indexes and the complete
committed-baseline whitespace check passed. The current additional regressions require the computed
callback observation to be reachable and reject the superseded tag and harness;
their fresh results are recorded with the refined qualification below. SDK
source remains clean and unchanged.

## Refined control qualification

The independent maximum-effort review's R4 refinement is qualified at factory
`ed07c17b27f2d507b9cef411e70a6bee48ee83b6`, with unchanged SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. All **six positive harnesses and six
mandatory covers** pass under the same fixed Layouts and ordinary budgets.
The growth, fast and invalid scopes take 47.271, 59.968 and 33.552 total verifier
seconds. Both exact controls pass: the computed-callback count assertion takes
23.821 seconds and the fast-pointer assertion 0.448 seconds. Only each named
false assertion fails, with every other required semantic/safety check accepted.
The callback count is captured after executing actual resize and its actual
provider callback, before native fixture teardown; it is not a returned inert
ownership flag.

The source manifest updates only the two affected proof-source pins and the
renamed failure-control harness entry. Existing source, exact report membership,
reachable covers, source/staging/metadata hashes, authenticated tools and exact
clean factory/SDK postchecks all remain active. Integer-address checks retain
only their native-model sanity role under the explicitly assumed aligned-input
contract. Allocation availability, physical host/VM alignment and an initial
provider ownership history remain unproved. The prior `112bb458` qualification
and limitations above are historical rather than relabelled as this fresh run.

All seven focused runner regressions and forty shared Kani regressions pass.
Documentation checks pass 1,506 local links in 233 Markdown files; research
indexes and the full `53675a52`-baseline whitespace check pass. Factory and SDK
source are clean; only the verification sources, tests and scope notes change.

## Wider attempts and remaining work

Earlier source `473d49ba` tried complete allocation followed by symbolic direct
resize with two generated objects. All four policy/path harnesses hit their
90-second caps without returning property checks. `de0aa309` removed initial
allocation and used one owned page but retained symbolic Layout geometry; its
four harnesses likewise timed out at 90 seconds. `736d9e36` added explicit checked
unwinding and isolated the two symbolic invalid guards; both timed out at
30 seconds without property results. None qualifies. Fixed-Layout direct failure
first closed at `d840ddaa` (one Heap harness/one cover, 21.782 solver seconds),
before the historical `112bb458` combined scopes. These source identities are retained;
a later notes commit does not relabel those results.

Variable Layout domains, slab/same-class paths, successful replacement and copy
prefix/suffix guarantees, alignment changes requiring movement, exact successful
old-run release, `alloc_zeroed`, initial allocation histories and the complete
allocation facade remain open. The native pointer/allocation model, Rust memory
semantics and compiler/verifier correctness remain trust boundaries. Native
alignment checks do not establish physical Wasm address/refinement guarantees.
Generated reports, binaries and logs remain ignored until review and cleanup;
only authored proofs, tests, runner code and these findings are committed.
