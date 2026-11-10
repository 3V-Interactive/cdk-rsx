# Native fuzzing

Keep all fuzz code, seeds, documentation, private tools/caches and run output
beneath this directory. SDK sources and every other directory are read-only.
Exercise the actual SDK implementations; independent models describe expected
results and must not replace the algorithm under test. Keep unsafe harness
operations within the implementation's documented contracts. Generate invalid
inputs only at APIs which promise to validate them.

Each input owns fresh state and cleans up every allocation. Model initialized
bytes, exact live layouts/identities and expected refusal semantics. Do not read
uninitialized payload or poison allocator metadata. A native caught panic is
not rollback: discard any failed state and start a fresh input.

No PocketIC. One process owns each build target/cache. Assigned worktrees may
build with their own tests/fuzz/tmp/ caches; never share writable caches across them.
Workers may adjust local wiring to validate assigned targets, but root owns the
committed manifests, lockfile, target registration and runner integration.
Keep the pinned SDK compiler, offline dependency controls and fixed seeds.
Commit harnesses, Cargo.lock, authored hex seeds and reduced regression cases;
ignore generated corpus, crash artifacts, logs, binaries and caches in tmp/.
