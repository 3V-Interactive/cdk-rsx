# Round-three compact evidence

The [archive](minima-round3-2026-10-22.tar.xz) is 8,474,652 bytes. It preserves the new
candidate and selected Main cohorts: results, saved replies, every-function
comparisons, lifecycle/session receipts, profiles, prepared Wasms, manifests,
build/native logs, notes and tools. The [member index](members.json),
[omissions](omissions.json) and [verification](verification.json) pin its scope.
The [previous control packet](../../2026-10-22-minima-all-collections/evidence/README.md)
is reused and is not duplicated.

There are 1,002 derived traces containing 24,438
execution records, including diagnostic/lifecycle captures. This is not a count
of primary benchmark calls. They preserve every parsed JSON value except the
top-level `modules` instrumentation/origin maps; original gzip/raw hashes are
checked against capture receipts. Full raw/module/debug/source wrappers and
PocketIC binaries remain at the exact ignored paths in the omission inventory.
The packet does not provide full raw-auditor replay, re-symbolization or an
offline runner environment. Original SHA lists also refer to omitted files.

Verification needs no extraction or canister execution:

```sh
sha256sum -c SHA256SUMS
python3 ../tools/final/verify-evidence.py .
```

The verifier checks the complete archive and every member's path, size and hash.
It verifies stored bytes, not the omitted raw inputs. For extraction, use a new
empty directory with `tar -xJf minima-round3-2026-10-22.tar.xz -C NEW_DIRECTORY`.

The [dated report](../../../benchmarks/minima/optimization-2026-10-22-round3.md)
identifies the measurement and accepted-source scope.
