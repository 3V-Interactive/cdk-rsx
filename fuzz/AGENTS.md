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

No PocketIC. Root owns builds and private caches; workers author their assigned
files without launching concurrent Cargo builds or installing tools. Keep the
pinned SDK compiler, offline/reproducible dependency controls and fixed seeds.
Commit harnesses, Cargo.lock, authored hex seeds and reduced regression cases;
ignore generated corpus, crash artifacts, logs, binaries and caches in tmp/.
