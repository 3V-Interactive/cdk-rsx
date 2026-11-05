# Direct resize failure, fast path and guard checks

Starting factory `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. This work changes no SDK source,
production layout or instructions. It extends the [allocator foundations](../foundation.md)
with complete actual resize paths on an explicitly supplied native live run.

## Checked source and admitted old run

The runner retains the entire production `transient.rs` prefix verbatim and
appends only the proof module. Actual `AllocatorHeap::resize_layout`, `resize`
and, for failed replacement, `allocate` execute without high-level stubs,
experimental function contracts or replacement algorithms. Both ordinary Heap
and Hinted policies pass. This is not the Wasm RuntimeAllocator startup wrapper.

Each fixture starts with one actual native allocation of 65,536 bytes, requested
with 131,072-byte alignment. The verifier checks nonnullness and the actual
base alignment. The fixture supplies that pinned object as a pre-existing
one-page direct allocation with a 37-byte logical old Layout. It establishes
physical addressability and a caller-supplied live-run state, not the history
that a production PageSource originally issued the run. Source-domain identity
and that ownership prestate remain explicit premises.

One arbitrary old position from 0 through 36 is initialized with an arbitrary
byte and checked after resize. Other bytes need not initialize. This is a
pointwise frame over the 37-byte old logical extent, not an arbitrary-size
allocation theorem. Fixture deallocation occurs after all checked local uses;
it is native test-domain teardown, not an allocator release transition.

| Complete actual path | Qualified fixed Layouts and guarantee |
| --- | --- |
| Failed direct replacement | Old `Layout(37,65536)`, new `Layout(65537,65536)`. Actual resize calls actual allocate; the provider records exactly one request for two pages aligned to one page and returns None. Result is null, no release occurs, old base/count/liveness and the selected old byte remain unchanged. |
| Equal direct geometry | Old `Layout(37,64)`, new `Layout(99,128)`. Both occupy one page. Resize returns the exact original pointer with the new alignment, performs no provider call, preserves the selected byte and an independent arbitrary slab/bin coordinate. |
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

Frozen-source qualification at factory
`112bb4583d1d2333deed41038965f8424406f384` passes **six positive harnesses and six mandatory
covers** across separate growth, fast and invalid scopes. Their total solver
times are 46.894, 62.746 and 34.775 seconds. The failed-owner-retirement control
reuses the actual checked failed-growth producer and falsely asserts that the
old owner was retired. The fast-pointer control falsely claims the admitted
in-place resize returned null. Each rejects exactly its designated assertion;
all other required semantic and safety properties pass. Those controls take
24.915 and 0.452 solver seconds. These are solver costs, not canister instruction
measurements. The checked unwind bound is 80 with normal unwinding assertions;
per-harness timeout is 90 seconds. No production defect was found.

The reviewed source manifest declares each actual semantic assertion and cover
before execution. Complete reports, exact source/staging hashes, factory/SDK
revisions and clean status, original `inputs.json` bytes, diagnostic logs and
authenticated installed-tool inputs are rechecked before result consumption.
Missing/changed obligations, unrelated failures, metadata/staging symlinks,
changed identities and dirty source fail admission. Native-model unsupported
operations may remain only on unreachable paths; a reachable unsupported or
failed safety check rejects the result.

All five new runner regressions and forty shared Kani regressions pass. They
exercise exact source prefixes, every declared assertion/cover, only the named
negative failure, changed source/staging/metadata, symlinked artifacts, changed
factory/SDK identities and dirty source. Documentation checks pass 1,473 local
links in 224 Markdown files; research indexes and the complete committed-baseline
whitespace check pass. SDK source remains clean and unchanged.

## Wider attempts and remaining work

Earlier source `473d49ba` tried complete allocation followed by symbolic direct
resize with two generated objects. All four policy/path harnesses hit their
90-second caps without returning property checks. `de0aa309` removed initial
allocation and used one owned page but retained symbolic Layout geometry; its
four harnesses likewise timed out at 90 seconds. `736d9e36` added explicit checked
unwinding and isolated the two symbolic invalid guards; both timed out at
30 seconds without property results. None qualifies. Fixed-Layout direct failure
first closed at `d840ddaa` (one Heap harness/one cover, 21.782 solver seconds),
before the final combined scopes above. These source identities are retained;
a later notes commit does not relabel those results.

Variable Layout domains, slab/same-class paths, successful replacement and copy
prefix/suffix guarantees, alignment changes requiring movement, exact successful
old-run release, `alloc_zeroed`, initial allocation histories and the complete
allocation facade remain open. The native pointer/allocation model, Rust memory
semantics and compiler/verifier correctness remain trust boundaries. Native
alignment checks do not establish physical Wasm address/refinement guarantees.
Generated reports, binaries and logs remain ignored until review and cleanup;
only authored proofs, tests, runner code and these findings are committed.
