# Round-four compact evidence

The [archive](minima-round4-2026-10-22.tar.xz) is 9,323,788 bytes. It preserves
the new baseline-query lane, combined candidate and selected Main cohorts:
results, saved replies, comparisons, lifecycle/session receipts, profiles,
prepared Wasms, manifests, build/native logs, notes and tools. The
[member index](members.json), [omissions](omissions.json) and
[verification](verification.json) define its scope. Existing controls reuse the
[round-three packet](../../2026-10-22-minima-round-three/evidence/README.md).

There are 1,164 derived traces containing 29,064 execution records, including
diagnostic and lifecycle captures; these are not all primary benchmark calls.
Derived traces preserve every parsed JSON value except top-level `modules`
instrumentation/origin maps. Original gzip/raw hashes were checked against
capture receipts. Full raw/module/debug/source wrappers and server binaries
remain at their pinned ignored paths. The packet cannot fully replay the raw
auditors, re-symbolize sources or supply an offline runner environment. Original
SHA lists also refer to omitted files.

Verification needs neither extraction nor canister execution:

```sh
sha256sum -c SHA256SUMS
python3 ../tools/verify-evidence.py .
```

These checks verify the archive and every stored member's path, size and hash,
not omitted inputs. The SHA list covers the archive and its inventories, rather
than this explanatory README. Extract only into a new empty directory with
`tar -xJf minima-round4-2026-10-22.tar.xz -C NEW_DIRECTORY`.

The [dated report](../../../benchmarks/minima/optimization-2026-10-22-round4.md)
identifies selected-source qualification and comparison limits.
