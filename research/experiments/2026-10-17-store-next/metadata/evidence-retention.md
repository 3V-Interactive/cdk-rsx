# Evidence retention and worktree cleanup

The selected cache fix and all three rejected geometry experiments have complete
versioned reports, source inputs, patches, build receipts, result JSON and
comparisons. The [audit](evidence/evidence-audit.json) checks report links,
qualification hashes, six SDK source inventories, nine extended-fixture inputs,
six artifact manifests, seven compressed results and eight local image copies.
There are no SDK experiment changes left in this worktree. This lane has stopped
shared-target builds; parent integration owns further qualification.

The cache qualification's three original probe-source hashes resolve in commit
`f486cabbe4b2761f51566683074a9fe477ed6049`. The later tier probe intentionally
extends those files. Every other qualification-file hash matches the final
versioned file. Candidate SDK inventories were reconstructed from the versioned
baseline or selected source plus each versioned experiment patch, then checked
file by file. The six inventories each contain 232 SDK inputs.

The remaining untracked evidence is deliberately omitted:

- Seven `ic-*/results.json` files are exact uncompressed duplicates of the
  versioned `results.json.gz` files. Gzip decompression was compared byte for byte.
- `ic-baseline-combined.json` joins the versioned baseline metadata and Map
  receipts. Its `maps`, `metadata` and `constructors` measurements exactly match
  those originals; its other fields only describe that join.
- Four `comparison-*.txt` files duplicate their versioned `summary.json` values.
- `artifacts-baseline/`, `artifacts-cache/`, `build-baseline.txt` and
  `build-cache.txt` belong to the superseded raw-owner harness. Successful IC
  measurements use the versioned `artifacts-baseline-actor/` and
  `artifacts-cache-actor/` receipts instead. The two failed harness runs remain
  documented in the cache report and retained driver logs; no successful
  qualification depends on these obsolete builds.
- `build-driver-actor.txt` and `build-driver-large.txt` are earlier client-build
  logs. The final client build logs and source are versioned.
- `native-cache-actor.txt` is an incomplete compilation log from a canceled
  duplicate run. It contains no completed test result. The passing native probes
  and Store unit-suite logs are versioned.

Ignored Wasm files, native client binaries, descriptor images, build locks and
PocketIC temporary server files remain local generated outputs. Artifact hashes
and build receipts are versioned; all six qualified local Wasms matched their
manifests during this audit. The four baseline/candidate image pairs matched the
versioned image hashes and each other. Sources and the pinned toolchain permit
rebuilding these generated outputs. SDK cache symlinks are shared infrastructure,
not lane evidence, and were not added or removed.

After integrating this lane's commits, the worktree can be removed without losing
any source, successful measurement receipt, comparison or report. No deletion or
shared-cache cleanup was performed by this lane.
