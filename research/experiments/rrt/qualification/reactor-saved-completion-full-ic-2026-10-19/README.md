# Saved-completion full IC qualification

Production `1ee070bf`; clean fixture `e16e783b` has the exact tested `9c3661ce` fixture bytes. Root integrated these as `81c16d39` and `96288e05`. The SDK, benchmark source, saved layout, wire contract and scheduler policy remain unchanged.

Fourcans full8 saves 2.17255% observed instructions and 2.03306% ordinary cycles, with 212→193 ordinary rounds. Full16 saves 2.26098% instructions and 2.16204% ordinary cycles, retaining 167 ordinary rounds. Its observer takes 171 rounds; it is not production timing.

Chat completes exactly 79,920 commits with effectively flat instructions/cycles, 129 ordinary rounds, unchanged latency bounds and the same all-load mean. The mixed short screen remains in its earlier packet.

All 34 native tests, 15 Chat correctness checks, the extended 1.8 MB completion real-wire/late-abort/retry/KEEP/consume-once test and 16 Takt actual-IC checks pass. Independent read-only audits accompany every full group.

`receipt.json` pins raw results, unchanged controls, canonical output/source paths and all compact copies. Large existing artifacts remain at their original hashes. `reproduce/` preserves the exact one-off drivers; retarget outputs before reuse. No tests were rerun for documentation. Main's later terminal migration correctness fix remains separate.
