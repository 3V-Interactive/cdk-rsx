# Focused compact/result-pool composition check

Source `2bc21f38` (runtime `bb14d889` plus consumers `af0a4127`) passed all 54 tests in seven Takt integration binaries. The guard verified all 512 relevant inputs unchanged. The exact command, compiler environment and complete raw output are in the receipt/archive. Total wall time was 42.277 seconds; Cargo reported 42.00 seconds for compilation.

The partial-join test preserves ordered outcomes and sorted failure selection across reopen with a 1 KiB fixed slot plus 60 KiB owning bytes, then drains cleanup at budget one. The remaining selected binaries cover typed migration, huge fixed-slot fallback, immutable payloads, retry/late-handler/address recovery and terminal retention. This is focused native correctness evidence for the compact/result-pool combination. It does not qualify its IC performance, old-layout KEEP or the later Reactor body composition. The unchanged compact SDK gate is reused by exact source identity.
