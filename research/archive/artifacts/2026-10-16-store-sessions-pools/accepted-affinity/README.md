# Accepted bounded-affinity implementation

This directory qualifies the final implementation of shared scan windows, private
sequence pools and compiled mixed-record field access, including the bounded
sequence allocation refinement. It supersedes the parent directory's earlier
candidate measurements for final reporting. Earlier raw evidence remains intact.

Sequence index nodes use the data chunk's pool class only when the compiled chunk
size is 256–512 bytes. Other types keep compact 256-byte index allocations. This
is a compiled representation policy; application APIs and scoped module access
are unchanged. The universal-affinity experiment remains research evidence, not
an alternative supported implementation.

| Cohort | Evidence | Observations | Execution |
|---|---|---:|---|
| Eight collection families | `collections.json` | 846 | Fresh accepted Wasms, three trials |
| Matched mo:fast Map/Queue | `matched-mofast/results.json` | 432 | Fresh accepted RSX Wasms and pinned comparators |
| Map on 100k populated records | `../map-search/results.json` | 552 | Exact rebuilt artifact identity; original raw retained |
| Mixed-record field access | `../mixed-record/final.json` | 36 + 6 lifecycle checks | Exact rebuilt artifact identity; original raw retained |
| Cold sequence rank probes | `cold-sequence-reads/results.json` | 192 | Fresh baseline, pre-affinity and accepted cohort |
| Expanded mutation gates | `mutation-gates/results.json` | 180 | Fresh baseline, pre-affinity and accepted cohort |

`comparison.json` has 622 matching three-trial groups for the first four rows.
`reuse-proof.json` binds the freshly rebuilt Map/mixed Wasms to the exact hashes
in the original executed cohorts. Their original raw manifests are not rewritten;
artifact identity reuse is not presented as a fresh execution. Both baseline and
accepted collection inputs were built from frozen source and executed on the
same pinned PocketIC 16 server. Timing covers source-level body/inner intervals,
not whole-message charging, latency or Candid decoding/replies.

The expanded gates discover 512 insert prefixes using existing 128-item endpoint
calls, then measure the union of actual logical positions against every variant.
Accepted sequence backing grows by 4,096 bytes at length 400→401, while the earlier
candidate grows at 432→433. Both positions are measured everywhere. No selected
operation grows committed IC memory capacity. Net live allocated bytes are not
allocation traffic, and these observations alone do not prove tree splits.

The refinement removes the large Ring overwrite regression and improves several
cold-read averages. Individual cold positions and drained reuse still regress
against the original baseline. Cold-rank results are one trial at each prescribed
position, not repeated-trial distributions. Mixed-record headline gains concern
100/2,048-operation batches beside an 8 KiB payload, not an isolated scalar call.
New pool reservation counters overlap physical allocated bytes; never add them.

## Source and execution replay

`final-source.tar.gz` contains all 359 primary source/configuration files, including
the three README inputs used by Rust `include_str!`. `source-inputs.py verify`
checks these inputs after builds and execution. No target/toolchain tree is
archived or copied. `build.sh` rebuilds all 18 standard benchmark Wasms using the
repository's pinned compiler and shared benchmark target. The qualified artifacts,
Candid metadata, toolchain and benchmark-source manifest are in `inputs/` and
hashed in `input-manifest.json`.

The exact compiler-emitted dependency files are in `compiler-dep-info/`.
`audit-compiler-inputs.py verify` checks their pinned hashes and parser, then proves
that all 116 local dependencies are covered by the primary manifest. The broader
benchmark manifest also records nine read-only comparator inputs outside this
repository. External Rust dependencies are fixed by the Cargo lockfiles.

`collections-verification.json` and `matched-mofast/verification.json` record the
post-execution source, runner and artifact checks. Mixed inputs have their own
manifest. Cold and mutation runners record their exact configs, executables,
PocketIC identity and before/after source/artifact guards. The separate application
and low-level IC qualification is documented in `qualification.md` and
`execution-provenance.json`. Independent audits are recorded in `../review.md`.
