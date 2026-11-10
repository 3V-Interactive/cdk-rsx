# Assign orchestration contracts to their owners

`cdk-rsx-common` was active, but its mixed responsibilities did not require a
separate crate. Reactor now owns orchestration `Error`/`Result` and the optional
`tripwire_codec` message adapters. Takt owns `PayloadSize` and reexports the shared
error/result for workflow clients. Generated interfaces use `flow::Result`.
See the [current crate map](../../../cdk-rsx/docs/crates.md) and
[orchestration guide](../../../cdk-rsx/docs/orchestration.md).

Rechain and Takt already depend on Reactor, so this split adds no dependency
cycle or lower-level Store/Wire/Tripwire dependency. The codec's 2 MB limit and
orchestration error conversion remain above the generic Tripwire field/view API.
Its `tripwire-workload` gate remains independent of the peer transport's
`tripwire` gate. Both selections were checked through resolved Cargo features.

## Source and validation

- Unified base: `be9b00895f4c363aec5992ae17874eaf4d3e60c2`.
- SDK Git tree: `74b380a215c11349b0a665362deb5ec6596c98ed`.
- Wire Wasm: `6a692e615bd62b44feef2394bf8235539361e07a21086cabf21cfb91798869e7`; source closure `64272c7f25f90dc634a14c78bc6f3eac2ca7cd54b7453ae462ded9dac01daf4a` (915 files).
- Tripwire Wasm: `81834afb728234c556b0b65583c7d43dadf3db40eabae3bad7eea16fa46a73b1`; source closure `d3f199f5e8db7d1fc66205de88e171d540e136e21d28b5109c83c8689c40f79e` (939 files).
- PocketIC: `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

Direct comparison confirmed unchanged error, payload-sizing and codec source
bodies after relocation. Persisted records, workflow/binding JSON, source maps,
codec bytes and third-party versions/checksums were unchanged. All 17 generated
fixtures were regenerated with unchanged definition signatures. Source and
artifact qualification identities are new; this is no blanket persistence or
performance-equivalence claim for older artifacts.

Checks passed: 258 native orchestration/generator cases, 224 feature-enabled
library cases, 34 standalone fixture cases, 19 default benchmark cases and 45
Tripwire benchmark cases. Generator fixture checks, current workspace metadata,
formatting, dependency boundaries, documentation links and research navigation
also passed. Independent review found no source-level state or codec changes.

Both fresh Wire and Tripwire artifacts passed actual composed lifecycle checks:
heavy workflows, exact blocks, drained KEEP with history/peers/replay/counters,
fresh work after KEEP and pending-work rejection without state loss. The complete
Wire Heavy16 trace/certificate audit passed with 18,000 roots, 1,200 child
workflows, 594,000 steps, 202,800 attempts, 180,000 endpoint messages, 27,600
dispatches, 360,000 Wire items, no rejected ingress and no traps. It completed in
48 ordinary 600 ms rounds plus one normal maintenance round. Full-workload
replicated instructions including maintenance were 91,511,933,178;
fleet memory after drain was 504,365,056 Wasm bytes
and 0 stable bytes.

The frozen server used its own libraries with inherited `LD_LIBRARY_PATH`
cleared. Raw artifacts, caches and traces are ignored local output and are
removed after retaining this note. Historical reports retain their original
source identities and API names.
