# Retired HRRT admission diagnostic

[hrrt-admission.mjs](hrrt-admission.mjs) preserves the former
`hrrt/probes/admission.mjs` byte-for-byte. Its [source receipt](source-receipt.json)
records the original path, size and hash.

The live diagnostic imported an absent `message-instructions.mjs` and assumed
an obsolete generated Candid `idlFactory`. The maintained tools and documentation
had no callers. It was retired rather than adapted into a new qualification gate.

This is a source snapshot, not a runnable harness or fresh correctness/performance
qualification. Use [factory testing](../../../docs/testing.md) for maintained
fixtures and checks.
