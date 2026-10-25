# Motoko EOP signatures and the corresponding RSX boundary

2026-10-18. Research only; no compiler, runtime, SDK, or application changes and no builds.

## Conclusion

Motoko does **not** make an arbitrary heap safe by hashing its Rust-like type names. It combines (1) compiler-enforced persistent type eligibility, (2) a full structural descriptor of the stable root types, (3) a compiler/runtime-owned persistent object and GC format, and (4) generated upgrade hooks that check compatibility before adopting the old stable roots. The IC preserves bytes under KEEP; Motoko performs the language-specific safety check.

RSX already uses KEEP and direct typed retained access. Its reference-free native layouts, collection contracts, module memory versions, and store/platform headers implement substantial parts of this boundary. Extending that to a persistent pointer graph would require an explicit graph/allocator ABI, not merely a larger root signature.

## Provenance

Authoritative Motoko checkout: `/srv/shared/code/motoko_experiments/motoko_sha`, commit `9f6ebeedc547e389a0529b4c91442e46b88fcbe0` (2026-10-13, “Audit prepared plugin types, redaction and GC lifetime”). This is a development fork with enhanced migration and other additions. Its rules below are findings about this pinned source, not a claim about every released Motoko compiler. Untracked `tmp/` was not used or changed.

RSX checkout: `/srv/shared/code/icrustmem`, base commit `8d99e4a31e601bddf0915f938ec31192e20d8ee8`, including the current uncommitted retained implementation. Selected working-file SHA-256 values:

| File under `ver1/crates/` | SHA-256 |
|---|---|
| `cdk-rsx-store/src/retained.rs` | `ff28f6aac5ccfdcbb30e3fc5aedfb8c36bad7257ad051e4c76991ca63744f414` |
| `cdk-rsx-store-derive/src/retained.rs` | `fcb20a5c6c388ade1538981fbcf159503d6a3a3f5bbd7792a630c3d1742dbd38` |
| `cdk-rsx-store/src/module.rs` | `d228925b6203beb8cbe00f48d82214705213d61adc87ee8394549a776b0a2fd8` |
| `cdk-rsx-platform/src/wasm.rs` | `4f97117c6156bb774385bc4dad13f94e15c63cd293515c443b0339aae33dfc3a` |

## What is persistent, and what is checked

The compiler's `stable` predicate recursively accepts data, mutable data, arrays, records, variants, actor references, and shared function references. It rejects async values, local functions/closures, modules/mixins, and abstract types without an exposed stable representation. Shared function references are remote call identities, not a retained local function-table slot. See [type eligibility](/srv/shared/code/motoko_experiments/motoko_sha/src/mo_types/type.ml:935) and [`stable`](/srv/shared/code/motoko_experiments/motoko_sha/src/mo_types/type.ml:1021).

The compiler selects stable actor variables and constructs a **stable subrecord**. Its fields are optional wrappers around the top-level immutable view of each variable; nested mutable objects keep their mutability. Pre-upgrade saves that record of existing values, not a recursive copy of every object. The strongly reachable graph survives through those roots; transient bindings are reconstructed and objects reachable only from obsolete transient roots become GC candidates. Weak references do not turn their targets into strong roots. Physical KEEP retention of old bytes is distinct from continued semantic reachability. See [stable fields/root type](/srv/shared/code/motoko_experiments/motoko_sha/src/lowering/desugar.ml:687), [root construction](/srv/shared/code/motoko_experiments/motoko_sha/src/lowering/desugar.ml:920), and [GC roots](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental/roots/enhanced.rs:6). The runtime also has roots for type descriptors, regions, and internal bookkeeping; the stable subrecord is not the entire runtime root set.

There are two schema artifacts:

* **Textual stable signature:** `.most` and normally `motoko:stable-types` metadata describe stable fields/types, including pre/post migration signatures. Compiler tooling can compare old post-state with new pre-state. This fork omits the custom metadata section under `--enhanced-migration` while retaining `.most` generation/validation and the runtime check. See [signature construction](/srv/shared/code/motoko_experiments/motoko_sha/src/lowering/desugar.ml:917), [offline comparison](/srv/shared/code/motoko_experiments/motoko_sha/src/pipeline/pipeline.ml:289), and [metadata omission](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:14255).
* **Runtime memory type descriptor:** the compiler emits a Candid-derived persistence type graph and a table of relative offsets, as two blobs. Persistence encoding adds representation-sensitive distinctions such as mutable aliases and tuples. It encodes constructors, field/tag identities, child type references, and function/service types; it is **not a digest**. The old descriptor is retained as GC-managed data. The RTS builds temporary absolute-pointer tables and compares the two graphs recursively with a pair cache. See [descriptor generation](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:9450), [encoding](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:7300), [relocatable descriptor](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence/compatibility.rs:16), and [comparison](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence/compatibility.rs:152).

Field-name hashes identify labels inside these representations; they are not a checksum proving heap safety. Likewise `typ_hash.ml` is a separate compiler type encoding, not the retained heap compatibility mechanism.

## Upgrade sequence and compatibility rules

The generated Wasm start calls `initialize_incremental_gc`, which enters `initialize_memory` and checks the persisted physical format version before resuming the old GC state. Fresh transient static roots are then registered. The generated post-upgrade hook invokes actor initialization. Crucially, `EnhancedOrthogonalPersistence.load` calls `register_stable_type` **before** loading/projecting stable actor fields. The RTS traps with `Memory-incompatible program upgrade` if the descriptors are incompatible; only success installs the new descriptor. Recovery then creates a new shallow stable record, reusing matching old field values and leaving new fields to their initializers. See [start ordering](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:14293), [GC initialization](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental.rs:43), [version check](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence.rs:129), [load ordering](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:9480), and [runtime rejection](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence.rs:236).

This is generated canister code calling the linked Motoko RTS, not an IC type checker or a required user-callable hidden query. Compiler/tool checks provide earlier diagnostics; the runtime hook supplies the non-bypassable check for ordinary generated upgrades. `dfx` warnings are a separate tooling layer; its implementation was not audited here. Generated `assign_stable_type` deliberately bypasses comparison when saving a known current root or completing a compiler-typed migration; it is not the ordinary adoption path.

Observed pinned compatibility rules:

| Change | Ordinary upgrade in this checkout |
|---|---|
| Add stable actor field | Allowed; initializer supplies its value. |
| Change top actor `let`/`var` | Allowed; the saved root fields themselves are not aliased. |
| Drop stable actor field | Rejected without explicit migration. |
| Add/remove nested record field | Rejected without explicit migration. |
| Change nested mutable payload | Invariant: requires matching types. |
| Widen immutable `Nat` to `Int`; add variant cases | Permitted in covariant positions. |
| Change tuple arity; wrap existing data in `Option` | Rejected; no conversion is silently performed. |
| Other incompatible change | Typed explicit migration checks its input contract, then runs conversion code. |

Sources: [frontend loss prevention](/srv/shared/code/motoko_experiments/motoko_sha/src/mo_frontend/stability.ml:114), [RTS rule summary](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/idl.rs:652), [nested/main record rules](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/idl.rs:851), and [typed migration input](/srv/shared/code/motoko_experiments/motoko_sha/src/lowering/desugar.ml:836). The [official EOP design page](https://docs.internetcomputer.org/languages/motoko/fundamentals/actors/orthogonal-persistence/enhanced/) describes broader field-removal compatibility; **this pinned fork's implementation is stricter**.

## The separate physical heap contract

The schema comparison assumes a representation already shared by compiler and RTS: tagged values, object headers/forwarding pointers, field-hash blobs, mutable boxes, arrays, pointer interpretation, barriers, and the partitioned allocator/GC. An explicit persisted `VERSION` guards that physical contract. Persistent metadata contains both the stable roots/descriptors and incremental GC/allocation state. Its location is **4 MiB + 512 KiB**; the heap begins at **5 MiB**. The older top-of-file prose is not the address authority. See [metadata/version](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence.rs:29), [object shape](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:4056), and [persistent GC state/layout assertions](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental.rs:134).

The `FINGERPRINT` is initialized branding: the reviewed initialized-state path compares **VERSION**, not the fingerprint contents. Format safety therefore depends on maintaining the layout invariants and bumping/versioning changes correctly, not on a compiler automatically hashing all RTS internals. This fork also has explicit initialization for some appended metadata fields. It rebuilds new static roots and resynchronizes a fresh Wasm GC global from persisted authoritative state. The linker reloads RTS static data into reserved space; local code pointers are excluded from stable types. See [metadata initialization](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence.rs:87), [GC global resync](/srv/shared/code/motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental.rs:43), and [static segment handling](/srv/shared/code/motoko_experiments/motoko_sha/src/linking/linkModule.ml:1310).

Compatibility comparison walks **type descriptors**, not every application object. Normal EOP recovery reconstructs the root record; GC still walks live objects incrementally. An application migration can traverse the data it converts. Graph-copy stabilization is the separate escape route for changing the physical persistent heap format, and does traverse/encode the graph. Thus neither “every upgrade scans the whole heap” nor “nothing ever walks the graph” is accurate. See [graph-copy fallback](/srv/shared/code/motoko_experiments/motoko_sha/src/codegen/compile.ml:9526) and [official format-migration rationale](https://docs.internetcomputer.org/languages/motoko/fundamentals/actors/orthogonal-persistence/enhanced/#graph-copy-based-stabilization).

## RSX comparison and design recommendation

| Boundary | Already present in RSX | Additional requirement for a broader direct persistent heap |
|---|---|---|
| Native value representation | `Retained: Copy`; reference-free, all non-padding bits valid; derived plain `repr(C)` record ABI includes size/alignment, field names/offsets and child ABIs. | Define admissible owning/reference types and their transitive representations before permitting pointers. A signature cannot stabilize arbitrary `std` internals. |
| Collection representation | Retained Map/HashMap/Vec contracts bind their format and native element ABIs; Map includes node geometry; HashMap includes `HASH_SCHEMA`. | Preserve/version node, directory, capacity/probing and link formats. Changed `Ord`, equality or hashing semantics may require reindexing even with identical byte layouts. |
| Root/module schema | `MemoryContract` has an explicit `vN` revision; catalog checks schema, recursive object contract and revision on open. Opaque module handles compose through the store's resource graph. | Keep root identity and typed `v1 → v2` conversion as the application boundary; do not replace composable ownership with raw Rust roots. |
| Physical storage/allocator | Store magic/format and platform retained magic, wasm64 profile, arena identity/bounds are checked; runtime allocator remains transient. | A persisted allocator additionally needs a versioned header/free-list/allocation ABI and stable root anchor; include pointer model, alignment, allocator ownership and lifetime rules. |
| Upgrade bindings | KEEP and controlled retained startup already exist; native access already uses typed loads. | Rebuild transient services/code bindings; never retain references, borrows or callbacks tied to the previous binary. Check format/schema before exposing typed roots. |

Anchors: [`Retained` safety contract](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/retained.rs:43), [derived ABI](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store-derive/src/retained.rs:59), [Map contract](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-collections/src/retained/map.rs:74), [HashMap contract](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-collections/src/retained/hash_map.rs:705), [catalog comparison](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/module.rs:107), [open before root access](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/module.rs:294), [store format check](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage.rs:1285), [retained platform checks](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-platform/src/wasm.rs:49).

Recommendation, not implementation: generate as much of the value/reference contract as possible at compile time, retain explicit library/allocator format versions, and validate them at startup/root/module conversion boundaries. Strict identity plus an explicit migration is sufficient; RSX need not reproduce Motoko's entire structural subtype engine to offer safe upgrades. No per-lookup schema comparison or new GC follows from this research. Hash identifiers remain trusted contract identifiers, not proofs against collisions, incorrect unsafe implementations, semantic changes, or corrupted arbitrary images.

Open limits: no released compiler-version compatibility matrix or historical format-migration test was audited; no `dfx` implementation was inspected; no claim is made that these signatures infer semantic `Ord`/Hash changes or validate every existing object byte. The report establishes the pinned check paths and their representation assumptions.
