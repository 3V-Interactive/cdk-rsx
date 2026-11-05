# Partial-slab allocation refinement

Starting factory `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Product code, layouts and runtime
behavior are unchanged. This work extends the [earlier slab checkpoint](slab.md)
without repeating its timed-out complete-call Hinted experiments.

## Exact implementation fragment

The [extractor](../../tools/slab_allocation_fragment.py) selects the contiguous
704-byte production `allocate` fragment beginning at `let stride = stride(class)`
and ending at its returned slot pointer. It retains the complete free-head read,
bump path, live increment, full-list unlink and pointer arithmetic. Only an
enclosing method is added. A reviewed SHA-256 pin, unique method/start/end
anchors and the exact closing boundary reject altered or ambiguous source.
The staged source also retains the complete verbatim production file before
this appended method and the child proof module.

This is a partial-slab operation contract. Layout classification, selecting a
partial-list head, fresh span acquisition and direct runs are outside the
selected fragment. No enclosing allocator method or provider is replaced by an
unchecked algorithm. The actual `stride`, `slots` and `unlink_slab` methods are
called unchanged by the selected body.

## Checked local domain

The symbolic contracts cover both `AllocatorHeap<2,1>` and
`AllocatorHeap<3,2>`, classes **0 and 15**, and both bump allocation and free-head
reuse. An independent small-class formula checks the literal 32-byte header,
`(class+1)*8` stride, 256/512-byte span extent and resulting capacity. This does
not claim the other 75 classes or layout-classifier composition.

The fixture owns an actual 512-byte aligned native object. Its header is
initialized, together with the selected freed cell's u16 successor when reused,
and an arbitrary other payload byte. The currently selected span is 256 or
512 bytes; no pointer is returned outside that span. A distinct initialized
optional next slab supplies the head's actual local adjacency. The caller
provides the head/list association, valid domain, valid issued prefix and
live/free counts. Bump allocation admits the internal newly linked zero-live
state. Reuse requires at least one live slot and one freed issued slot.

Free-head and successor indices are independent symbolic values. A sole free
cell has the empty sentinel successor; a longer chain has a distinct in-prefix
successor. The body exports its exact pop effect and preserves all other
initialized payload bytes, including any remaining chain links. This is a local
producer fact: full-chain acyclicity, reachability, cardinality and membership
remain caller premises. The proof does not invent a chain constructor or claim
an arbitrary-history slab theorem. Separate real owning witnesses initialize
and consume the nonmonotone chain `19 -> 2 -> 27 -> end` through three calls,
checking distinct returned cells and final full-list removal for both policies.

Postconditions include the exact returned cell, eight-byte alignment, in-span
extent, unchanged bump on reuse, exact live increment, successor as the new free
head, untouched reserved bytes and old chain-link value, and byte framing. A
full slab leaves its list and correctly clears its successor slab's predecessor;
all other named successor fields remain unchanged. Independent partial/page-bin
queries admit arbitrary opaque values at the queried other coordinates; other
unused fixture bins are null. This is not a globally valid arbitrary heap/list
representation or a proof of pointer provenance for those opaque values.

An independent arbitrary other slot query checks its extent remains disjoint
from the returned cell. Covers require each admitted fixed class, both full
and remaining-partial states, a full head with a successor, extreme returned
indices, and the final allocation policy domain. The separate chain witnesses
establish concrete multi-cell reuse reachability.

## Qualification and reproduction

A first symbolic classes-0–15 attempt reached its first 90-second CBMC cap.
Only its owned process tree was stopped; it has no accepted result. The source
was then specialized into separate class-zero and class-fifteen contracts,
removing symbolic class division from the search without changing the selected
production algorithm or increasing the cap.

Final qualification uses factory
`269b8a6b620baed2e7a859d0dc5430f0cfdaa377`, unchanged SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, and the existing pinned Kani
0.68.0 native64 installation. All **ten positive harnesses** and **66 required
covers** pass complete source/report/diagnostic admission. The positive suite's
reported verification duration is 394.792 seconds; each harness retains the
90-second cap, with one solver worker to limit contention. This is solver time,
not product execution cost.

The separate tail-loss negative has one harness, one satisfied cover and exactly
its designated false assertion failing; all other checks pass. It completes in
1.189 seconds and returns the required exit code one. The runner's overall
positive-plus-control command exits zero. Reconsumption independently rechecks
source/staging/metadata/checkout/tool identities and both complete results.

The first class-specialized development run solved all ten harnesses, but the
semantic inventory correctly refused a reuse-only assertion as unreachable in
bump wrappers. Its final form is an equivalent reachable guarded assertion,
without adding an inventory exclusion or changing the validator. This source
repair precedes the final frozen qualification above; the earlier green solver
output is not accepted as a suite result.

All **328 verification-tool tests** pass, including six new fragment, inventory
and provenance regressions. Documentation links, research indexes and the
committed-change whitespace check pass. No production defect was found and the
SDK remains unchanged. This authored result is separate from later integration
source identities.

```sh
python3 verification/tools/slab_allocation.py all --timeout 90
python3 -m unittest discover -s verification/tools -p test_slab_allocation.py
```

The runner authenticates the existing pinned Kani installation and uses its
isolated environment. Fresh output and compiler targets are private to this
checkout. It independently obtains all required assertions/covers from the
reviewed source manifest before proof search. Inputs, complete staged source,
metadata, SDK/factory and tool identities are checked again before complete
report and diagnostic admission. A semantic negative falsely discards the
remaining chain; only that designated assertion may fail. Extractor regressions
reject removed/duplicate boundaries and changed/inserted production operations.

Kani's supported native64 memory model, the verifier/compiler and initialized
native-object ownership remain explicit boundaries. This does not prove Wasm
layout, a production PageSource, full allocation/release, slab destruction,
arbitrary chain histories or Rust's complete alias/provenance semantics. The
verification code stays outside product builds and adds no runtime check,
allocation or metadata. Generated reports and compiler artifacts remain ignored.
