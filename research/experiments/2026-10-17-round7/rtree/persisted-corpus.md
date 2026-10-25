# Persisted RTree corpus comparison

`persisted_corpus.rs` is an isolated raw-Store native diagnostic. It uses only
APIs present in baseline `cf3cede` and caller candidate `fb4efc247…d08c5`.
The build/measurement owner runs it unchanged on both sources, using the pinned
workspace compiler and existing target directory.

Temporarily copy it to
`ver1/crates/cdk-rsx-collections/tests/round7_rtree_corpus.rs` and run
`cargo test --locked -p cdk-rsx-collections --test round7_rtree_corpus` from
`ver1` after sourcing `tools/env.sh`. Set `RTREE_CORPUS_SEED` to one shared empty
image directory and `RTREE_CORPUS_OUTPUT` to separate baseline/candidate output
directories. The first invocation creates the empty image; both invocations open
those identical bytes, preserving the random Store identity. Record hashes of
the two seed files and the diagnostic source before and after each run.

Each run writes 42 files: two placements, seven checkpoints and three files per
checkpoint. Two contain the exact retained/stable persistent backings; the third
contains result entries, visited-node counts and serialized cursors from
three-result/one-node pages. Every cursor is decoded before resuming; every
checkpoint checks the result multiset against the in-memory model and reopens
both backing images. Compare the complete matching file sets byte for byte and
record SHA-256/length for every file. Remove the temporary integration-test copy
after both runs.

The fixed trace inserts 532 shuffled entries spanning points, collinear lines,
rectangles, extreme i64 coordinates, an all-domain rectangle and 17 exact
duplicate pairs. Checkpoints after 16, 128 and 532 inserts exercise splits and
root growth. Shuffled removals to 384, 32 and zero entries exercise condensation
and root collapse; reinserting 32 entries exercises freed storage reuse.

This proves persisted byte identity and exact traversal/cursor behavior for this
finite corpus. It compares logical Store bytes, including its allocator state,
not native transient allocator memory or the canister's complete Wasm heap.
It supplements source proof and the existing randomized/recovery tests; it is
not a universal equivalence proof or an IC performance measurement.

The executed comparison passed for baseline `e8ac511f…52bf0` and caller
`fb4efc247…d08c5`, using diagnostic source
`14dddbdc32c4b2f710386de753c5f8149039d248d0ff4412e682f0b02c0c7adb`.
The [receipt](../../../archive/artifacts/2026-10-17-round7/rtree-corpus/execution.json)
records two successful runs, unchanged seed hashes and byte identity for the
exact 42-file sets. Both sides are retained in the verified `images.tar.gz`
archive beside the receipt; redundant uncompressed outputs and the temporary
integration test were removed afterward.
