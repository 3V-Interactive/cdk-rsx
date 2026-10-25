# Principal evidence retention

The selected source-only commit is `7233fe312c77a45fe4779bc0da91881fc4494001`.
This research directory is committed separately so the SDK can be frozen without
including the probes. No parent historical artifact or measurement was modified.

Every selected/rejected completed run retains its raw JSON, all three repetitions,
CSV comparison, source manifest, build/Candid/memory/inspection sidecars, toolchain,
launch/cleanup receipt and logs. All logs are stored losslessly as `.log.gz`;
`evidence/log-archives.json` pins the exact uncompressed bytes and their archives.
The selected comparisons are `object-only` and
`sequence-object-only`; `candidate`, `geometry32` and `geometry-tier32` are rejected
historical variants. Their successful narrow screens do not override the broader
rejections. Peer report/summary hashes are in `evidence/rejected-peer-screens.json`.

Original rejected runtime patch bytes are retained losslessly in the adjacent
`.patch.json` receipts, including SHA256 and byte count; the local `.patch` copies
are ignored. Both failed IC launches, the failed first runner build, compile-time
negative controls and the corrected native runs remain distinguishable.

Compiled Wasm and runner binaries stay local and are ignored. Exact sizes and
hashes are pinned by `evidence/selected-source-and-artifacts.json`, canonical
builder SHA256 sidecars and runner/launch receipts. Successful IC instances are
deleted; owned PocketIC servers are reaped and short temporary state directories
removed. Canonical builder staging directories are cleaned by the existing tool.

`SHA256SUMS` inventories the committed research files except itself. SDK source
hashes are pinned separately in `selected-source-and-artifacts.json`. The full
source manifests exclude Markdown/evidence, allowing report corrections without
rebuilding unchanged source. Final source guards were verified after both
selected builds; native/shared-target builds stopped before parent integration.
