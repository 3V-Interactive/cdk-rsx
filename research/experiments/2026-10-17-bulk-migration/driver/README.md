# Flat consuming installation prototype

Final decision: both P0 and P1 are rejected this round. The
[conclusion](conclusion.md) separates the successful consuming proof from the
failed performance gate and records design-only follow-up options.

Source candidate: `6c8f9990839637badef9fdd8a98ada9b6f39571e`, based on
`1eadee26811bbee62521ae24abee52154adda695`. This original candidate passed IC
semantic controls but failed the ordinary-operation performance gate. It is not
accepted. The [payload-only diagnostic](payload-only.md) is a separate frozen
variant awaiting targeted measurement. Neither serves the ordinary opaque-module
root composition.
Main does not currently contain these consuming APIs. Check out the source
candidate or [reconstruct its archived patch](source/README.md) before running
the SDK commands below; a documentation-only checkout is insufficient.

The explicit `actor_memory!(Memory, consuming from Previous => converter)` form
calls the root declaration once per installation execution attempt. The converter
can read its source before returning, schedule one directly attached Map, and
adopt unrelated attachments. Only after checking the complete target record does
the driver begin destructive work. `MapConsumption::new(source, mapper)` accepts
reference-free keys and old/new values; the mapper owns its captures and cannot
borrow the declaration reader. Normal actor upgrades and staged source-preserving
conversion retain their existing semantics.

The source must appear directly once in the saved root and have one persistent
inbound reference. The target must omit that source and attach the fresh target
once. These checks reject both a hidden saved source alias and target adoption
of the consumed handle before any source leaf is freed. Trusted collection
implementations receive a non-forgeable, non-Copy authority token. Codecs and
collection authors remain trusted; this is not a sandbox for arbitrary global
or unsafe access.

Each source leaf is mapped into ordinary target `put` operations before its
whole payload slab and index block are released. Existing `free` and bounded
`trim_group` permit later target allocation to reuse those addresses with fresh
incarnations. The source tree is detached first; remaining branches are reclaimed
from the Store allocation list after cutover, without following dangling child
links. There is one owned task/frontier, no per-entry child resource birth, no
whole-source vector, no journal, and no storage layout change. See [design.md](design.md)
for the authority boundaries and IC/Rust research.

## Source and native verification

The source-only commit changes six files: the Store consuming module and actor
macro, the Map consuming module and focused tests, and their two module exports.
The default operation paths receive no new fields, checks or work. The prototype
itself pays one boxed task, bounded reference checks on the root records, ordinary
target insertion, and per-leaf frees/trim. The zero-sized default observer has an
empty monomorphized call. No instruction-speed claim follows from the native
tests.

The full SDK inventory in [source-flat-final.sha256](evidence/source-flat-final.sha256)
is unchanged after verification; inventory-file SHA256:
`1a5bcbac0016e7e64b83063dcc0d90e383d23c45157ed2de82f47edd86918340`.

| Verification | Result and scope |
| --- | --- |
| [Focused native tests](evidence/native-flat-final.txt) | 6 passed: both placements, empty/leaf/split sizes, complete scalar data, adoption/placement/reopen and later mutations, one declaration and mapper call per entry, hidden and surviving aliases, destination address reuse with fresh incarnations, and first/middle/final traps with complete two-arena restoration. |
| [Actual-build compiler contracts](evidence/contracts-flat-final/summary.json) | 7 passed: owned snapshot positive control; private token, borrowed-reader capture, write-capability, and reference-bearing key/value/target negative controls. Uses `cargo build`, so inline const assertions are monomorphized. |
| Formatting and staged whitespace | `cargo fmt ... -- --check` and `git diff --cached --check` passed for the source commit. |

Native traps use the existing test-host full-image rollback simulation, including
both arenas and fresh Store/cache restoration. They do not prove IC rollback.
The native data tests use scalar values; the independent IC fixture owns large
payload data/byte oracles, real installation traps, uninstrumented instructions,
and separate allocator peak observations.

The independent allocator/ownership review is pinned in commit
`df409376cb0f56de616fa7a9ec67c44a95f9fe53`,
`allocator/consuming-driver-review.md`. It found no unresolved physical ownership,
cache invalidation or accounting issue for this frozen flat path.
The independent Map review is pinned in research commit `faafb2e`,
`map/peer-consuming-map-review.md`; it likewise found no blocker within the
explicit flat/ref-free/direct/sole-inbound contract. Neither review qualifies
opaque ancestors, the combined sorted writer, or actual IC behavior.

Reproduce without overwriting the recorded receipts, from this worktree:

```sh
source ver1/tools/env.sh
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/tmp/2026-10-17-bulk-migration/targets/driver
export CARGO_BUILD_JOBS=6 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
EVIDENCE_DIR="$PWD/research/experiments/2026-10-17-bulk-migration/driver/evidence/independent-rerun"
mkdir -p "$EVIDENCE_DIR"
set -o pipefail
python3 ver1/tools/source-manifest.py "$EVIDENCE_DIR/source-before.sha256"
cargo test --offline --locked --manifest-path ver1/Cargo.toml --target "$ICRUSTMEM_HOST_TARGET" -p cdk-rsx-collections --all-features --lib map::consuming -- --nocapture 2>&1 | tee "$EVIDENCE_DIR/native.txt"
python3 research/experiments/2026-10-17-bulk-migration/driver/compile-contracts.py "$EVIDENCE_DIR/contracts" 2>&1 | tee "$EVIDENCE_DIR/contracts.txt"
cargo fmt --manifest-path ver1/Cargo.toml -p cdk-rsx-store -p cdk-rsx-collections -- --check
python3 ver1/tools/source-manifest.py "$EVIDENCE_DIR/source-after.sha256"
cmp "$EVIDENCE_DIR/source-before.sha256" "$EVIDENCE_DIR/source-after.sha256"
```

Use a fresh `EVIDENCE_DIR`; the compiler probe deliberately rejects an existing
contracts output directory. Compiler: pinned nightly-2026-10-15,
`rustc 1.101.0-nightly (7df81381d 2026-10-14)`, native target
`x86_64-unknown-linux-gnu`.

Earlier receipts remain visible: `native-initial.txt` caught a test harness
comparison lacking `PartialEq`; `native-flat.txt` is the first successful native
run. `contracts-flat/` stopped on mapper inference before reaching the intended
reference-key assertion. The final constructor explicitly bounds its mapper,
and `contracts-flat-final/` verifies all intended compiler failures. Diagnostic
receipts preserve text with trailing blank lines normalized by the probe.
Native output receipts also omit terminal blank lines; no diagnostic or result
lines are removed.

## Limits and acceptance status

No claim is made for opaque child modules, nested reference-bearing collection
graphs, arbitrary surviving ancestor aliases, multiple consumed tasks, or a
committed resumable/abortable destructive conversion. Supporting an opaque child
requires proving exclusivity and target replacement for every ancestor, not only
the Map. None of the ordinary module upgrade examples can select this primitive
without first extending and qualifying that proof.
The separate [one-child design](exclusive-child-design.md) describes that smallest
application-shaped extension; it is not implemented in the frozen candidate.

The complete-budget atomic helper is safe for this flat constant-resource-birth
probe; it is not substituted for the ordinary actor engine. Its created and
superseded vectors can grow with a general graph. A future once-declared graph
driver would need bounded capture/pinning into the existing job ledger, with
separate dynamic-child evidence.

IC time slicing may resume the same Rust continuation; replica abort/restart may
rerun the deterministic installation from clean state. Frees do not shrink grown
backing memory or remove finite instruction/page limits. Allocated bytes, group
reservation peaks, transient frontier size and replica memory are distinct
measurements. Actual IC results are reported by the independent IC lane rather
than inferred here.
