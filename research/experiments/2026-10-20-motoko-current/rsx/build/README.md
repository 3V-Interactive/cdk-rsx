# Canonical RSX admission-time build

Frozen source `f95f065138bb4cbecb6191f958a0b16e83a7d470`; root integrated the
same three-file correction as `5d51dada`. This archive records the fresh canonical
build, not a workload measurement or old-layout KEEP qualification.

Build passed in 179.10 seconds with 694 unchanged source inputs, the pinned
compiler, 16 build jobs and checksum/content Cargo freshness. Native interface
and Wasm stages ran in separate warm targets. The fresh public Wire interface
matches the qualified timer control. `timer-surface.json` relies on unchanged
controller source plus canonical wasmparser prepare/check-wire/inspect reports;
there is no handwritten secondary Wasm parser.

`source-before.json.gz` contains all exact guarded source bytes.
`source-delta.json` identifies only the three admission files as changes from
the original timer control. The four additional pins cover the packager and
host verifier. `verifier-reuse.json` independently re-establishes 440 source
pins against that original control, including exact parsed workspace/lock and
registry versions/checksums, rather than reusing heartbeat metadata.

`artifact-pins.json` names the reusable artifacts and hashes outside this
archive. No Wasm or native executable is duplicated here. Canonical completion
markers, public interface, stage events/fingerprints, logs and prepare/check-wire
results are retained. Source and log gzip files decompress to the original
hashes recorded in `index.json`. All copied evidence is byte-exact or losslessly
compressed. Both build targets were fully reaped and released before archiving.

The parent owns the separate matched Heavy16 run and host trace/tail evidence.
