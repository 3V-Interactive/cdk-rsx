# Cold workflow definition migration probe

Two images use the existing generated root catalog admission and owner-local
`Upgrade::convert`. The first has `Workflow<u64,u32>` and graph version one; the
`revision2` image declares its exact root predecessor, converts that child with
Takt's typed `memory::evolve`, then binds `Workflow<u128,u32>` and graph two.

The old image opts into only its own frozen local-work contract through the
existing `check_local_upgrade` / `suspend_local_work` boundary. The new image
checks its converted target definition before starting Reactor's controller.
Both images keep the SDK callback/executor gate, the original Reactor shutdown
checks and the root's declared catalog policy. There is no custom admission
export, SDK edit, pending-task exception or direct owner-memory access.

The graph contains only an absolute timed wait followed by success. Conversion
adds seven to its stored data, while the entered wait retains its original
absolute deadline. The target success doubles that data, making target execution
observable. Terminal results convert separately and retain their original finish
and expiry times.

Each frozen root owns only its version's definition interpretation through a
memory `dependencies` contract. Graph one pins its complete source, input mapping
and frozen configuration. The runtime actually reads that configuration, including
namespace, payload bounds, reader version and scheduler limits. Root V2 pins graph
two; its declared predecessor remains the exact Root V1 and graph-one contracts.
Shared root policies contain only the SDK's automatic runtime/Collections/Wire
policies. V1 does not compile graph two, root V2 or the converter, and its catalog
hashes none of their sources. The target does not need to be known by the old image.

The `contracts` query exposes current and frozen-source module, definition and
complete catalog digests. The runner compares the actual old image's catalog with
the new image's compiled predecessor and checks that the target digests differ.

Build with the canonical SDK builder from this source root, using one leased
Cargo target and fresh output directories. The root execution owner must update
the workspace lock for this newly added member before using `--locked`.

```sh
source tools/env.sh
python3 cdk-rsx/ver1/tools/build-app.py \
  --manifest-path tests/canisters/rrt-cold-migration-probe/Cargo.toml \
  --out-dir tests/tmp/cold-migration-v1 --name probe --offline --locked
python3 cdk-rsx/ver1/tools/build-app.py \
  --manifest-path tests/canisters/rrt-cold-migration-probe/Cargo.toml --features revision2 \
  --out-dir tests/tmp/cold-migration-v2 --name probe --offline --locked
node tests/pocketic/cold-migration-lifecycle.mjs \
  --runtime-root="$PWD" --pocket-ic="$POCKET_IC_BIN" \
  --v1="$PWD/tests/tmp/cold-migration-v1/probe" \
  --v2="$PWD/tests/tmp/cold-migration-v2/probe" \
  --output="$PWD/tests/tmp/cold-migration-lifecycle"
```

The runner checks a twenty-day wait upgraded after five days, changed carrier and
graph identity, exact frozen predecessor digests, preserved node/visit identity,
terminal conversion/expiry, a second
same-target KEEP, undeclared downgrade rejection/rollback, original timer resume
and fresh target admission. It records exact verified artifacts and its owned IC
instance. Passing this fixture would qualify this cold local boundary only;
attempted tasks, unresolved addresses and Hylix conversion remain outside it.
