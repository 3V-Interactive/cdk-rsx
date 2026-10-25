# Existing ordered constructor gate

Root accepts Map source `63959132aabb057df02aa9112d40dedf82a73b1b` with the
explicit small-case setup and later-operation costs below. This is not a
zero-regression result. No small-case runtime fast path was added.

The [raw receipt](authoring-results.json), [comparison](comparison-authoring.json)
and [CSV](comparison-authoring.csv) cover Map scalar/payload copied, Set copied,
union, intersection and difference at populations 0, 1 and 4,096 in both
placements. Every constructor and replacement has three snapshot-restored
samples. There are 36 matched cases, 36 replacement cases and 216 successor
operation rows. All repeated instruction counts are exact, and all 11,232
Store/memory comparisons match. Full keys, scalar values, heterogeneous payload
bytes, source identities and later mutations pass independent client models.

| Scope | Lower | Equal | Higher |
| --- | ---: | ---: | ---: |
| Complete constructor | 14 | 0 | 22 |
| Complete old-result cleanup and replacement | 14 | 0 | 22 |
| Later operations | 42 | 114 | 60 |

At 4,096 inputs all twelve constructions improve 43.69–68.03%, and all twelve
replacements improve 40.90–68.03%. At empty/singleton sizes the setup costs are
visible. Maximum absolute construction increase is +6,204 instructions (stable
singleton Set copied, +1.3318%); maximum relative increase is +5,989 retained
(+1.962526%). Maximum replacement increase is +6,314 (stable singleton payload
copied, +1.1079%); maximum relative replacement increase is +1.5056%. Empty Set
merge setup adds at most 2,400 instructions (+0.8475%). These raw costs are not
amortized against large cases.

Later operation increases are at most +109 instructions in a single call; the
maximum relative increase is +0.041456%. Sixteen separately scoped payload
inserts together add 1,728 instructions (+0.007816%). No 80k metering-sized step
appears in this fixture. The unchanged thirteen counters do not prove identical
heap/page accesses, so the small residuals are recorded without a precise
compiler attribution.

## Fixture and measured intervals

The Map lane's [original freeze](evidence/authoring-original-freeze.json) pins
research source `9ef6be0` and SDK runtime `6395913`. This lane's distinct
[typed fixture](authoring-timed-canister) adds one scan endpoint to the eight
original endpoints and uses a distinct package identity. Its
[derivation inventory](evidence/authoring-timed-fixture.json) records every byte.
Only the nine-endpoint artifacts are used in this gate. The earlier eight-
endpoint preparation artifacts have no runtime qualification claim.

[Baseline build](authoring-timed-baseline-build.json) uses unchanged baseline SDK
inventory `19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`.
[Candidate build](authoring-timed-candidate-build.json) uses
`84fd32bf1632eb8c858bff7321346fc0dfa0357da4720755139ee6957b5a5f2f`.
Both manifests pin actual checkout, SDK/fixture bytes, native Candid descriptors,
fresh Wasm compilation and exact endpoint/export verification. Their fixture
bytes differ only in the recorded absolute dependency paths. Research checkout
HEADs include later evidence commits; runtime attribution stays at the frozen
source above. [Archive audit](evidence/authoring-archive-audit.json) verifies all
recorded artifact and input bytes.

Source keys are 4*i and 6*i, seeded through descending windows before timing.
Payload lengths are 8/17/513/2,048/3,001 bytes; client verification independently
reconstructs every byte. One populated source per placement/population is
snapshotted. Baseline/self and candidate upgrades use that same persisted source
contract and reset execution heap. Each constructor and later mutation restores
its own stated base; the three repeats are not independent source populations.

Construction timing encloses clearing an optional prior result, complete
reclamation, the public constructor plus typed attachment, and subsequent
complete reclamation. Replacement timing starts with a constructed result and
therefore includes its complete cleanup. Result handles are independent and
receive fresh identities on replacement. Unchanged sources are fully rechecked.

Later controls are hit/miss, full sorted-key iteration, interior/maximum insert,
overwrite and remove. Payload controls also include sixteen separately scoped
interior fills and the prepared 31→32/32→33 transitions. Their preparation is
outside the measured call. Mutating payload edits use 4,096 bytes, and the
independent generic migration gate supplies the separate uniform 2,048-byte
payload capacity-boundary control. No standalone clear/refill cost is measured
here; native and root's ordinary full suite cover those methods.

The body counters include complete owner access and the named operation, while
ingress/reply Candid encoding is excluded. Scan includes key traversal and Vec
collection; its final sum/reply construction is excluded. The existing typed
PocketIC16 helpers encode arguments and decode explicit Candid return types;
they are not an automatic proof of the entire ABI. The initial runner compile
found a temporary-reference lifetime error, fixed before any runtime case.
The PocketIC execution-rate flag disables instruction/install-code and heap-
delta rate throttling, as detailed in [IC constraints](ic-constraints.md).
Per-execution instruction/page/memory budgets remain unchanged. The owned server is killed and reaped.

Reproduce using the existing [build script](build.py), [runner](runner/src/bin/authoring.rs)
and [comparison script](compare-authoring.py), with the named frozen SDK roots:

```sh
python3 "$LANE/build.py" authoring-timed-baseline --sdk "$BASELINE/ver1" --fixture authoring-timed-canister --versions v1
python3 "$LANE/build.py" authoring-timed-candidate --sdk "$MAP_639/ver1" --fixture authoring-timed-canister --versions v1
cargo build --offline --locked --manifest-path "$LANE/runner/Cargo.toml" --bin authoring --target x86_64-unknown-linux-gnu
ICMIG_RUNNER_BIN="$CARGO_TARGET_DIR/x86_64-unknown-linux-gnu/debug/authoring" bash "$LANE/run.sh"
python3 "$LANE/compare-authoring.py"
```

Use the pinned toolchain/build environment and POCKET_IC_BIN described in the
[primary gate](primary-gates.md). No production SDK edits occur in this lane.
