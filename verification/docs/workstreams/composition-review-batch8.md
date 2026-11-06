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
tool digests are also sealed. The seal helper itself is a captured proof input.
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

Older accepted runs receive explicitly labelled historical reconsumption seals
after their original Git source/stage/tool bindings and complete reports are
rechecked. The original af6 positive's import additionally verifies the exact
owner-reviewed audit SHA256
`dc1be6b466a029bd402b5d848b64272552f69e3cec2142e1c1946fb97dfc78c9`,
including its 19 actions, 6,351 original artifact digests and 133 native records.
That audit covers af6's full positive and 18 controls. The fb internal false
control and exact erasure control retain their separate fb qualification;
neither is relabelled as an af6 control. Seal creation replays no SMT.

## Authoring checks and final handoff

Implementation was frozen at `99590850ec26fe4edf139292dad6c18e3c55b1d8`, with
follow-ups `1ff25f72`, `6b63892a` and `fa305af6`. Source-only comparison
`physical-theories-20261106T034803Z-8f037b81` at `6b63892a` passes: all 15 buddy
theories match their historical source; all 233 baseline/current query paths
are accounted for, with exactly the one reviewed af6/fb change. The historical
query comparison has 226 identical theories, five changed and two added; all
31 selected query/support theories are unchanged. Actual current core proof/SDK
source pins also pass at `fa305af6`.

The following new reconsumption seals were emitted under ignored
`composition-followup/verification/tmp/`, pending the integration owner's
independent digest approval. The table preserves their original proof identities;
it does not claim fresh SMT at the seal-creation source.

| Role and original output | Reconsumption seal SHA256 |
| --- | --- |
| af6 core `creusot-20261106T020426Z-48876649` | `bd40574b416bbafb7c016e1d073f379906dea5aacaa8a8614fa62347c7a00d55` |
| fb claim `creusot-20261106T021432Z-57888d70` | `d157ac0738e53978a2ffcf6b6ed8f2b8542d969ebe8cdad3e7955ae62d797d70` |
| aeb buddy `buddy-owner-20261106T022317Z-positive-efc8a324` | `99bdb76c755cfc7a13ec4b02344252841292217022d50fab332a645d09bd6c60` |
| Slab `4663f3fc`, `slab-embedding-20261106T034333Z-positive-edaf8037` | `01a3af4ba87b4de4f2a39626d07cc8dec1a0e5b4d9260505588968856bf32e28` |
| Resize `90725afb`, `resize-entry-20261106T034150Z-positive-667c0421` | `6e869ca90b96405088fbb9dfcea5b607ff24ad374fbc49977c3086b0a12439e3` |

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
  --import-reference "$REFERENCE_ROLE" --checkpoint "$QUALIFIED_OUTPUT" --factory "$QUALIFIED_FACTORY"
```

When importing the original af6 output, also supply
`--historical-core-audit "$CORE_AUDIT"`. At the clean combined source, run:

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
