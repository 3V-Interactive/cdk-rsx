# Hylix release invalidation through the real descriptor cache

Lane E begins from factory `c649e2843` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Qualification results will be
recorded below; authored targets alone are not proof results.

The earlier coalescing proof checks complete release/list/retirement methods
through seven direct descriptor rows. This new small caller checks the actual
`release_slab` invalidation prefix through its first `save_slab`, ending
immediately before the first neighbor branch. Only the method name changes
to `release_invalidation_prefix`; the original signature, statements and
resolved actual cache calls remain. The entire source method and exact cut
are pinned, and the canonical guard rejects altered dispatch or statements.

It compiles complete actual 16-slot `Arena::slab`, `save_slab`, `flush_slab`,
`admitted_class`, `address`, `descriptor` and `validate_slab` with actual
Arena/Slab/Allocator/Block declarations and the descriptor codec. The owning
initialized 8KiB image and supplied writable I/O implementation are selected
unchanged from the histories proof. Initial provider ownership, valid layout
and graph/cache coherence remain supplied premises. This is not the production
allocator constructor or WorkingSet implementation.

The source population fixes counters at7/11, an initialized payload byte91
at6200 and a live guard. Protected descriptor4096 has a dirty canonical
counter7 overlaying counter6 on disk; released descriptor5120 collides in the
actual cache and starts physically live with counter11. The actual token
admission path must accept the source token before invalidation. The caller
then supplies its final-slot live-zero descriptor: the preceding slot release
and physical owner derivation are not proved here.

After the source-exact prefix, the positive checks the backing descriptor's
`first == 11` and the dirty bitmap's `dirty_slabs == 1`, then checks that actual
token admission refuses the old token. Initial token admission is also checked.
The exact write trace and complete backing-descriptor equality are assertions
of the native/wider experimental caller, outside these small twins.
Its exact negative twin falsely claims that same token remains admissible;
the reachability cover precedes the false assertion. This is one concrete
bounded dispatch state, with all ordinary native64 safety/unwind checks. It
is not a full-counter, publication, byte-frame or coalescing theorem.

The native complement executes full unchanged selected coalescing/cache/list/
retirement methods at all8192 byte positions and four counter cases (32768
scenarios), plus four wider invalidation-prefix scenarios. It checks final
metadata, the exact five-write trace, payload/image/foreign-owner frames and
stale/live token boundaries. Six existing complete-SDK histories/coalescing/
reopen/failure tests run separately. Neither native population lifts the
formal pending-invalidation scope or proves IC rollback.

The default qualification contains the small positive/negative twins,
canonical collision-writeback control and both native complements:

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/hylix_cache_coalescing.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_hylix_cache_coalescing
python3 -B verification/tools/hylix_cache_coalescing.py audit --output /original/run --seal-sha256 ORIGINAL_SHA256
```

The runner independently inventories every authored assertion/cover before
execution, separates explicit experimental populations and pins complete
implementation/lower-image fragments. Generated output stays under ignored
`verification/tmp/`; original producer artifacts and seals remain for
independent integration review. No SDK source changed. Rust ownership,
provider allocation/coherence and the compiler/verifier/standard models remain
explicit physical/provenance boundaries.

## Open formal frontiers

No theorem or successful seal is exported from these unchanged-cap attempts:

| Source | Caller | Original directory suffix | Harness milliseconds |
| --- | --- | --- | ---: |
| `ccfc17b6b` | Whole coalescing, arbitrary image position | `194811Z-tail-fb084157` |90012|
| `c962b93dd` | Whole coalescing, scalar/fixed-payload observation | `195147Z-tail-eb438218` |90012|
| `e08544f53` | Invalidation prefix plus publication, full counters | `195743Z-prefix-fb543412` |90012|
| `e08544f53` | Actual supplied Image64-byte write, arbitrary observed position | `200005Z-byte-frame-58d7031f` |91021|

All four exit1 with zero qualified checks; no budget or safety check was
changed. The `wide-prefix-research` and `byte-frame-research` commands retain
the latter two authored experimental targets and are excluded from default
qualification. The shared `kani.result_status()` classifies them as
`EXPERIMENTAL_UNQUALIFIED` even if a future complete report succeeds; the
producer seal and independent audit both consume that classification.
The byte-write target has arbitrary input64 bytes and one arbitrary observed
position/value in an otherwise zero initialized8KiB image; it is neither a
whole-image arbitrary-state law nor a production Memory refinement. No
arbitrary-byte lifting or automated physical-resource composition is claimed.
The full coalescing remainder, final publication join, allocator histories and
production WorkingSet remain open beyond earlier separately checked kernels.

The first fixed-counter negative at `e08544f53`, in
`200146Z-negative-f9bb86f2`, found exactly its designated assertion failure
in15807ms but was correctly refused because its cover followed that failure
and became unreachable. The corrected twins place the cover before their
final assertion. This was a proof-harness error; no runtime defect was found.

## Historical fixed-state qualification

At factory `062ce85876df17cb91ec09d9ce19635eb6d258a0`, all five components
passed and root independently audited every original artifact. The positive
checks three authored assertions and one reachable cover:908 emitted checks,
897 success,10 unreachable implicit checks and one satisfied cover,20.607s.
The exact negative has the designated one failure and no other failure in
21.296s. Both native complements and the canonical flush-removal refusal pass.
These historical results do not qualify later runner/policy changes.

The original map is
`verification/tmp/hylix-cache-coalescing-20261107T200615Z-cohort-19ae785f/map.json`,
SHA256 `9efbeeb5a3085e1ebb26c38504c4b6e65994b1b2f5790fd3316e34b647ede578`.
Only ignored output holds raw reports, sealed artifacts and binaries.
