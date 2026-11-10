# Final batch-eight composition admission

The final Opus 5.5 maximum-effort source review found no theorem-soundness or
runtime blocker in its conditional scope, but identified an integration gap:
the earlier [physical comparison](physical-review-batch8.md) qualified its own
source, not the later claim-caller edit or the final component combination.
Source review is not proof qualification. SDK source remains
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`; the runtime-fix counter remains **2**.

## Exact composition map

The [checkpoint roles](../../../verification/tools/composition_checkpoint.py) and
[comparison runner](../../../verification/tools/physical_theory_comparison.py) admit this map:

| Role | Required proof qualification and complete context |
| --- | --- |
| Core | Factory `af6f967362a299ec973c89d5b7cfaec813c1a678`, full 197 reports/779 goals/3,168 leaves; 197 checked plus 20 original theories |
| Claim override | Factory `fb091872053c822f7ac74cd674c33e61c294c76d`, all 23 claim-chain reports/144 goals/671 leaves; all 217 printed theories |
| Buddy | Factory `aeb3338af6376bbd5748c8b4a87dd557fdc57e44`, all 15 reports/97 goals/248 leaves and all 15 theories |
| Slab | Owner-declared exact qualified source and seal, all eight reports and complete printed context |
| Resize | Owner-declared exact qualified source and seal, all 12 reports plus both explicitly unproved original trait-refinement theories |
| Query | Qualified producer `8f8924cb2f8ad628faa5c4d6d7bd212331195db9`: all 15 local reports/86 goals/437 closed leaves, with mandatory sealed core/claim upstreams and all 233 printed theories |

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
The historical 31-report result at
`f9c97ac7d2a50e378b1b660585dbee1ce98162da` retains its original qualification;
its raw reports were cleaned after owner review and are not reconstructed.
The current query proves its 15 new reports. Its 16 support producers belong to
the already qualified complete core and are consumed through the fixed upstream
map below, rather than being reproved or copied from a partial run.

## Checked upstream reuse

An ordinary query proof requires an explicit owner-pinned map with exactly
`core` and `claim`, using the same four reference fields as the six-role map.
Before and after local SMT, the runner reconsumes their complete 197/23 report
sets and seals, checks the current core Rust/SDK source pins, and compares every
one of the query's 217 core theories with the af6/fb map. It translates and
independently inventories the entire 233-theory crate: 212 checked files/865
goals and 21 explicitly unproved original files/26 goals. The VecBounds-derived
program-helper denial is unchanged. Only the fixed 15 local report paths are
sent to SMT, and every one of their 86 main/imported goals must close. No
arbitrary subset option or changed solver budget is introduced.

The accepted query seal binds the upstream map, both seals and every upstream
local/external artifact digest, as well as its own complete translation,
reports and seven fresh native bridges. Final composition requires those exact
same core/claim references. The checked page-pool population is 197 core plus
15 query reports; the 16 support reports and overlapping 23-report claim scope
must not be added again.

A later consumer can reuse the query producer only when **all 73 captured
query proof inputs** still match current file bytes, with the same SDK/tool
identities, all 233 raw theories and complete staged source. The consumer-only
comparison helper is not a query proof input. Its source-stage check compares
the same 36 Rust/Cargo/configuration entries on both sides; all 43 qualified
staged artifacts, including seven bridge/expansion files, remain fully checked
by the receipt and seal. Added, removed or changed actual source fails. The
consumer records the original producer factory rather than relabelling it as
fresh SMT. Its own source snapshot must still name its exact current factory.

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

The compact [seal utility](../../../verification/tools/checkpoint_seal.py) captures every file in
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

Earlier physical/authoring comparisons retain their recorded identities and
comparison-only scope. The final qualification below supersedes their pending
integration status without relabelling historical proofs.

The following fully bound seals were independently approved by the integration
owner. Earlier local-only and pre-final-native candidates are superseded.
Original proof identities are preserved; reconsumption seal creation is not
fresh SMT. The component seals bind the fresh SDK native witnesses at
`79aa7b08dbbe76c2012ff8e68d1539d46da383ab`, independently of their older logical
positive factories.

| Role and original output | Reconsumption seal SHA256 |
| --- | --- |
| af6 core `creusot-20261106T020426Z-48876649` | `04f00a6b4ef35331962b5343e3c3e95a858800ecc7885ac12b1793484f810972` |
| fb claim `creusot-20261106T021432Z-57888d70` | `f00b219135a74d76a7a3a6930ecf116da106e30dfc0439bff3c965dbf5ec582a` |
| aeb buddy `buddy-owner-20261106T022317Z-positive-efc8a324` | `b430dc8813165b7a27a0c6da5feea974f0d848320c3433ad7e21185d6b2113e9` |
| Slab `4663f3fc`, `slab-embedding-20261106T034333Z-positive-edaf8037` | `27afb745c922c5473c8e81ecc112c4a34aec0e9a617d548d44d39b5c5b558f60` |
| Resize `90725afb`, `resize-entry-20261106T034150Z-positive-667c0421` | `212da08e4ea73d597c574e3a2250b10f4bd90eb28b950ce44fe0f942869ddc53` |
| Query `8f8924cb`, `vec-bounds-20261106T045528Z-positive-24f089c5` | `58f840b7fb4167fc2fff646132efc49059a25425a0357a140a3a2f56f309978a` |

External maps bind the original fb internal/erasure bundle separately
from the newer `4663f3fc` per-start controls; the latter keep their own source
and outputs. Buddy's map binds its positive producers, all three bin
suites and complete SDK native witness, and makes no ALL-cohort claim. Slab's
map additionally binds all nine accepted old/new logical/erasure outputs;
resize's binds all six. Final native outputs are
`buddy-owner-native-20261106T042548Z-d757576e`,
`slab-embedding-native-20261106T042549Z-1d8bc628` and
`resize-entry-native-20261106T042550Z-d83a750e` under root `verification/tmp/`.

## Final accepted combination

The query producer at `8f8924cb` passes **15 reports/86 goals/437 closed leaves,
zero open**. All seven native bridge suites and the full 233-theory inventory
pass; its seal contains 1,301 local and 15,811 external file digests. The
owner-approved two-role upstream map SHA256 is
`f9a763b371d1c6f124966d123636783db41114b7b20d715cf60a7ce63418e2c9`.
The approved six-role map SHA256 is
`f4ae232176cb8925a115dc48268e37d98d6ee7b2a39e3f57e183684936cf0f9f`.

At clean consumer `1b9d5607bb8e15966e4110824d6dde08cfc71cb0`/SDK16, fresh strict
five-case printing passes in `physical-theories-20261106T051221Z-6b7d3071`.
The full six-role comparison passes in
`physical-core-comparison-20261106T051712Z-af8202b0`; its final `comparison.json`
SHA256 is
`b93df2617db48eaeb1f39077cd6a744ac92a7f6830339d76faaedd7b2cc6f337`.
Root independently reconsumed the complete result and every reference seal,
source/stage/tool/report/native/external binding. All **664** verification-tool tests
pass at that consumer source. Counts below describe complete raw theory trees:

| Comparison | Accepted result |
| --- | --- |
| Query producer to current query | 233/233 byte-identical; all 73 captured proof inputs and all 36 source-stage entries match |
| af6 core to current query | 216 unchanged, exactly one fb override, 16 query additions |
| fb context to current query | All 217 byte-identical, with the same 16 additions |
| Buddy | All 15 theories and complete staged source match the qualified aeb reference |
| Slab | All eight theories and complete staged source match the qualified 466 reference |
| Resize | All 14 theories, including both unproved trait-refinement files, and complete staged source match the qualified 907 reference |

The two failed attempts remain unqualified. Root's
`vec-bounds-20261106T042551Z-positive-ca67294d` at `79aa7b08` attempted the old
31-report selection; the initializer main closed 365/367 leaves and left two
open. Its initializer theory SHA256
`dcb39dc760ef3b9dceeb69ab442efbe33e0859d5421bc11d6465f414028ddcc3`
is identical to the fully qualified af6 producer. No successful subset was
copied from that attempt. The later combined attempt at `8f8924cb` failed
because its source-stage comparator compared 36 source entries against all 43
query artifacts. Consumer-only repair `1b9d5607` fixes that classification and
checks exact proof-input reuse; it does not change any captured query input,
rerun or relabel the accepted `8f8924cb` SMT proof, or turn the failed combined
attempt into a pass. Normal tool pins, budgets and rejection gates are unchanged.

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
python3 verification/tools/vec_bounds.py positive \
  --upstream "$OWNER_REVIEWED_CORE_CLAIM_MAP" --upstream-sha256 "$UPSTREAM_MAP_SHA256"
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
