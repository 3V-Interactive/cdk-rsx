# Clean checkout admission for lower-layer runners

Starting factory `5311afe5bdb3463276d3310c744084f4b11a3c0f`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. This host-only change addresses
the independent review's R1 clean-factory admission requirement. SDK source,
proof bodies, manifests, tool installations and solver budgets are unchanged.

Allocator refinement, buddy acquisition, slab allocation, slab release and the
experimental slab representation comparison now snapshot factory/SDK revisions
at entry and refuse a dirty factory before tool work. Their existing consumption
checks also require the factory to remain clean at that same revision. This
catches unrelated uncommitted source and a commit made during authentication,
staging, compilation or proof search instead of recording a later revision as
the original starting identity. Existing SDK, source, staging, tool and report
checks remain active.

Buddy acquisition additionally requires regular, nonsymlinked metadata and staged
files before consuming their hashes. A same-content metadata symlink no longer
passes merely because its digest matches. The other runners retain their existing
regular-file checks; experimental representation uses the shared slab-release
postcheck and remains `EXPERIMENTAL_UNQUALIFIED`.

The focused mutation regressions exercise dirty entry in all five runners,
factory changes after compilation, changes during initial authentication,
same-content metadata/staging symlinks, and rejection before report/inventory
consumption. They test admission, not a new allocator or SDK theorem.

```sh
python3 -m unittest discover -s verification/tools -p test_runner_clean.py
python3 verification/tools/allocator_refinement.py positive --translate-only
python3 verification/tools/buddy_acquire.py positive --translate-only
```

Frozen-source host tests and actual strict-erasure translation/inventory checks
are recorded after qualification below. Translation-only results are not fresh
solver proofs or newly qualified cross-verifier imports. Previous theorem results
retain their original source identities and assumptions. No product benchmark
is needed for these host-only admission changes. Generated translations, logs
and inventories remain ignored pending review and cleanup.
