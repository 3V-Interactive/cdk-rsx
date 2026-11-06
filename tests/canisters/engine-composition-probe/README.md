# Shared Minima and Hylix lifecycle probe

This small fixture qualifies actual composition under one exclusive stable
provider. Root code only attaches modules and constructs/rebinds services.
`payloads` owns a Nyxus record containing the Minima Root, a `FixedVec<u64>`,
a generational `SlotArena<u64>` and saved slot identities. `records` owns a
Hylix record containing `Map<u64,Row>` and `Blob`; each row owns nested and obsolete Blob fields. One physical StableMemory
capability feeds Minima; Hylix receives only `arena.hylix_memory()`.

The generated root lifecycle drops the complete transient App graph before
KEEP. Restoration reads the owner-private saved Minima Root through its owner,
reopens that sole provider, opens the saved Hylix virtual image and rebuilds
bindings. The default artifact reopens V1. The `v2` artifact declares V1 as its exact predecessor and delegates owner-local root/child conversion. Minima carriers move unchanged; Hylix rows retain keys, scalar values and nested Blob identities, retire obsolete Blob fields and add `value + 5000`. The `fail-migration` companion returns an error after conversion, app save and a completed mixed-engine dirty frame.

The runner seeds 256 values in an earlier completed update, checks every
value and exact encoded carrier/slot identity, exercises vector/block and
slot reuse, retires/repopulates the Map and changes Blob size class. It checks
full shared stable-image equality across queries, a combined update trap,
populated same-artifact KEEP, rejected owner-contract upgrade and another KEEP
followed by fresh writes. `trap-upgrade` additionally mutates both owners after
app save during admitted restoration and traps, testing late rollback.

Build all companions from the same frozen source, target, debug mode and pinned
environment using the canonical SDK builder and the fixture workspace's
committed lockfile. From the factory root, with an exclusive `CARGO_TARGET_DIR`
and a fresh artifact destination:

```sh
source tools/env.sh
python3 cdk-rsx/ver1/tools/build-app.py \
  --manifest-path tests/Cargo.toml --package engine-composition-probe-canister \
  --name composition --out-dir tests/tmp/engine-composition/normal --offline --locked
python3 cdk-rsx/ver1/tools/build-app.py \
  --manifest-path tests/Cargo.toml --package engine-composition-probe-canister \
  --features reject-contract --name composition \
  --out-dir tests/tmp/engine-composition/reject --offline --locked
python3 cdk-rsx/ver1/tools/build-app.py \
  --manifest-path tests/Cargo.toml --package engine-composition-probe-canister \
  --features trap-upgrade --name composition \
  --out-dir tests/tmp/engine-composition/trap --offline --locked
node tests/pocketic/engine-composition-lifecycle.mjs \
  --source-root="$PWD" --pocket-ic="$POCKET_IC_BIN" \
  --normal="$PWD/tests/tmp/engine-composition/normal/composition" \
  --reject-contract="$PWD/tests/tmp/engine-composition/reject/composition" \
  --trap-upgrade="$PWD/tests/tmp/engine-composition/trap/composition" \
  --output="$PWD/tests/tmp/engine-composition/results"
```

Repeat with separate fresh artifact/result directories and
`--wasm-target wasm32-unknown-unknown` to qualify memory32. The default is
wasm64; KEEP never crosses target profiles. The optional restore-trap check is
explicitly recorded as NOT_RUN when its artifact is omitted. The runner checks
canonical receipts and exact Wire schema, preserves failure records and shuts
down only its own PocketIC instance/session. Passing this gate does not qualify
500-GiB capacity, other collection families or performance.

The migration-specific [host runner](../../pocketic/engine-composition-migration.mjs)
uses canonical `v1`, `v2` and `fail-migration` artifacts, seeds all 256 rows in
prior completed updates, checks two late failures restore the complete old stable
image and executable, then checks successful conversion, downgrade rejection,
populated V2 KEEP and fresh writes. Its [verification runner](../../../verification/tools/migration_commit.py)
builds and seals that cohort. This finite wasm64 case does not establish arbitrary
converter correctness, resource exhaustion, memory32 or a total upgrade budget.
