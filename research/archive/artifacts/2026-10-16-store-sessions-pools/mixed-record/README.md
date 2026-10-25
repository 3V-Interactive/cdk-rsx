# Mixed-record field qualification

This fixture measures ordinary root-bound service methods against one complete
module record containing a counter, a sentinel, an 8192-byte bounded byte field,
and fixed opaque child handles. The same application source compiles against the
frozen baseline and the candidate Store. It uses existing generated field
getters/setters, with no optimized-only API or raw Store access in business code.

The three workloads are scalar read, scalar write, and replacement of one
`ChildPair { first: MemoryHandle, second: MemoryHandle }` field with two copies of
the same child. `ChildPair` is an ordinary `Persistent` record. Replacement alternates
two existing children. Separate saved fields pin both children throughout timed
calls, so construction and retirement are not charged to field replacement.
Each replacement changes the field; this is not a no-op setter benchmark.

Every baseline/candidate run contains three fresh installs per placement
(retained and stable), three workloads, and counts of 100 and 2048 operations:
36 measurements. Each measured call restores the installed snapshot. The root
only attaches memory and binds the Records service; Records owns both its payload
and its opaque child attachments.

Instruction intervals use IC `performance_counter(0)`. The body includes root
scope acquisition/finalization. The inner interval includes the actual service
operations; the child-handle workload also includes its two initial field reads.
Argument validation, Candid processing, install/construction and subsequent
verification are outside both intervals. These are instruction counts, not
complete charged execution totals or latency measurements.

After every measured call the runner checks every payload byte, both child
markers through ordinary public child methods, scalar state, and live-resource
counts. The result JSON stores the payload's length/hash instead of duplicating
8192 verified bytes in each row. All replacement counts are even, so the final
duplicate field points back to the initial first child.

Each fresh install also runs a separate untimed lifecycle check. Removing the
first saved edge leaves the first child reachable twice through the duplicate
field. Replacing that entire field then removes its last two saved edges. The
runner verifies that only this last step reduces the live-resource count by one;
the surviving second child remains callable. This checks retirement, not a
promise of immediate physical descendant reclamation.

Build one source cohort (all output remains inside this repository):

```sh
bash build.sh SOURCE_REPO ARTIFACT_OUTPUT CARGO_TARGET_DIRECTORY
```

The script copies the fixture into the output directory and rewrites only the
dependency paths in its manifest. `source-manifest.json` records that exact build
input after lock resolution and before compilation, then verifies it after the
native/Wasm builds. The runner verifies those files before and after execution,
pins the accepted PocketIC binary hash, records its own compiled-in source hash,
rejects an existing output file, and rechecks both Wasm hashes after execution.
The parent qualification also archives the selected Store/CDK source and
checks its production fingerprints. The script uses the current repository's
pinned compiler and Wasm flags for both cohorts.

Build the independent runner with the pinned compiler and a shared target directory:

```sh
source /srv/shared/code/icrustmem/ver1/tools/env.sh
CARGO_TARGET_DIR=SHARED_TARGET RUSTFLAGS='' cargo build --manifest-path runner/Cargo.toml --release --target "$ICRUSTMEM_HOST_TARGET"
SHARED_TARGET/HOST_TARGET/release/mixed-record-runner baseline ARTIFACT_OUTPUT baseline.json POCKETIC_16_BINARY
```

Pass the final artifact directory and a distinct output JSON for the candidate.
Run the same runner binary for both cohorts. Compare per-call and per-operation
body/inner medians across the three trials, keeping placement and operation count
separate. Report Store allocation bytes/blocks alongside IC Wasm/stable capacity;
capacity is not live application bytes or peak transient usage.
