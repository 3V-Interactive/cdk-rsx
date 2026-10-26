# Integrated orchestration hash qualification

The integrated source replaces application hashes with optimized BLAKE3 while
retaining protocol SHA-256 for IC certification. The
[hash contract](../../../../docs/rrt.md#hash-contracts) describes the installed
format; [private Rechain evidence](../../2026-10-26-rechain-hash-transition/README.md)
records the preceding native checks separately.

[Source review](source-review/main-hash-integration-review.json) checks framing,
dependencies, certification compatibility and the absence of application SHA-256
calls across all three ports. The [host review](source-review/heavy-host-review.json)
checks the shared Heavy16 runner, preserved durable-memory gates and explicit
heap-only boundary. All three workspaces pass
[locked offline Cargo resolution](source-review/metadata-receipt.json).
[Copy identities](source-review/copy-index.json) preserve the exact receipts.

The [integrated native record](native-integrated/README.md) verifies 140 passing
checks after regenerating 26 fixture fingerprints through the real owner CLIs.
It preserves the nine earlier fixture failures and their correction. Two UI
compiler harnesses remain explicitly outside that completed scope.

These receipts establish source, dependency and native checks. They contain no
measured IC performance result; runtime and Heavy16 evidence are separate
qualification steps.
