# Nyxus persistent heap engine

Nyxus stores explicitly allocated native Rust values whose bytes are preserved
with IC KEEP and admitted by a compiled representation certificate. It is the
default engine for a Memory declaration and its complete Data record.

Use the [native collection guide](collections.md) and [module conventions](../../convention.md).
Default Global allocations and services remain transient. A retained container
keeps its explicit `Nyxus` allocator through growth and drop. Element types satisfy `NyxusData`,
and the root catalog separately certifies their complete physical representation.

Only the root-owned module tree is persistent application state. Concrete retained
Rc can share immutable values inside that model; service Rc/ModuleRef do not pin
module lifetimes. There is no tracing GC, relocation or arbitrary heap adoption.

The Hylix stable engine shares this module tree while storing domain
records and collections behind stable64 offsets. Its workload correctness gates
pass, but stable performance and explicit ownership ergonomics need work.
Upgrades with unresolved async work remain unsupported; consult [status](status.md).
