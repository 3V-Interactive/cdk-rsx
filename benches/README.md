# Benchmark tools and reference controls

For current measurement rules and selected recorded results, use
[benchmark documentation](../docs/benchmarks.md) and the
[research catalog](../research/benchmarks/README.md).
The [PR benchmark guide](../docs/ci-benchmarks.md) describes the bounded CI
selection, matched base/head comparisons and regression summaries.

These fixtures and tools belong to Newstack. SDK source and the canonical
builder remain in [cdk-rsx](../cdk-rsx/README.md); generic
[PocketIC helpers](../tests/pocketic/README.md) belong to the factory. Run the commands in these guides from the Newstack
repository root with `source tools/env.sh`.

| Source | Purpose |
| --- | --- |
| [RRT Heavy16](rrt/README.md) | Fixed sixteen-canister workload using Reactor, Rechain and Takt, with exact completion, latency, memory and instruction auditing |
| [ForumX](https://github.com/Neutrinomic/forumx) | Standalone forum application with its own populated workloads, lifecycle tests and endpoint measurements |
| [Crypto](crypto/README.md) | Algorithm kernels, complete compositions, reusable contexts and IC instruction/page accounting |
| [Compression](compression/README.md) | LZ4 and benchmark gzip controls with independent output validation and complete IC call costs |
| [Tripwire, IC Wire and Candid](protocols/tripwire-20/README.md) | Twenty matched argument/return scenarios, whole-update instructions and separate-image Wasm sizes |
| [Typed Tripwire orders](protocols/tripwire-nested-lists/README.md) | Nested addresses, bounded fixed/variable record lists, selective rejection and matched Wire order processing |
| [Tripwire input preparation](protocols/tripwire-path/README.md), [persistent uploads](protocols/tripwire-storage/CONTRACT.md) | Checksum-free input-path comparisons and direct Nyxus / streamed Hylix uploads with exact readback and lifecycle checks |
| [Minima](minima/README.md), [paper additions](minima-papers/README.md), [writes](minima-writes/README.md) | Fixed-width collections, sketches and complete mutation/build workloads |
| [Ashroot overhead](ashroot-overhead/README.md) | Prepared collection costs, direct integrity controls and matched Ashroot API measurements across all three engines |
| [Ashroot schema scale](ashroot-scale/README.md) | Uncompressed Wasm growth across tables, indexes, relationships and distinct public Wire methods/types |
| [Minima graphs](minima-graph/README.md), [Nyxus graphs](nyxus-graph/README.md) | Exact graph work, lifecycle checks and bounded measurement scopes |
| [Allocator affinity](allocator-affinity/README.md) | Explicit allocation-priority workload and profiles |
| [tools](tools) | Offline collection-report publishers and archive audits |
| [four-way](four-way/README.md) | Historical comparison renderers, Wasm observer and upstream controls |
| [app-scenarios](app-scenarios/README.md) | Historical endpoint renderers and reference protocol/control |
| [retained-native](retained-native/README.md) | Offline rendering of earlier native-collection measurements |
| [memory-scale](memory-scale/README.md) | Independent raw Wasm memory diagnostic |
| [reference](reference) | Imported Motoko reference sources, harnesses and measured samples |

The previous encoded Store benchmark executables are removed. Current complete
workload runners live in [RRT Heavy16](rrt/README.md); current collection operation
matrices still need fresh qualification. Historical measurements and build
captures are in the [archive](../research/archive/benchmarks/README.md), with
attempts explained in [experiments](../research/experiments/README.md).

The obsolete encoded collection-API inventory and shard tooling is preserved in
[its source archive](../research/archive/tools/2026-10-25-encoded-collection-api/README.md).
It depends on removed scoped bindings and fixture runners. The ordinary offline
report publishers and reference controls listed above remain maintained here.
