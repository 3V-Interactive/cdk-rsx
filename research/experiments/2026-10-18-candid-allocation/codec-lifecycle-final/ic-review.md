# Independent IC review

Read-only source and artifact audit passes. Fixture `08f16d16` has no SDK-crate
diff from selected `1342f5ef`. I independently hashed all 25 execution inputs,
all 385 identical before-build / after-build / after-run source entries, all nine
recorded artifact/tool files and the three executed host-source files. The two
actual Wasm hashes differ; their profiles are memory64 with the unchanged
6-GiB limit and a static heap base of 1,146,496, below the 2-MiB runtime boundary.

The host assertions and recorded addresses/checksums establish real decoded
compact ownership across suspension, four compact and eight fallback escaped
pins, compact query discard before exhaustion, general fallback under pressure,
active-selection trap rollback, known-compact payload/root rollback, and
64-KiB origin-migrating reallocation. Release outside codec scope permits reuse.
Changed-binary, quiescent KEEP preserves the root, resets transient ownership
with allocator state, and permits another successful decoded async operation.

The explicit peer close/release gate proves overlap without elapsed-time
assumptions. Each continuation uses an actual IC callback context. The earlier
fixed-delay failure remains a separate fixture preflight; no allocator failure
is inferred from it. This focused gate is behavior evidence, not a fault trace,
performance result, arbitrary heap-persistence guarantee or substitute for the
separate broader application/collection suites. No blocking IC/lifetime issue
found.
