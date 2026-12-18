# What happens when snapshot data is missing?

Run with the [local PocketIC tools](../README.md), `wat2wasm` and the
[pinned TLC JAR](../../../verification/docs/workstreams/async-delivery.md#run-the-checks).

```sh
python3 -B tools/test.py run --task downstream:ic-services --output tmp/uploaded-image
```

[The test](run.mjs) installs a [canister](desk.wat) with one marker in
the heap and one in stable memory, both set to 1. Its timer is set to
3 × 10¹⁸ ns. For each run, the controller stops the canister, creates a
snapshot by uploading metadata, checks read access, uploads the complete
module and sets the heap marker. The newly allocated stable page reads
as zeros. The test reads the staged data and loads the snapshot.

| Schedule in [ImageDesk](../../../verification/targets/ic/examples/ImageDesk.tla) | Heap | Stable | Timer in 10¹⁸ ns |
| --- | --- | --- | --- |
| Skip the stable marker | 1 | 0 | 4 |
| Upload both markers | 1 | 1 | 4 |
| Upload both, omit the timer metadata | 1 | 1 | 3 |

The installed server accepted the incomplete image and refused a write
to the snapshot after loading it. The controller must check its own
manifest before loading. A valid module hash leaves both memory regions
unchecked. Compare [ordinary snapshot recovery](../ic-snapshot/README.md)
and the [spec and source review](../../../research/verification/experiments/2026-12-17-ic-coverage/image.md).
This fixture keeps the same target, binary, controller and page counts.
It exercises no cross-subnet transport or SDK migration.
