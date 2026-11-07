# Hylix release invalidation through the real descriptor cache

Lane E begins from factory `c649e2843` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Qualification results will be
recorded below; authored targets alone are not proof results.

The earlier coalescing proof checks complete release/list/retirement methods
through seven direct descriptor rows. This caller checks the actual
`release_slab` invalidation prefix through its first `save_slab`, ending
immediately before the first neighbor branch. Only the method name changes
to `release_invalidation_prefix`; the original signature, statements and
resolved actual cache calls remain. The entire source method and exact cut
are pinned, and the canonical guard rejects altered dispatch or statements.

It compiles complete actual 16-slot `Arena::slab`, `save_slab`, `flush_slab`,
`publish_slabs`, `admitted_class`, `address`, `descriptor` and `validate_slab`
with actual Arena/Slab/Allocator/Block declarations and the descriptor codec.
The owning initialized 8KiB image and supplied writable I/O implementation
are selected unchanged from the histories proof. Initial provider ownership,
valid layout and the admitted graph/cache coherence are supplied premises;
there is no production allocator-constructor or WorkingSet theorem.

The graph has a live 512-byte guard at 6144, a free left extent at 6656 and
the released extent at 7168. Protected descriptor keys 4096 and 5120 collide
in the actual cache; the live guard's key 4160 occupies another slot. The
current descriptor island is 5120..5632 and its next cursor is 5184. Earlier
islands/descriptors and allocation histories are not reconstructed. A dirty
canonical left descriptor initially overlays an older backing counter. The
actual token admission path accepts both original live tokens before any
invalidation. The caller then supplies the final-slot live-zero descriptor;
this caller does not prove the preceding slot release or import authority
from a scalar count.

The prefix must write back the dirty neighbor, install the exact canonical
invalidation, and refuse the old token immediately, while the old physical
descriptor still describes a live allocation. An immutable colliding read
must preserve that refusal and the neighbor's final canonical bytes. Actual
publication persists the invalidation, leaves an empty dirty bitmap and
retains the live guard. Checks cover the exact two-write trace, unchanged
allocator frontier/list state, live-payload byte6200, image identity and a
separate foreign owner's bytes/identity. Both descriptor counters range over
all valid 24-bit values, including exhaustion.

A separate lower kernel checks the unchanged actual `Image::write` with
arbitrary 64-byte input, an arbitrary observed position/value in the 8KiB
image, and one of the three exact descriptor destinations. It checks exact
selected byte effects or the exterior frame. This is the actual supplied
provider implementation, not the production WorkingSet/Memory backend.
The exact trace and lower frame remain separate checked components; there
is no automated contract import lifting the complete caller to arbitrary
initial byte positions. Safe Rust ownership and the pinned native64 compiler,
verifier and standard models remain explicit physical/provenance boundaries.
No whole coalescing, arbitrary graph/history, full deallocate/header-cache,
Wasm/IC or rollback theorem is inferred.

The semantic negative falsely claims the unpublished invalidation still
admits the old token. A resealed canonical control removes actual collision
writeback and must be refused. The native complement executes full unchanged
selected coalescing/cache/list/retirement methods at all 8192 byte positions
and four counter cases (32768 scenarios), plus four invalidation-prefix
scenarios. Six existing complete-SDK histories/coalescing/reopen/failure tests
run separately. Native execution does not extend the formal prefix scope.

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/hylix_cache_coalescing.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_hylix_cache_coalescing
python3 -B verification/tools/hylix_cache_coalescing.py audit --output /original/run --seal-sha256 ORIGINAL_SHA256
```

The runner independently inventories every authored assertion/cover before
execution and pins complete implementation/lower-image fragments. Generated
output stays under ignored `verification/tmp/`; original producer artifacts
and seals remain for independent integration review. No SDK source changed.

## Unqualified whole-coalescing frontiers

The first whole-image caller at `ccfc17b6b` reached the unchanged 90-second
Kani harness cap (90012ms, exit1, no qualified checks). Its original run is
`hylix-cache-coalescing-20261107T194811Z-tail-fb084157`. Its selected native
32768-scenario complement passed, which does not qualify the formal caller.
The smaller scalar/fixed-payload caller at `c962b93dd` also reached 90012ms
at the same unchanged cap (exit1, no qualified checks), in
`hylix-cache-coalescing-20261107T195147Z-tail-eb438218`. Neither exports a
theorem or successful seal. No further whole-coalescing SAT retry is made.
The distinct invalidation-prefix cut targets the actual cache/stale-token
seam without claiming the remaining coalescing graph transition. No bound,
production algorithm or ordinary safety check was changed.
