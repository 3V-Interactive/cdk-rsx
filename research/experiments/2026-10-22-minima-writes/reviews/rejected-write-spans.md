# Measured rejection of sketch write-span candidates

This local evidence branch `minima-sketch-write-followup-20261022` starts at frozen C `d524ceb0`. Main and frozen C are untouched. Source for SetSketch, QSketch and ExaLogLog is restored byte-for-byte to `e1fae3b6`; the newly added sparse/image tests remain with original full-page write expectations. OmniSketch and DDSketch source/tests are unchanged from C. This is rejection evidence, not another IC artifact or a proposed Main reversion chain: parent will omit the three original commits when selecting Main.

`measured-rejection.json` pins the 131-row baseline/candidate completed-row files and records concise matched statistics. SetSketch and QSketch each regress in all eight recorded scalar/batch pipelines. Set scalar n1024 rises 45,136,521.75 -> 46,281,650.75 (+1,145,129; +2.5370%); batch n1024 rises +285,761.625 (+0.2854%). Q n32 rises +13,929.59375 scalar (+0.3400%) and +14,463.03125 batch (+0.3597%). ExaLogLog n1 saves 11,119 instructions, but n1024 rises +120,062.75 scalar (+2.9622%) and +77,138.75 batch (+1.9705%). Heap-page fees match in all these comparisons. Omni n1024 saves 32,306,453 (-82.0800%); it and DDS are retained separately.

## Source explanation and limits

The span candidates add per-update first/last bounds and min/max work to loops that previously needed a single changed flag. For Set/Q they also replace statically bounded page slices with dynamic slices and length/offset work on every changed page. Small M=128 payloads often still span nearly all registers: saved bytes are limited while hashes, logarithms, register validation and all loop iterations remain. There is no need to add another changed-byte scan; a full already-read payload is available. Restoring the straight loop is the clean selection.

These are combined-C measurements, so the exact deltas are not isolated effects of these three commits. In particular the Exa candidate changes merge only, while the fixture also performs O(n) scalar reference and duplicate observations; do not assign its entire n-dependent regression to merge min/max without a profile. Shared allocation dispatch and code generation remain possible contributors. The measured small Exa gain is consistent with shorter P8 read/write copies, but that source model does not justify keeping a mixed/regressing variant. The selected response is rejection, without an unmeasured replacement policy or added unsafe path.

## Reverted candidate identities

- Initial `92582147` / C `f98d1fc7`: Set narrow spans and skipped same-value batch stores.
- Initial `3295e93c` / C `19871df4`: Q narrow spans.
- Initial `389ac64d` / C `6b9df1a7`: Exa narrow merge traffic.

The retained tests still verify exact sparse two-page register results, immutable saturated neighbors, merge idempotency and correct original physical traffic. Their purpose is functional evidence rather than a performance claim.

## Native rejection screen

PASS: Set 14, Q 11 and Exa 12 tests (37 total), no failures/ignores. One exclusive native lock lease, pinned environment, full locked offline metadata, checksum/content freshness and -j12. No source changed during the screen. Receipt: native-receipt.json. Evidence-only commit: `44ed0d27fde6eccbc72dd7aa07010cbc8d02d994`. No new Wasm/PocketIC build was made.
