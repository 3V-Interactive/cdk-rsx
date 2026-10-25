# Minima optimization evidence

All accepted qualification is complete. Three immutable ordinary tar.xz cohorts
are stored in standard `split` pieces of at most 48 MiB; no oversized unsplit
archive, temporary input tree or custom unpacker/verifier is retained.

| Cohort | Contents | Compressed bytes | Pieces | Sidecar |
| --- | --- | ---: | ---: | --- |
| Accepted Minima-only | Main paper/core/sketch + matched trial; exact source/artifacts, raw traces, native/host logs, final audits and RRT reuse proofs | 195,257,936 | 4 | [accepted](accepted-minima-only.json) |
| Frozen 14 history | Every original matrix trace/receipt/artifact, source deltas, audits, patches and setup failures | 222,690,832 | 5 | [matrix14](matrix-14.json) |
| Rejected shared final | Exact final rejected Heavy pair and partial mixed-debug paper failure, source/artifacts/raw shards/audits | 75,931,952 | 2 | [rejected](rejected-shared-final.json) |

Each sidecar records part/concatenated hashes, source coverage and exclusions.
The `*.contents.json` files map logical members to their original sources;
`*.members.SHA256SUMS` inventory exact bytes. Standard tar hardlinks remove
identical byte copies. Original trace gzip bytes are retained unchanged.

From this directory, accepted extraction uses only standard tools:

```sh
sha256sum -c accepted-minima-only.SHA256SUMS
cat accepted-minima-only-2026-10-22.tar.xz.part-* | sha256sum
# Expected: bc095a360936b8792f01128f4496ce892b897513534945386cc51c305ef77c7a
mkdir restored-accepted
cat accepted-minima-only-2026-10-22.tar.xz.part-* | tar -xJf - -C restored-accepted
cd restored-accepted/accepted-minima-only
sha256sum -c SHA256SUMS
```

All extraction/member checks and ordered concatenation hashes passed. Use the
same sequence with `matrix-14` / `matrix-14-2026-10-22` (extracted root
`matrix-14`) or `rejected-shared-final` / `rejected-shared-final-2026-10-22`
(extracted root `rejected-shared-final`). No original gzip container is rewritten.

The accepted tree has exact gate results under `runs/paper`, `runs/core` and
`runs/sketches`, plus the separate `runs/matched-trial`. Gate source/artifact/raw/
semantic/lifecycle/cleanup audits pass: 452 raw traces / 11,023 committed executions,
10,880 primary + 78 profile + 32 IO replies and 18 lifecycle stages. The matched trial
adds its own 69 traces / 1092 executions. RRT observations are exact qualified-control
reuse by installed and raw Wasm equality; no new Heavy run is implied.

Canonical manifests/interfaces/build/toolchain/metadata receipts, prepared and
matching raw/DWARF Wasms/origin maps, exact host inputs and final reviewer/operator
indices are included. The sole post-gate package README correction is stored
separately from the original frozen source; no Rust/Cargo/tool change occurred.
Old original artifact SHA lists may name excluded outputs; each cohort's own
inventory defines what it stores.

The [existing historical paper packet](../../2026-10-21-minima-paper-collections/evidence/README.md)
remains the exact unchanged baseline dependency by archive/index/module hashes.
Unchanged source bytes present as its `objects/<SHA256>` are referenced by hash;
later identical bytes can reference frozen 14 members. Every other canonical/
debug source byte is an ordinary included `sources/` file, with original paths,
sizes and SHA256 in `source-records/` / `debug-source-records/`. Original per-build
source/debug gzip wrappers are not duplicated or claimed reconstructed byte for
byte. The actual source bytes and remappings are preserved.

The exact matrix driver is `matrix-14/host/playground/minima-opt-20261021/trial.mjs`
with its relative local import closure under `matrix-14/host/`. Prepared source
snapshots are evidence, not implementation guidance. Native/compiler/PocketIC/
verifier executable copies, targets, caches, whole clones, live server state and
the protected draft are excluded before hashing. Earlier lazy/inline Heavy audit
summaries are in frozen 14; their separate working raw cohorts are not duplicated
in the final rejected-pair archive.
