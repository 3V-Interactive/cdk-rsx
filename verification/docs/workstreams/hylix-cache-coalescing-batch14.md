# Hylix release invalidation through the real descriptor cache

Lane E begins from factory `c649e2843` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Reviewed source qualifications
are recorded below; authored targets alone are not proof results.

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

The source population fixes counters at 7/11, an initialized payload byte 91
at 6200 and a live guard. Protected descriptor 4096 has a dirty canonical
counter 7 overlaying counter 6 on disk; released descriptor 5120 collides in the
actual cache and starts physically live with counter 11. The actual token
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
retirement methods at all 8192 byte positions and four counter cases (32768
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

All four exit 1 with zero qualified checks; no budget or safety check was
changed. The `wide-prefix-research` and `byte-frame-research` commands retain
the latter two authored experimental targets and are excluded from default
qualification. The shared `kani.result_status()` classifies them as
`EXPERIMENTAL_UNQUALIFIED` even if a future complete report succeeds; the
producer seal and independent audit both consume that classification.
The byte-write target has arbitrary 64-byte input and one arbitrary observed
position/value in an otherwise zero initialized 8KiB image; it is neither a
whole-image arbitrary-state law nor a production Memory refinement. No
arbitrary-byte lifting or automated physical-resource composition is claimed.
The full coalescing remainder, final publication join, allocator histories and
production WorkingSet remain open beyond earlier separately checked kernels.

The first fixed-counter negative at `e08544f53`, in
`200146Z-negative-f9bb86f2`, found exactly its designated assertion failure
in 15807ms but was correctly refused because its cover followed that failure
and became unreachable. The corrected twins place the cover before their
final assertion. This was a proof-harness error; no runtime defect was found.

## Historical fixed-state qualification

At factory `062ce85876df17cb91ec09d9ce19635eb6d258a0`, all five components
passed and root independently audited every original artifact. The positive
checks three authored assertions and one reachable cover: 908 emitted checks,
897 successes, 10 unreachable implicit checks and one satisfied cover, 20.607s.
The exact negative has the designated one failure and no other failure in
21.296s. Both native complements and the canonical flush-removal refusal pass.
These historical results do not qualify later runner/policy changes.

The original map is
`verification/tmp/hylix-cache-coalescing-20261107T200615Z-cohort-19ae785f/map.json`,
SHA256 `9efbeeb5a3085e1ebb26c38504c4b6e65994b1b2f5790fd3316e34b647ede578`.
Only ignored output holds raw reports, sealed artifacts and binaries.

## Reviewed corrected qualification

Producer `01418a975f57dd524fa24783ccfa5636c63ca4a0`, at the unchanged SDK
pin above, passes all five components. Root independently reconsumed all five
original artifacts after the worker's separate CLI audits. The small positive
checks initial token admission, then backing `first == 11` and
`dirty_slabs == 1`, followed by canonical token refusal. Its 908 emitted checks
contain 897 successes, 10 unreachable implicit checks and one satisfied cover
in 21.161s. The exact negative has 896 successes, the same cover/implicit checks
and exactly its designated one failure in 21.671s. Their seals classify them
as `PASS` and `EXPECTED_COUNTEREXAMPLE`, respectively.

The selected native complement passes 32772 scenarios, the complete-SDK
complement passes six cases, and canonical removal of collision writeback is
refused. All 121 focused tests, documentation links, research index and
whitespace checks pass. No SDK source changed and no runtime defect was found;
the running fix counter remains 2.

Peer review corrected the earlier prose: exact write traces and complete
backing-descriptor equality belong to native/wider experiments, beyond the
small twins. It also required the retained frontier actions to use the shared
unqualified status policy in producer and audit records. A synthetic successful
frontier report remains `EXPERIMENTAL_UNQUALIFIED`. All five staged Rust
populations remain byte-identical to `062ce8587`; this refresh qualifies the corrected
runner declarations and admission, with no wider runtime claim.

Original map:
`verification/tmp/hylix-cache-coalescing-20261107T201502Z-cohort-d7bb451d/map.json`,
SHA256 `d0df2cf04cae045c52744c868f74c395986f7802b604f2f33149224811e115a6`.
Directories below are relative to this worker's `verification/tmp/`.

| Component / original directory | Seal SHA256 |
| --- | --- |
| Source control, `hylix-cache-coalescing-20261107T201341Z-body-control-4fb95728` | `ad6e8926edce9202d3ab5ea161207fb39a757031f759e5f94b79964a029d51d2` |
| Selected native, `hylix-cache-coalescing-20261107T201342Z-native-d673cf6c` | `13dec0110c5c8d2b03ba9f5f0c4f11dc2e1b85e2b3f385d937ddde3ba5f36206` |
| Complete SDK, `hylix-histories-20261107T201344Z-native-565848a7` | `f50b739e75128187837882044001e31254b3a361e5e916fa74a5ab3958657240` |
| Positive, `hylix-cache-coalescing-20261107T201403Z-prefix-290cc8e7` | `34183aea5043591d22cdf5abf813b6fa41934f2c2dffb2d929ab6cc39291f990` |
| Negative, `hylix-cache-coalescing-20261107T201434Z-negative-2cc240b7` | `50d24cb7fda091bd8060d57ba1b2e0a3fcd32283d67bdb0bcf168e8f1019a206` |

These are qualifications of `01418a975`, separate from `062ce8587` and later integration.
The stricter common negative-source gate introduced at main `48ba01f8b` requires
its own combined-source qualification. This notes-only closure performs no
new proof search or native execution. Code is frozen, worker jobs have ended,
and the component lease is free; original ignored artifacts remain for
integration-owner cleanup.
