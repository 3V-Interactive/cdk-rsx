# Partial-join result pooling: actual IC KEEP

**PASS, 10 checks.** This focused gate uses the exact result-pool runtime
`d117e8519c62a00faffe3370cae05663273db7d8` (selected `ab4c53ac` plus
`4cf66eba`) and fixture `65beaab1`. Its two full canonical binaries have
independently generated equal Candid interfaces and different executable hashes.
All 443 captured inputs stayed unchanged through builds and execution.
[receipt.json](receipt.json) indexes the 39-member [archive](evidence.tar.gz).

Each success/error execution has three ordered branches. Two finish before a
third waits on its original absolute deadline. Their data/error type has a
1,064-byte native slot, forcing ValueSlot external fallback, and owns 60,000 bytes
with an exact checked pattern. The test drains pending reclamation with budget
one, performs a changed-binary KEEP, compares the full input and partial snapshot,
and confirms that an early run remains pending. After time advances, success
checks all three full sibling values in declaration order. The failure case
returns branch 22's complete error although branch 33 failed first. A second KEEP
preserves the terminal full payload. Forget then finishes bounded reclamation;
every call reports at most one work unit (15 partial and 14 final units per case).

The persisted graph uses normal Engine/Runtime attachments and NativeMap outcome
ownership. Private result identities do not escape. Result publication remains
before remaining-count decrement and child removal. Collection order still
selects the first declared failure, and neither the fixture nor runtime keeps a
Store view across await. Migration materializes detached converted outcomes
before publishing the new map; it does not reinterpret the obsolete Cell layout.
The existing Takt lifecycle gate separately covers transport callbacks and
migration scenarios. This fixture drives `run_one` explicitly and makes no timer,
physical-handler, old-layout KEEP or throughput claim.

The successful two builds took **83.210 s** total, with zero cache-lock messages;
actual IC execution took **1.732 s**. The exclusively leased
`sdk-inline-native-target` was released before PIC execution. Both Cargo content
fingerprint settings were enabled. Missing sparse-workspace preflights and one
fixture-only compile failure are preserved in the archive. Neither changed
runtime files or produced a measured canister execution.

Run from an exact-runtime checkout with the pinned SDK environment:

```sh
source ver1/tools/env.sh
python3 ver1/research/experiments/partial-join-ic/build.py --out "$OUTPUT" --target "$EXCLUSIVE_TARGET"
node ver1/research/experiments/partial-join-ic/run.mjs "$OUTPUT" /srv/shared/code/icrustmem
```

`python3 ver1/research/experiments/partial-join-ic/audit.py` verifies archived
hashes, canonical markers, source identity and recorded full-payload assertions
without starting a server or rebuilding.
