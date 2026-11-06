# Final batch-eight composition admission

The final Opus 5.5 maximum-effort source review found no theorem-soundness or
runtime blocker in its conditional scope, but identified an integration gap:
the earlier [physical comparison](physical-review-batch8.md) qualified its own
source, not the later claim-caller edit or the final component combination.
Source review is not proof qualification. SDK source remains
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`; the runtime-fix counter remains **2**.

## Exact composition map

The [checkpoint roles](../../tools/composition_checkpoint.py) and
[comparison runner](../../tools/physical_theory_comparison.py) admit this map:

| Role | Required proof qualification and complete context |
| --- | --- |
| Core | Factory `af6f967362a299ec973c89d5b7cfaec813c1a678`, full 197 reports/779 goals/3,168 leaves; 197 checked plus 20 original theories |
| Claim override | Factory `fb091872053c822f7ac74cd674c33e61c294c76d`, all 23 claim-chain reports/144 goals/671 leaves; all 217 printed theories |
| Buddy | Factory `aeb3338af6376bbd5748c8b4a87dd557fdc57e44`, all 15 reports/97 goals/248 leaves and all 15 theories |
| Slab | Owner-declared exact qualified source and seal, all eight reports and complete printed context |
| Resize | Owner-declared exact qualified source and seal, all 12 reports plus both explicitly unproved original trait-refinement theories |
| Query | Fresh positive at the **exact combined source freeze**, all 31 selected reports and all 233 printed theories; historical `f9c97ac7` reports are not reconstructed or treated as available artifacts |

Relative to the af6 core, the only changed theory must be
`page_pool/proof/provider/resource_admission/committed_claim_borrowed_image.why`.
Its af6 SHA256 is
`2dc6a13245f54f03b3196b2f14c8ebd5e210363a55d15b4951cd9bff5df7832d`;
its qualified fb SHA256 is
`fafd26b0462e352fcbeedf13381d3785a92eba00c8028057c2f31bdca8f9bfc6`.
The current caller must also match the fb artifact's raw bytes directly. All
196 other checked and all 20 original theories must match af6. The entire fb
217-theory context must match the query context, whose only additions are its
15 query theories and explicitly unproved VecBounds Clone. Every theory
comparison uses raw bytes, without normalization or an arbitrary allow-list.

The runner reconsumes complete expected report sets and their independently
printed goal sets. Missing reports, unexpected originals or unchecked derived
helpers fail admission. A selected query difference requiring unperformed SMT
replay now raises an error and exits nonzero before the completion marker.
The fresh current query proof is required even when its 31 theories match the
historically qualified `f9c97ac7d2a50e378b1b660585dbee1ce98162da` inputs; those
historical raw proof reports were cleaned after their earlier owner review.

For buddy, slab and resize, the combined run stages the actual current module,
strict-translates and prints the complete crate, and compares its entire theory
tree with the declared reference. Every staged Rust/Cargo/configuration byte
must also match the qualified stage. Core proof/SDK source bytes are pinned to
af6, except the complete `resource_admission.rs` file pinned to fb. These source
checks matter because trusted function bodies can disappear from printed
theories. Trusted contracts, layout/native mirrors and the separately qualified
native/control cohorts remain explicit obligations; printed equality alone
does not establish Rust aliasing semantics or a new native execution result.

## Artifact seals and owner approval

The compact [seal utility](../../tools/checkpoint_seal.py) captures every file in
the run, including the source receipt, staged inputs, translations, printed
theories, reports, logs and native bridge records. Ordinary successful core and
query runs seal their output only after the existing source/tool/native,
inventory and complete report gates pass. The inventory's external import and
tool digests are also sealed, together with the already-validated native
producer result/log/input/stage digests and compiler binary digests. These
producer hashes are retained from their tickets, not learned again at seal
time. The seal helper itself is a captured proof input.
Seal creation uses an exclusive new file; consumers require an independently
approved SHA256, exact source/SDK/tool identities and an unchanged complete
artifact set. Changing or removing a report, adding an artifact, substituting a
symlink or resealing changed evidence under a new digest cannot satisfy an old
owner pin.

The owner supplies a six-role reference JSON with exactly `core`, `claim`,
`buddy`, `slab`, `resize` and `query`. Each role has exactly `path`, `factory`,
`seal` and `seal_sha256`; the runner also requires the reviewed SHA256 of that
whole map. A count or newly computed digest does not approve an unknown
reference. This is owner-controlled artifact admission, not a proof kernel or
host attestation. The native bridge/control qualification remains separate.

Historical external evidence has an owner-pinned JSON with exactly `files`
(absolute file paths to SHA256 digests) and `extras`. Buddy extras must declare
all three named bin suites and one complete SDK native witness; slab and resize
must declare one complete SDK native witness. A native declaration contains its
`record`, `output` and original `factory`. Slab retains its entire fixed
six-suite serialized import family. Optional explicit `cohorts` list complete
control-output directories; such a map binds that declared bundle, rather than
silently treating a positive reference as an ALL result. Every recorded
producer and every declared extra file must occur unchanged in `files`. Empty
or partial evidence maps fail admission. The map itself and every external
artifact are retained in the seal and rechecked at each composition consumption.
Declared cohorts also require their own serialized producer files; binding only
their local bridge JSON is insufficient. Only the explicit buddy/slab erasure
controls, which return before native import qualification, can omit those
bridges. Core/claim erasure controls still require their equality producers.
Native Rust/SDK source bytes must match the combined source. Native qualification
factories are recorded separately from the logical positive factories; final
merged-source witnesses avoid any source-reuse ambiguity.

Older accepted runs receive explicitly labelled historical reconsumption seals
after their original Git source/stage/tool bindings and complete reports are
rechecked. The original af6 positive's import additionally verifies the exact
owner-reviewed audit SHA256
`dc1be6b466a029bd402b5d848b64272552f69e3cec2142e1c1946fb97dfc78c9`,
including its 19 actions, 6,351 original artifact digests and 133 native records.
The audit file and those external file digests remain in the new seal and are
rechecked by consumers, not just during historical import.
That audit covers af6's full positive and 18 controls. The fb internal false
control and exact erasure control retain their separate fb qualification;
neither is relabelled as an af6 control. Seal creation replays no SMT.

## Authoring checks and final handoff

Implementation was frozen at `99590850ec26fe4edf139292dad6c18e3c55b1d8`, with
follow-ups through `0694fa9d`. The external-binding repair is `844af50a`, with
complete native-output/schema/source follow-ups `cbed6ea3`, `9fcc9187` and
`03639ca8`, and complete declared-cohort dependencies in `0694fa9d`. Source-only comparison
`physical-theories-20261106T034803Z-8f037b81` at `6b63892a` passes: all 15 buddy
theories match their historical source; all 233 baseline/current query paths
are accounted for, with exactly the one reviewed af6/fb change. The historical
query comparison has 226 identical theories, five changed and two added; all
31 selected query/support theories are unchanged. Actual current core proof/SDK
source pins also pass at `fa305af6`.

The following fully bound candidate seals were emitted under ignored
`composition-followup/verification/tmp/`, pending the integration owner's
independent digest approval. Earlier local-only preliminary seals are superseded
and are not approved composition inputs. The table preserves original proof
identities; it does not claim fresh SMT at the seal-creation source. Component
native records will be replaced with fresh final merged-source witnesses before
the owner approves the final map.

| Role and original output | Reconsumption seal SHA256 |
| --- | --- |
| af6 core `creusot-20261106T020426Z-48876649` | `04f00a6b4ef35331962b5343e3c3e95a858800ecc7885ac12b1793484f810972` |
| fb claim `creusot-20261106T021432Z-57888d70` | `f00b219135a74d76a7a3a6930ecf116da106e30dfc0439bff3c965dbf5ec582a` |
| aeb buddy `buddy-owner-20261106T022317Z-positive-efc8a324` | `38da595524e665dea7ff86cb4f6fc44146a9825415dcb5bc01f28845d0346c6b` |
| Slab `4663f3fc`, `slab-embedding-20261106T034333Z-positive-edaf8037` | `1e1c5ff9467560caa7c1f6c2e5641cc0b176ea8cdf9623534b01eebe91ef9f9f` |
| Resize `90725afb`, `resize-entry-20261106T034150Z-positive-667c0421` | `17ceb71d16b96d602297ae8486098ff096183f0455d244b77d1e4d3ff9dff562` |

Candidate external maps bind the original fb internal/erasure bundle separately
from the newer `4663f3fc` per-start controls; the latter keep their own source
and outputs. Buddy's candidate binds its positive producers, all three bin
suites and complete SDK native witness, and makes no ALL-cohort claim. Slab's
candidate additionally binds all nine accepted old/new logical/erasure outputs;
resize's binds all six. Those candidate bundle identities remain subject to the
owner's independent review and final-native replacement.

The final combined result is still required after the other reviewed changes
are merged: freeze the clean source, run the fresh query positive, approve its
seal and the reference map, then run the complete combined comparison. This
authoring record does not substitute its earlier source-only result for that
final merged-source admission.

Reproduce with preprovisioned tools and one private cache/target owner. For a
reference without an ordinary end-of-run seal, first reconsume it using its
exact qualified factory source:

```sh
python3 verification/tools/physical_theory_comparison.py \
  --import-reference "$REFERENCE_ROLE" --checkpoint "$QUALIFIED_OUTPUT" --factory "$QUALIFIED_FACTORY" \
  --external-evidence "$EXTERNAL_EVIDENCE" --external-evidence-sha256 "$EXTERNAL_EVIDENCE_SHA256"
```

When importing the original af6 output, its exact independently reviewed
`--historical-core-audit "$CORE_AUDIT"` supplies the external evidence directly;
no separate evidence map is required for that import. At the clean combined
source, run fresh `buddy_owner.py native`, `slab_embedding.py native` and
`resize_entry.py native`, approve their complete source/artifact records and
replace the native declarations in the evidence maps. Then run:

```sh
python3 verification/tools/vec_bounds.py positive
python3 verification/tools/physical_theory_comparison.py
python3 verification/tools/physical_theory_comparison.py \
  --comparison "$CURRENT_COMPARISON" \
  --references "$OWNER_REVIEWED_MAP" --references-sha256 "$OWNER_REVIEWED_MAP_SHA256"
```

Ignored artifacts and absolute paths are not permanent dependencies. After
cleanup, reconstruct the recorded Git sources plus SDK16 and qualify new
reference outputs with their documented ordinary runners; import/reconsume
them, independently review their new seals and approve a new map digest.
Fixed core/claim/buddy source roles and the exact theory map still apply.
New output IDs and reconsumption seals preserve their real build identities;
they do not recreate old receipts, inherit an unavailable audit or claim that
seal creation reran SMT. No raw seal, receipt, translation or manifest is
committed.
