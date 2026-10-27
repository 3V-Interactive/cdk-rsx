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
and expiry times. The root policies include both frozen definitions and complete
host/conversion source bytes, identically in both images.

Build with the canonical SDK builder from this source root, using one leased
Cargo target and fresh output directories. The root execution owner must update
the workspace lock for this newly added member before using `--locked`.

```sh
source tools/env.sh
python3 cdk-rsx/ver1/tools/build-app.py \
  --manifest-path rrt/tests/cold-migration-probe/Cargo.toml \
  --out-dir rrt/tmp/cold-migration-v1 --name probe --offline --locked
python3 cdk-rsx/ver1/tools/build-app.py \
  --manifest-path rrt/tests/cold-migration-probe/Cargo.toml --features revision2 \
  --out-dir rrt/tmp/cold-migration-v2 --name probe --offline --locked
node rrt/tools/cold-migration-lifecycle.mjs \
  --runtime-root="$PWD" --pocket-ic="$POCKET_IC_BIN" \
  --v1="$PWD/rrt/tmp/cold-migration-v1/probe" \
  --v2="$PWD/rrt/tmp/cold-migration-v2/probe" \
  --output="$PWD/rrt/tmp/cold-migration-lifecycle"
```

The runner checks a twenty-day wait upgraded after five days, changed carrier and
graph identity, preserved node/visit identity, terminal conversion/expiry, a second
same-target KEEP, undeclared downgrade rejection/rollback, original timer resume
and fresh target admission. It records exact verified artifacts and its owned IC
instance. Passing this fixture would qualify this cold local boundary only;
attempted tasks, unresolved addresses and Hylix conversion remain outside it.
