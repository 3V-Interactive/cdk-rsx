# Canonical build dependency provenance audit

Status: phase-3 Chat content-freshness revalidation passed with an exact Wasm
match. Other artifact checks remain pending. This is
not a claim that any saved IC artifact is stale. The later shared-target failure
was a separate native ValueSlot test: Cargo reused a procedural macro built from
another worktree because file mtimes did not establish content freshness.

The recorded IC measurements describe their exact saved Wasm artifacts. Source
snapshots establish which inputs were present, and before/after guards establish
that those inputs stayed unchanged during a build. Neither establishes the
origin of every dependency already cached in the target directory. A `Compiling`
line is useful invocation evidence, not a complete dependency-origin proof.

| Saved artifact | Native Store derive | Native Store / Reactor / Rechain / Takt | Wasm runtime crates |
| --- | --- | --- | --- |
| Phase 1 Chat and Fourcans | Explicitly compiled | Explicitly compiled | Explicitly compiled |
| Phase 2 Chat and Fourcans | Explicitly compiled | Explicitly compiled | Explicitly compiled |
| Phase 3 Chat and Fourcans | Explicitly compiled | Explicitly compiled | Explicitly compiled |
| Current-main59 Chat | Reused cache | Explicitly compiled | Explicitly compiled |
| Current-main59 Fourcans priority | Reused cache | Only changed Takt compiled | Only changed Takt compiled |
| Ranked-edge focused safety | Explicitly compiled | Store compiled; fixture does not use RRT | Store compiled |

The native phase-1 and phase-3 builds also explicitly compiled the SDK macros,
executor, sys, timers and Takt generator. Phase 2 reused those unchanged inputs.
Wasm builds normally reuse the host procedural macro produced by the preceding
native stage. Exact commands, complete local crate invocation lists, saved
artifact hashes and compressed original logs are in [receipt.json](receipt.json).

There is a useful negative control for the current-main59 Chat cache reuse.
Commit `59e3bfa1` has no `Retained::same_references` method. The phase-3 derive
emits implementations of that method, so using that newer macro while explicitly
recompiling the old Reactor/Rechain types should fail to compile. This makes the
specific newer-macro contamination unlikely; it does not prove every historical
cache dependency correct or replace direct artifact identity checks.

The saved Wasms contain absolute SDK source, compiler/registry and generated
`OUT_DIR` paths. Recreating original source/target paths avoids an unrelated
cause of hash differences. The sparse detached phase-3 checkout was restored at
its original path and matches all 287 saved Chat and 331 Fourcans captured inputs.
The guarded phase-3 Chat content-freshness rebuild completed with all seven
canonical outputs byte-identical, including the 3,995,138-byte Wasm
`d42da1c60e6c3868669550d8139c9837148a7aaaac22d68b9dbea1b7cf4f4445`.
The entire source snapshot also matches byte-for-byte. The log confirms both
the mtime-to-content transition and rustc checksum flags, and retains explicit
local derive/runtime compiler invocations. See the [fresh-build receipt](phase3-chat-revalidation/receipt.json).

The first mode transition rebuilt previously timestamp-fingerprinted dependencies;
its build wall time is recorded separately. The exact executable match validates
the saved phase-3 Chat measurements without a new workload. It does not validate
every other historical artifact. Current-main59 has the negative-control evidence
above, and Fourcans controls remain individually pending.

Next: prioritize the newly combined runtime's short exact-work screen after its
focused native and generator freshness gates. The combined build serially reuses
the now content-warm Chat target with 16 jobs. Results remain provisional until
full SDK regression qualification. Do not infer stale code from a different
artifact hash until build configuration and embedded paths have been checked.
