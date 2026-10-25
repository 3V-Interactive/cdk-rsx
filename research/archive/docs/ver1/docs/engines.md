# Nyxus and Hylix engines

Store has two implemented engines beneath one actor-owned module tree:

| Engine | Representation | Memory declaration |
| --- | --- | --- |
| Nyxus | Native retained values in persistent heap | Default |
| Hylix | Positional records and offset-backed collections in IC stable memory | Explicit `hylix` option |

An engine is selected per `Memory` declaration and its complete Data record.
One module or service may compose several private memories with different engines
and attach that composition beneath any parent at any depth. This is the intended
granularity; each memory keeps its own access and upgrade contract.

Nyxus uses native retained allocations in preserved wasm64 main memory. The SDK's
ordinary Global allocator is transient. Both claim pages on
demand from platform authority under one six-GiB address ceiling; neither has a
fixed payload quota. KEEP preserves bytes, while certificates and explicit root
restoration determine which native values remain valid.

Hylix shares this Store tree and its scoped services.
`cdk-rsx-engine-hylix` owns an exclusive platform stable64 byte provider, reusable
offset/generation blocks and compiled fixed codecs. Hylix records use
`Store::hylix::Record` descriptors in native module cells; their domain bytes
and offset-backed collections live in stable memory. Mixed Nyxus/Hylix module
contracts therefore still preserve the small directory/attachment/descriptor
anchors with KEEP. This is not a heap-independent stable root.

Stable reads copy into transient heap buffers, and edits write fixed records
back. Every nonempty stable read/write pays per-call and per-byte instructions;
source/destination tracking fees depend on execution-local history. Repeated
access can reuse tracking but does not eliminate API/copy charges. The
[IC cost report](../../../../experiments/2026-10-20-stable-runtime/ic-costs.md)
records the pinned behavior.

Hylix lifetime handling is explicit and performance remains experimental.
The separate [RRts workload](../../../../../rrts/README.md) passes correctness and drained
upgrade gates but is substantially slower than RRT on Nyxus. The previous
Storage switch and encoded retained backend were removed; the new stable arena
does not reintroduce either.

See [runtime memory](../../../../../docs/runtime-memory.md), [status](status.md) and
[the Nyxus guide](nyxus.md).
