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
follow-up is recorded after the source freeze; pending runs establish no result.

```sh
python3 verification/tools/resize_entry.py all
python3 verification/tools/resize_entry.py native
PYTHONPATH=verification/tools python3 -m unittest test_resize_entry test_resize_success
```

No SDK/runtime/layout change or performance claim is made. Source privacy and
the one synchronous upgrade policy across DTS rounds remain unchanged. Generated
outputs remain ignored and retained for independent reconsumption.
