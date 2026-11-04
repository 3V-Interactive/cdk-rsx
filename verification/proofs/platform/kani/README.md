# Physical-provider wrapper checks

Run `python3 verification/tools/platform_providers.py` from the factory root.
The runner imports unchanged production provider implementations and profile
definitions; the only replacement is the explicit Wasm primitive model in
`primitive.rs`. Positive contracts and reachable covers are in `positive.rs`.
The deliberately false growth claim in `negative.rs` must fail exactly once.

The [workstream scope](../../../docs/workstreams/platform.md) describes source
identity, checked properties, native-target qualification, primitive assumptions,
target compilation evidence and remaining physical-resource gaps. This is not
a proof of a WebAssembly VM, relocating Vec allocation, payload zeroing or the
entire runtime page adapter.
