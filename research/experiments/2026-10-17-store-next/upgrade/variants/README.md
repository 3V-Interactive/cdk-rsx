# Rejected and controlled builder sources

These are research snapshots, never alternate production paths. Every policy
uses the same collection-owned source scan, Store continuation changes and
ordinary Map representation. Only leaf partition planning differs; actor128
then changes the actor item-group constant without changing this builder file.

- `dense8/sorted_build.rs`: exact initial dense-policy source pinned by
  `../evidence/source-dense8.sha256`. Rejected by post-upgrade insertion costs.
- `headroom8/sorted_build.rs`: exact 75% policy source for its IC artifacts,
  pinned by `../evidence/source-headroom8.sha256`. Rejected by raw post-upgrade
  operation costs.
- `headroom8-qualified/sorted_build.rs`: that policy plus later boundary-only
  native tests, pinned by `../evidence/source-headroom8-qualified.sha256`.
- `topology8/sorted_build.rs`: selected ordinary-sorted-put partition algorithm
  and four native builder tests, pinned by `../evidence/source-topology8.sha256`.
  The compact topology128 predecessor uses the same builder; only the actor
  grouping constant differs in `../evidence/source-topology128.sha256`. Its
  payload-growth gate failed despite its scalar success.
- `reserved128/sorted_build.rs`: proportional gathered-byte payload growth
  headroom, pinned by `../evidence/source-reserved128.sha256`. Native and
  read-only peer checks pass, but four repeated IC ordinary-operation rows
  regress3.09–8.01%, so it is rejected and removed from production.

Current production `stream128` has no sorted target builder; it reuses ordinary
Map insertion and retains only the frozen source scan from these experiments.

`../report.md` records actual matched IC results and the selected source commit.
The SDK inventories preserve every shared source input. The complete fixture,
baseline artifacts and frozen PocketIC runner are retained by the adjacent
`ic-migration/` lane; own canonical candidate artifact/build metadata is in
`../evidence/`.


`common/upgrade.rs` preserves the exact compiled bulk adapter glue shared by all
bulk policies: `Session = (FrozenScan, SortedBuilder)` and its resume/push/finish
calls. `common/actor128.rs` pins actor grouping; the eight-item controls differ
only in the `INSTALL_ITEMS` literal. `common/collection-conversion.rs` pins the
public adapter contract before the final writer-only documentation wording.
These bytes are verified against `source-reserved128.sha256`, rather than relying
on unmerged branch names. To reconstruct a bulk experiment, restore the selected
builder as `map/sorted_build.rs`, use that common adapter, and replace the final
`mod upgrade_scan`/exports with `mod sorted_build` and its three exports. The
remaining immutable SDK baseline/common edits are pinned by each full inventory;
all destination layout and allocator helpers are unchanged by these experiments.

Prepared Wasms are generated artifacts, retained locally for exact reruns and
excluded from Git by the repository policy. Versioned hashes, interfaces, build
receipts, source variants and results identify those bytes without distributing
the binaries. Rebuild the pinned sources before rerunning artifact-level checks
on a fresh clone.
