This isolated candidate caches the admitted `PhysicalDirectory` pointer in the
transient Wasm `Image`. The retained Directory Box is allocated once and never
moved, freed or replaced; directory growth changes only its slots Vec buffer.
Individual module conversion changes a slot's cell pointer and binding epoch,
not the Directory Box. Cloning an Image copies the same nonowning capability.

Fresh initialization writes the existing protected anchor and returns the actual
Box pointer. Unsafe reopening retains the existing startup/arena contract,
anchor magic, checked extent, alignment and retained-domain checks before
reconstructing pointer provenance. Ordinary directory access uses that admitted
pointer instead of reloading the protected bootstrap anchor. Safe code cannot
construct an unadmitted Wasm Image: fields are private, Default panics on Wasm,
and only guarded initialize/reopen can issue the pointer. This also replaces the
old per-access OPEN flag with the Image's construction invariant.

No retained layout or format changes. `Image` is transient and is not admitted
RetainedData; old runtime bindings are torn down and rebuilt at guarded startup.
Namespaces, module generations, binding epochs, ownership, scoped loans, physical
module contracts and stale-handle checks are unchanged. Only short internal
directory closures create mutable references; none invoke application callbacks
or allow a directory reference to escape. The accepting catalogs already hash
backend.rs as source policy.

Native Store/Fourcans checks cover the shared ownership/access behavior. Actual
Wasm pointer adoption, growth, rollback, KEEP and full-workload page charges are
separate artifact gates. Avoiding a bootstrap read is a hypothesis until measured
on the complete matched workload.

All 37 existing native Store/Fourcans behavior and compile-failure checks pass,
with 652 source inputs unchanged during verification. This does not execute the
Wasm-only cache path. Raw logs and the compact receipt are outside the worktree
at `rrt/tmp/perf-round12/store-access/directory-cache/`.
