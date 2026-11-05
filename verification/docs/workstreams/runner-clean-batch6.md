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

Frozen-source qualification at factory
`db1d4677dc2c8f4123fadd63c41082192edd07e9`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, passes **124 affected/shared Python
tests**, including the five new admission tests and their mutation matrices.
Actual allocator and acquisition translation-only runs both pass strict source
erasure, complete fresh task inventories and all source/staging/tool/checkout
postchecks on immutable Creusot frontend `6jsb7a72jzazhdgzpil4sh0w75lk8a70`.
The cold allocator compilation takes 37.10 seconds and the warmed acquisition
compilation 1.11 seconds; these are host compilation times, not runtime costs.

Translation-only results are not fresh solver proofs or newly qualified
cross-verifier imports. Previous theorem results retain their original source
identities and assumptions. The experimental representation comparison remains
unqualified; this change reruns its host admission tests, not its unchanged
comparison matrix. No product benchmark is needed for these host-only changes.
Generated translations, logs and inventories remain ignored pending review and
cleanup.
