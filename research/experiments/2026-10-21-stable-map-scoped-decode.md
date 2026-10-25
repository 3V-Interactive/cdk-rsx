# Scoped stable Map node decoding

Base: `a86862d7`. The commit containing this note identifies the candidate.

The busy RRts source trace identified full-node copied reads and incremental
decoded-vector growth. Structural reads now decode from `Storage::read_with`,
and reserve entries and branch children from the validated live count. A missing
insert decodes its working root during the existing scoped read. Iterator frames
still own their encoded bytes across calls. No layout, ownership, admission,
workload or algorithm changes are included.

Native allocation/copy observation for a dense `Map<u64, u64>` leaf (31 keys,
1,016 encoded bytes):

| Observation | Base | Candidate |
| --- | ---: | ---: |
| Copied node bytes | 1,016 | 0 |
| Zeroed allocation bytes | 1,016 | 0 |
| Reallocations while decoding | 3 | 0 |
| Allocation calls while decoding | 2 | 1 |

The candidate's leaf destination is 496 bytes. A dense branch uses two exact
destinations totaling 1,008 bytes, with no copied node bytes, zeroed allocations
or reallocations. The observer lends initialized bytes without provider
allocation, so these figures diagnose collection machinery only. Later
structural insertion may grow an exactly reserved destination. These are not
complete-workload performance results.

Validation used the workspace-pinned `nightly-2026-10-15` compiler, the shared
`ver1/.cargo-home`, checksum freshness and the exclusively leased native target
`rrt/tmp/perf-round12/ownership-native`:

```sh
cargo metadata --locked --offline --format-version 1
cargo test --locked --offline -p cdk-rsx-collections --lib decode_tests -- --nocapture
cargo test --locked --offline -p cdk-rsx-collections -p cdk-rsx-stable
```

All 135 native tests and doctests pass. New coverage includes unused slots,
inert decoded ownership, invalid headers, generation reuse, logical bounds,
corrupt children, codec errors, pin release before subsequent writes and
retirement callbacks. Existing tests cover ordering, splits/merges, nested keys,
selective replacement, reopen and rollback. Read-only IC review found no blocker.

Logs: `rrt/tmp/explain-20261021/map-decode-{baseline-observer,observer,native}.log`.
The baseline observer deliberately failed its no-copy assertion before the
source change. Wasm lifecycle and matched complete Heavy16 qualification remain
with the combined candidate lane.
