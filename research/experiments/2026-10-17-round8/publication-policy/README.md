# Hint screen publication repair proposal

Run `132653` completed all 78 workers and their runtime/source/cleanup guards.
Publication failed because the archived coverage inventory does not classify two
new declarations: `HashMap::expected_len` and `HashMap::set_expected_len` in
`binding/hash.rs`. No other declarations were added or removed. This is a
publication-policy failure, not a failed measured operation.

The isolated `candidate.patch` changes only the checker and inventory. It adds an
explicit configuration-policy category restricted to these two HashMap methods,
records native evidence and marks their dedicated timings as pending. They are
not claimed by the ordinary 2,940-case matrix. The complete timed case catalog,
requests, full-suite configuration and existing requirements remain unchanged.
Other method exclusions and assigning these policy methods to an ordinary timed
case are rejected. Nothing has been applied to canonical files.

The native-only evidence is sufficient to classify the source, not to claim
performance coverage. Before final freeze, a selected hint needs the authorized
getter, changed-setter and no-op-setter measurements in its compact companion.

## Recovering the completed run

Changing the live inventory alone is insufficient: the merger, report generator
and strict archive reader separately bind validation-tool hashes to the old
measured source manifest. Do not rewrite that manifest or any shard provenance.

1. Preserve the failed completion/log, all original worker bytes, execution,
   source archive, compiler audit, artifact hashes and runner identity.
2. Use a separately pinned publication-only successor to the existing merger and
   report path. It must identify both the old measured checker/inventory and the
   exact reviewed successors from `manifest.json`. All other measured inputs,
   catalog entries, expected cases, requests and samples remain exact.
3. Reassemble the same complete worker union with no recomputation or discarded
   samples. Qualify the old ordinary catalog plus the explicit two-method policy
   classification. Record that these APIs are outside this timed matrix and that
   their companion timings remain pending.
4. Record the successor publisher/checker/inventory hashes as publication inputs,
   separate from measured-source hashes. The aggregate must retain the original
   runtime provenance. Its publication receipt must name the repaired gate; it
   must not claim the original coverage gate passed unchanged.
5. The round8 archive/comparison adapter needs the same exact publication-lineage
   exception, restricted to this frozen run and declaration addition. Keep all
   source/archive/worker/compiler/cleanup and logical oracle checks. Compare the
   unchanged ordinary catalog to `114639`; do not compare the additional policy
   methods to nonexistent baseline measurements. Historical readers stay intact.

Only after this isolated publication path is reviewed should it run. No canister
rerun is necessary. A later final-source suite may use a separately reviewed
canonical inventory/checker successor; this proposal does not silently relax the
already frozen round8 harness pin or change current companion build inputs.
