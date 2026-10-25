# Native Cell field-change diagnostics

This is a diagnostic patch, not a new field-projection API. Apply
`instrumentation.patch` to production source `38a2a499` or the unchanged production
files at research parent `b236a3cb`.

The temporary cfg adds a recursive field comparison to derived native record
slots and initialized Some slots. Leaf values are written into fresh byte buffers
through Retained, which initializes padding without reading inactive payloads.
Changed leaves report their complete typed extent, canonical bytes that differ,
reference-free classification and exact old/new owning-identity multisets.
`Cell::set` records already-read previous and lowered next Node/Execution slots;
it does not alter their ordinary reference accounting or publication.

```sh
git apply rrt/research/experiments/native-cell-field-probe/instrumentation.patch
source ver1/tools/env.sh
export CARGO_TARGET_DIR="$PWD/rrt/tmp/target-native-field-probe"
export RUSTFLAGS='--cfg native_edit_probe --check-cfg=cfg(native_edit_probe)'
cargo build --locked --manifest-path rrt/research/experiments/owning-degree-probe/Cargo.toml --bins -j4
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/debug/workflows" 16 8 1 > workflows.csv 2> workflows.tsv
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/debug/parallel" > parallel.csv 2> parallel.tsv
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/debug/reactor" > reactor.txt 2> reactor.tsv
python3 rrt/research/experiments/native-cell-field-probe/analyze.py workflows.tsv parallel.tsv reactor.tsv --output summary.json
git apply -R rrt/research/experiments/native-cell-field-probe/instrumentation.patch
```

The three existing fixtures retain their exact outcome, immutable-input and full
reclamation assertions. The instrumentation exports checkpoint no-ops under the
old probe module name solely to reuse those harness sources unchanged. Elapsed
fields in their output include diagnostics and are not performance evidence.

`analyze.py` distinguishes top-level field extents from nested initialized
Some-task field extents. Those are byte-work estimates, not a projection design
or runtime saving. Full Slot reads, lowering, reference changes, admission,
cache refresh and publication remain present in the measured source.
