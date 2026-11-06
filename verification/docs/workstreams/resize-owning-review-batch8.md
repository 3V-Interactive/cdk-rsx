# Resize owning-caller review follow-up (batch 8)

The final Opus 5.5 MAX source review of `d3d2b528` found no theorem-soundness or
runtime blocker within the bounded resize fallback, and requested non-vacuity
controls inside its real owning caller. The runtime-fix counter remains **2**.
This follow-up preserves the proof source and all original premises/contracts.

`owner-refusal` and `owner-move` separately stage a false fixed-length claim in
`owning_images`, guarded by `refuse` and `!refuse`. Each assertion follows both
original success/refusal frames, all capability/token/permission drops, and the
original `image_outcome` assertion after the supplied slices rejoin. The valid
unaligned `None` path remains intact. Neither assertion changes a wrapper,
exported contract, premise or trusted leaf. Each logical run requires exactly
one open main leaf in `owning_images`; every other main/imported/support goal
must close under the unchanged strict report gate.

The current scope is native64 little-endian partial correctness for the one
37→65537-byte layout pair at 64-KiB alignment, ordinary `<2,1>` and hinted `<3,2>`
receivers. Source-selected allocate/release arms are specialized to
`&mut ResizeSource`; the selected resize suffix accepts a priority parameter,
and the owning caller supplies `WritePriority(128)` = `MIXED`. Real image-owner
projection and the finite native constructor remain a trusted boundary rather
than universal PageSource provisioning. Full Heap entry/classification dispatch,
the actual Nyxus backend, and `grow_zeroed` remain open. The complete classifier
and source-extracted early-return guards retain their separate fixed-pair facts.

The original result at `b87f2acabf21a12953fd6a8f8f4ae398d1425997` remains historical:
12 reports, 96 goals and 96 closed leaves, three logical negatives, strict body
erasure rejection and twelve full-SDK native executions. Its removed worktree's
absolute paths are not evidence for this checkout. Fresh qualification of this
follow-up uses its own frozen source and outputs below.

## Fresh qualification

Frozen factory source: `90725afbe45fb88d44c4bd718b4c612526b99d86`; unchanged SDK:
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The proof `.rs` is unchanged from
the integration base `1cf1335fd0be474f2d10aaada52a97fa46f8bf34`; only the runner's
staged controls and scope text change the deductive inputs. Creusot revision
`65349025c67e69fcd7479f1f420fa5904f69bc27`, immutable wrapper
`6jsb7a72jzazhdgzpil4sh0w75lk8a70-creusot-wrapped` and normal
five-second/1000-MB/depth-six solver policy remain unchanged.

| Check | Ignored output ID | Result |
| --- | --- | --- |
| Positive | `resize-entry-20261106T034150Z-positive-667c0421` | 12 complete reports /96 main-and-imported goals /96 closed leaves |
| Wrong direct-guard fact | `resize-entry-20261106T034244Z-wrong-guard-cd8a612a` | 12/96; 95 closed leaves /1 designated open |
| Wrong copied-prefix state | `resize-entry-20261106T034323Z-wrong-prefix-16eb3aba` | 12/96; 155 closed leaves /1 designated open |
| False old-live role after retirement | `resize-entry-20261106T034426Z-wrong-retirement-29652602` | 12/96; 155 closed leaves /1 designated open |
| False post-rejoin refusal-owner length | `resize-entry-20261106T034529Z-owner-refusal-33fde569` | 12/96; 213 closed leaves /1 designated `owning_images` open |
| False post-rejoin move-owner length | `resize-entry-20261106T034637Z-owner-move-4b175e8c` | 12/96; 213 closed leaves /1 designated `owning_images` open |
| One-byte-short executable copy | `resize-entry-20261106T034745Z-erasure-a33a54b7` | Exact generic resize strict-erasure rejection; no SMT claim |
| Complete SDK native witnesses | `resize-entry-native-20261106T034824Z-a72a9a86` | All 12 ordinary/hinted × move/refusal × priority cases pass |

Every deductive run strictly translates fresh staged source and independently
prints its complete goal inventory before proving, then rechecks the original
source/staging/checkouts/tool identities and all imported goals. No cached
reports or producer reuse were introduced. The fourteen printed theories
include twelve checked theories and the same two explicitly unproved original
fixture-trait `refines` theories; checked callers use the checked inherent
shadows. The native runner recompiles the complete unchanged SDK with the pinned
production compiler and verifies source/compiler/artifact/sentinel identities.
The retained native constructor witnesses both aligned outcome contexts without
reading uninitialized positions.

All eleven resize/N7 staging, placement, source-admission and report-gate tests
pass. Placement tests remove only the new assertion to recover the complete
original owning body; report-gate fixtures reject a closed control, two open
leaves, imported/support failures and omitted reports. Documentation links,
research indexes and `git diff --check` pass. This fresh cohort had no failed
qualification attempt; the original failed approaches and their exact IDs stay
in the historical fallback note. All jobs exited and the resize lease was free
after qualification. The full-core result and this independent resize crate's
result remain separate populations.

```sh
python3 verification/tools/resize_entry.py all
python3 verification/tools/resize_entry.py native
PYTHONPATH=verification/tools python3 -m unittest test_resize_entry test_resize_success
```

No SDK/runtime/layout change or performance claim is made. Source privacy and
the one synchronous upgrade policy across DTS rounds remain unchanged. Generated
outputs remain ignored and retained for independent reconsumption.
