# Why persistent RRT still costs more than heap HRRT

This source reading uses main `2851edfc`, after the production Candid selection.
It motivates the next Store experiment; it is not an instruction attribution or
an implemented replacement. The [matched heavy16 results](optimized-candid-adoption-2026-10-19.md)
compare complete implementations, so subtracting their totals does not isolate
an unavoidable cost of persistence.

Both hot paths use wasm64 linear memory. Retained data is directly accessible;
ordinary Store access does not serialize the whole graph into stable memory.
The compiled persistent layout, identity, ownership and lifetime machinery are
what differ from ordinary heap containers. The [pinned IC cost model](ic-memory-cost-model-2026-10-19.md)
explains why additional dependent reads and scattered metadata writes can cost
both Wasm instructions and first-access/first-dirty tracking charges. It does
not measure the fraction attributable to either in this workload.

## What current source actually does

RRT Takt stages execution and node heads around workflow callbacks, then publishes
the changed node and conditionally changed execution progress. `NativeMap::get`
reads its native slot and lifts a detached Rust value. `put`/`replace` lower the
value, then look up the current key. That ordering matters: custom lowering or
callbacks must not leave a cached private address authoritative after mutation.
`IndirectMap::assign` reads the old slot, reconciles references, writes the new
slot and publishes a revision. HRRT also stages cloned heads; its publication
uses ordinary BTreeMap/Rc ownership instead of Store resource accounting.

Sources: [RRT engine](../crates/cdk-rsx-takt/src/engine.rs),
[NativeMap](../../ver1/crates/cdk-rsx-collections/src/retained/native_map.rs),
[private slots](../../ver1/crates/cdk-rsx-collections/src/retained/map/indirect.rs),
[reference changes](../../ver1/crates/cdk-rsx-store/src/retained.rs) and
[heap engine](../../hrrt/crates/hrrt-takt/src/engine.rs).

Several optimizations already exist and must not be proposed as missing:

- Map values occupy collection-private slots; each workflow head does not have
  its own globally identified Store resource.
- The index uses compact child links and value addresses with separate leaf and
  branch layouts.
- `ValueSlot` embeds native payload slots up to 384 bytes; larger payloads can use
  a typed Cell. There is no Candid/Wire round-trip on every native slot access.
- `same_references` already skips edge collection for an unchanged reference
  multiset; reference-free values also skip it. Publication still has other work.
- Copying a Store handle does not by itself perform a Rust-style retain/release.
  Persistent owning-edge changes, allocation and eventual retirement are separate.

The [compact typed-page experiment](typed-region-pages-screen-2026-10-19.md)
remains unselected: its four-canister application screen uses 62% more instructions
than the selected Store despite smaller headers and better latency. It changes
index representation, allocation and collection behavior together. This is not
evidence that compact layouts cannot help or that every tracing design is slower.

## Next discriminating Store experiment

Keep the selected compact index, allocator, ownership and reclamation model.
Fuse callback-free execution/node access and scalar publication into fewer
admitted operations. Generated field projections should avoid materializing,
lowering and rewriting unrelated fields when only progress scalars change.
Owning-field replacement still needs exact ownership handling. This tests a
specific duplicated path before introducing another collector and object model.

A validated capability may reuse static and current-operation facts within its
lifetime. It must not retain an arena loan across custom lifting/lowering,
workflow callbacks, memory growth or an await. Reacquire current index authority
after such boundaries. Preserve generations, root ownership, alias multiplicity,
positive-before-negative edge changes, late-trap rollback and upgrade-contract
admission. Generation alone is not proof that an object is still attached to the
root.

The acceptance test is complete heavy16 on the newly selected composition,
including normal publication/maintenance work, rather than one fast field write.
Keep ordinary throughput, latency and memory alongside complete instructions.
No full-memory scan, extra journal or weakened cleanup guarantee is proposed.
