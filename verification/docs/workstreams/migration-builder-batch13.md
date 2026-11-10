# Recursive counted target builder — batch 13

Work begins at factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The SDK/runtime source is unchanged;
runtime-fix counter **2** is unchanged. This lane targets the previously open
recursive target-construction control, not complete physical consuming migration.
Qualification requires the complete admitted cohort and independent original-artifact audit; incomplete preparation runs do not export this contract. Original paths and seals are reported separately and remain ignored.

## Exact source cut

The [runner](../../tools/migration_builder.py) selects complete `build`, `bounds`
and `child_sizes` from SDK `hylix/map_build.rs` and the complete `Node::leaf`
constructor from `hylix/map.rs`. Full source hashes and canonical reconstruction
bind every selection. The unused original specialized functions are strict-erasure
targets; no checked function calls those trusted targets.

The explicit specialization uses scalar `(u64,u64)` key/value rows, a `Next::take`
stream contract, a directly threaded successful target `Storage`, and the
source-known `Map::CAPACITY+1` as a checked fanout parameter. The final encoder
receives that fanout and requires that every constructed Node fits it. The
callback call, global `with_storage` acquisition, generic signatures and recursive
type arguments have exact reversible substitutions. Checked bodies add snapshots,
invariants, arithmetic/sequence lemmas and checked ghost calls; strict erasure
compares them against those explicit specializations.

**The threaded storage excludes a stream/mapper that accesses or allocates in
that same storage.** Actual production releases the TLS storage callback between
node operations and permits mapper allocation. The theorem's noninterference
restriction is additional; it does not prove that original callback case.

## Checked contract

For every admitted even fanout 4–32, native64 height at most 31 and arbitrary u64
count satisfying the initial root/nonroot shape relation, the target constructor
consumes exactly the first `count` scalar rows from the supplied stream. Its
remaining stream is the exact suffix. A nonempty result names a fresh logical
target root whose in-order row sequence equals that prefix; pre-existing live
target sequences are framed. Zero count returns NULL and leaves storage unchanged.
The successful-storage fuel bound decreases by at most `count`.

Initial valid height/shape, a valid stream with enough rows and storage with at
least `count` allocation fuel are caller premises. This is a conservative
successful-allocation bound, not a peak-space or DTS-budget theorem. The source
`height` producer, actual `values`/`transform` wrappers and installed upgrade are
not silently imported from existing finite/Kani results.

Actual `child_sizes` calls actual `bounds`; the initial bound tuple is not
supplied as though already produced. Checked power induction establishes bound
geometry, then checked ghost procedures establish selected-child feasibility and
quotient/remainder occupancy. Each child satisfies the next recursive shape.
The complete source map/collect/Vec computation retains original order and its
sum plus separators equals the parent count.

The logical target in-order view folds the final child/entry after the preceding
prefix, matching how the actual builder appends. Its append and exterior-frame
lemmas are proved. A constructive Reader and ghost-map target store implement
the lower laws with checked refinements. The nonempty caller builds the same 17-row
prefix using fanout 4/height 2 and fanout 8/height 1, preserving an existing target
neighbor and a two-row unconsumed suffix. This establishes satisfiability of the
logical contract, not an Arena implementation.

## Remaining premises and boundaries

`Storage` supplies successful encoding/allocation, fresh logical IDs and previous
target sequence preservation. `Next` supplies exact row consumption. Logical IDs,
row equality and the fixture's ghost map are not physical permissions. Real
production codecs/Arena, affine nested owners, callback allocation, unread-source
protection, source block retirement/reuse and mutable Store/provider composition
remain open. No hypothesis says an already built target has the desired contents;
the constructor derives those contents from the stream and encoder law.

The explicit pinned standard leaves are `u128::pow`, related to a checked recursive
logical power, and `u128::div_ceil`; pinned standard Vec/iterator/numeric laws,
Rust/compiler/verifier/SMT semantics remain trusted. The [source pin](../../tools/migration_builder.toml) records complete production and selected-fragment hashes. The source-known library
leaf hash and unchecked-helper refusal are separate from semantic proof admission.

The checked result is conditional partial correctness. A total-termination
attempt retains its diagnosed failure: the pinned standard models do not mark
`pow`, `max`, `collect` and the two iterator `next` calls as terminating, and the
original for loops require explicit variants in that mode. No termination check
was suppressed and no failed totality target is an exported result. Actual source
cursor well-foundedness and the joined source/target allocator trace also remain
unproved. No Wasm/IC rollback, instruction/latency/size or arbitrary owning-row
claim belongs to this lane.

## Admission, controls and reproduction

Complete canonical staging, factory/SDK identities, source/support closure,
authenticated immutable tools, deterministic environment, exact commands/cwd,
normal 5-second/depth 6 Why3 settings, four jobs, actual exits and the independently
printed complete goal inventory accompany every original. The consumer reprints
the original raw inputs in a fresh report-free tree and rechecks seals, processes,
all reports and canonical source. Raw output stays ignored.

The semantic negative preserves every actual builder/geometry body and changes
one first-key assertion in the reachable different-shape caller. Every other
goal must close. A changed actual separator predicate must fail strict erasure;
separately, a resealed changed original encoder target must fail canonical source
reconstruction before any verifier starts. These controls have distinct meanings.

```sh
python3 -B verification/tools/migration_builder.py all
python3 -B verification/tools/migration_builder.py audit --output ORIGINAL --seal-sha256 ORIGINAL_SHA
PYTHONPATH=verification/tools python3 -B -m unittest test_migration_builder
```

Preparation retained unqualified syntax/visibility and ghost-context diagnostics,
the failed totality check, and incomplete arithmetic/sequence searches. Owned
searches stopped once missing local facts were identified retain their actual
SIGTERM exits. Later closed helper files do not qualify an unproved whole run.
No runtime defect or product change was inferred from those verifier outcomes.

During preparation, standalone flat SMT export had a different post-transformation
task population from the producer's nested proof tree. Flat filename ordinals
were therefore rejected as evidence of the open leaf locations. Copy-only
`why3find prove -r -X -s` diagnostics authenticated the actual remaining tasks;
subsequent local annotations address those exact sequence/capacity facts. This
was a diagnostic mapping correction, not an admitted proof result.

## Reviewed original cohort

Qualified producer `a8b23ee16b3bf79aa8ae10e35f632640ff9bbb4e`, SDK unchanged
at the pin above. Root independently reconsumed all four original artifacts:
complete source/specialization/stage/tool/profile/environment/command/exit
declarations, fresh translated-goal inventories, every proof tree and both
source controls. A second read-only reviewer checked actual source selections,
constructive capacity/freshness laws and the declared boundaries with no blocker.
Review performed no new proof search or native execution.

| Original suite | Outcome | Seal SHA-256 |
| --- | --- | --- |
| `142653Z-proof-6b733a67` | Thirty-two files, 83 goals, 270 discharged leaves | `8f576ffdd1a02b6b9cda9ffef0b0e9d5255901898e713bb7e0eb0bf9bfa9e15d` |
| `142804Z-negative-ac7a7a65` | Same complete 83-goal inventory; exactly one false first-key leaf remains open | `e54c71ace415b336515b4ae96d7603ccebbbe55de5eeb0dd1a6ea4730ba9ad26` |
| `142945Z-erasure-2acf324a` | Designated separator-predicate erasure rejection | `1eb2a5e3ddf42e13247efa7ef31a5c590971b210c3f322ab2e10ceff2d0e73c6` |
| `142947Z-body-dae02546` | Resealed changed original encoder target rejected | `e1edba321896ab03dcb5f3562b8585760d504072ded40a2e45e5b9b379395a9b` |

Original directories begin `verification/tmp/migration-builder-20261107T`
under `playground/verification-20261107-13/d-builder/`. Original cohort map
`verification/tmp/migration-builder-cohort-8d84230c.json` has SHA-256
`ece5a4f321d669e6daa5cb39b3cb93581b6640e5cb01e140b23668aeabfa5b5f`.
Eight component admission tests passed. A separate development native invocation
at factory `41ce783eb`/the same SDK pin ran all four existing `hylix_transform`
tests with the pinned October product compiler. Its ordinary invocation record
is separate from these four formal/source seals; it is not an additional formal
export. The earlier August proof-compiler native attempt failed at unsupported
SDK syntax and supplied no runtime result. The separate
[fresh integrated run](../../../research/verification/qualifications/batch13.md#fresh-combined-qualification) at
factory `035cbd839`/SDK16 passes all four existing transform tests under the
pinned product environment. All physical/totality/callback/root-height
frontiers above remain explicit. Reviewed generated output is removed after
preserving these authored findings.
