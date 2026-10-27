# Synthesis peer review — 2026-10-27

Read the campaign README, all four original source reviews, the two probe sources/stdout/stderr, the complete native result summaries, and SDK commit `6b78ed3680314abff2bc7556d9c84885b22376a8`. Checked the custom-provider contract/finalization source again. No builds, runtime tests or product edits.

**Assessment:** the synthesis accurately separates confirmed observations, capacity decisions, documented limits and missing IC qualification. No additional practical correctness blocker was established by this cross-review. The recommendation to settle persistent directory lookup and long-lived Hylix capacity policy before freezing is reasonable; it does not imply that all small/static-module applications already fail.

- Native logs independently total **238 passing tests in 29 groups**, with zero failures, ignored or filtered-out tests. This is the named cohort, not a workspace-wide or IC lifecycle qualification.
- Capacity output matches every quoted number: 196,608-byte cap; same-class reuse; cross-class allocation abort with no live blocks; fresh Arena success; shrink high-water 1,052,672 → 2,101,248. These are native allocation-policy examples. They establish neither a measured 500 GiB failure nor IC instruction/fee thresholds.
- The 16 KiB native cliff is correctly stated for a homogeneous population. Other classes can occupy the remaining buddy space, so avoid generalizing 4× overhead to mixed workloads. Treat this as an explicit capacity/headroom acceptance decision before fixing the allocator geometry.
- The custom-provider probe matches `Err(Hylix)`, one discard, a retained child attachment and an unreadable stable record. `Storage` exposes a safe fallible method (`arena.rs:59–63`), `using` propagates its final error (`context.rs:186–190`), and the README normatively requires mutation failures to abort (`README.md:59–68`). Default Arena physically flushes through an aborting path (`working_set.rs:389–395`). The probe is therefore evidence for contract/boundary hardening, **not a reproduced failure of a provider honoring that abort requirement**. The synthesis body states this correctly.
- Commit `6b78ed3` changes only three documentation files, adding 28 lines. It does not fix either implementation finding or invalidate the recorded runtime-source identity `931f8c8`.

**Wording correction resolved:** the opening now distinguishes a Store scalability fix, a provider-boundary hardening/contract decision and an explicit stable-capacity decision. If the intended freeze supports only the built-in Arena and strictly conforming wrappers, that provider case is not a demonstrated supported-path corruption blocker. Enforcing the post-callback trap once remains a lean robustness improvement.

**Packaging check resolved:** all four permanent review copies now match their original playground files byte-for-byte. Independently checked all 12 indexed evidence files against their declared sizes/hashes and original bytes, including decompression and the raw native-log hash. The campaign's evidence references are now backed by the checked copies.

The eventual release still needs the focused actual-target KEEP/rollback and high-address/composition cases listed in the synthesis. Source review, native fault injection and prior exact-artifact qualification should retain their separate scopes.
