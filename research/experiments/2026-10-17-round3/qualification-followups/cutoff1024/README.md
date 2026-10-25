# Isolated cutoff 1024 correctness successor

Do not apply while the live width 1024 timing execution guard remains open.
The overlay contains only changed fixture files at their repository-relative
paths. `candidate.patch` is applicable from repository root after the guard
closes; `baseline.json` pins the untouched live fixture, and `manifest.json`
pins the patch and the complete updated fixture manifest.

Correctness preparation now stores a complete 1025-byte ordinary value with
revision 1. Its expected vector is `[1,1,1025,1,2,1,11,22,s]`.
Replacement accepts complete 256/1024/1025/2048/2049-byte values. Complete 256 and
1024 contribute one private slot with capacity 256 and 1024 respectively; 1025,
2048 and 2049 contribute no private slot. The unchanged key keeps routing slots
constant, so existing delta assertions still isolate the value allocation.
The duplicate-reference payload lengths are 120/888/889/1912/1913 respectively.

All transition/trap/clear/ref-count oracles are unchanged. The host owner adds
bounded reclaim after successful transition before KEEP upgrade; that host
change is deliberately absent from this fixture-only patch. `timing.rs`, its
six widths and counts, the entire memory schema and every endpoint signature
are byte-identical. No builds or live source edits were performed.
